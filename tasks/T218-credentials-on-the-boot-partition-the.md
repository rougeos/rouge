---
id: T218
title: Credentials on the boot partition: the product image applies none it has not chosen
status: done
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-19T09:11Z
---

## Goal

Security foundations; found by the dev image agent (T216) on 2026-12-18 while reading how systemd 261 takes credentials at start.

Every image of ours, the product included, applies credentials found on the EFI system partition (loader/credentials/*.cred) when they decrypt with the machine's TPM, and such a credential needs no binding to the measured start-up state (sealing uses an empty PCR policy by default).

So anything that once had root and the TPM on a machine (a compromised session once, or another OS started on it) can leave there files to create, extra units, mounts, an automatic console login, sysctl settings or udev rules, applied at every start.

That defeats the reset that an immutable image with /etc and /var in memory is meant to give. They are measured into PCR 12, which nothing of ours seals to today.

A plain or null-key file is refused when Secure Boot and a TPM are present.

Also found: the product image carries systemd's SSH generator (a socket-activated sshd on a local socket, and on vsock in a VM; masked in every image by T216's branch), and the service announcer advertises SSH on the product.

Proposed by the agent:

(1) in our elements, an allowlist: reset ImportCredential= on the stock units that import credentials and mask the generators that read them, keeping only names the product decides to honour (none today);

(2) ask upstream for a way to refuse ESP credentials not bound to a signed PCR policy;

(3) include PCR 12 in what the machine area is sealed to, so that a planted credential at least closes it.

To do after T216 lands, by the same hands; a change that touches start-up of every image goes to both outside review harnesses before it merges.

## Done when

- [x] A VM test plants a TPM-sealed credential on the ESP of the product image and shows that nothing applies it
- [x] The names the product honours are written in a spec (none, or a short list with reasons)
- [ ] The product image announces no SSH service and starts no SSH listener of any kind, checked in CI
- [ ] The PCR 12 question decided and recorded

## Log

- 2026-12-19T03:12Z started
- 2026-12-19T03:12Z Proposal, before building (read in systemd 261.5's source, tag v261.5; upstream main read 2026-12-19 for notes only).
  - Where the ESP credentials go: systemd-stub packs loader/credentials/*.cred (per entry) and the ESP-wide ones into an initrd cpio (/.extra/credentials, /.extra/global_credentials) and measures them into PCR 12;
  - PID 1 in the initrd copies them, unread, to /run/credentials/@encrypted (src/core/import-creds.c, import_credentials_boot);
  - each unit that names one in ImportCredential=/LoadCredentialEncrypted= has PID 1 decrypt it at the unit's start (src/core/exec-credential.c), and a TPM-sealed one with an empty PCR policy decrypts.
  - The stub cannot be told to skip them (no option; patching fdsdk's systemd is ruled out by AGENTS.md), so the refusal can only be PID 1's import, or each unit's ImportCredential=.
  - Options: (A) Kernel command line, product only: systemd.import_credentials=no.
  - Exists in 261.5 (since v251), read by PID 1 in the initrd and again on the host (rd. prefix stripped), checked before any import: nothing from the ESP, SMBIOS or fw_cfg reaches /run/credentials, so no unit can decrypt one.
  - Closes: every ESP credential, TPM-sealed or not, and SMBIOS/fw_cfg credentials, on the product. The command line is in the signed UKI.
  - Costs: the product takes no system credential at all from outside (no firstboot.*, no ssh.*, no provisioning through credentials) until a later decision;
  - LoadCredential= from /etc/credstore is unaffected (in memory on our image).
  - The TEST/dev image keeps its door with a later karg, systemd.import_credentials=yes, in a test-only kargs.d file: the last occurrence wins (src/basic/proc-cmdline.c, cmdline_get_key), so one shared file plus one test override, no product-only element needed.
  - One line each, a VM test (plant a TPM-sealed tmpfiles.extra on the product's ESP: not applied; D2 on the dev image: still applied, which is the dev image's accepted cost) and a lint check that the product's UKI command line carries it.
  - One hole stays, and it is not ours to close in 261.5:
  - systemd-stub appends SMBIOS io.systemd.stub.kernel-cmdline-extra= to the command line outside confidential VMs, even under Secure Boot (src/boot/stub.c, cmdline_append_and_measure_smbios), so in a VM the host can append systemd.import_credentials=yes, or anything else.
  - On a physical machine SMBIOS is the firmware's: whoever can change it owns the machine anyway. In a VM the host already owns the guest.
  - Recorded, not fixed.
  - (B) Allowlist by name, enforced by us in 261.5:
  - reset ImportCredential= (and LoadCredential*= of @encrypted names) with drop-ins on every stock unit that imports one (tmpfiles-setup, sysusers, firstboot, vconsole-setup, sysctl, getty/serial-getty autologin, journald, networkd, resolved, homed, udev rules, ssh..., about 25 units in 261.5)
  - and mask the generators that read credentials.
  - Closes the same names, but by enumeration: a unit added by a systemd update imports again until someone notices; costs a list to keep and a CI check that compares it to the image's units.
  - Fragile; not recommended. (C) Refuse every ESP credential in the product, keep only our plain dev name in TEST: that is (A) on the product plus today's TEST image unchanged.
  - In 261.5 the only switch is all-or-nothing (A); a per-name ESP filter does not exist. (D) Bind the machine area to PCR 12: does not stop a credential from being applied;
  - it makes the area fail to open after a planted credential (the accounts unreachable until the file is removed), and on the TEST image the dev key file itself is in PCR 12, so changing the key would lock the area.
  - Detection by denial of service; not recommended with (A).
  - (E) Upstream, notes only: systemd 262 adds systemd.credentials_boot_policy= (null-key credentials only; we already refuse those under Secure Boot);
  - 263 adds systemd.import_credentials_filter= (fnmatch names for SMBIOS, fw_cfg, the stub and /.extra/system_credentials), which would let the product honour a short named list, and the dev image name only rouge.dev.authorized_keys.
  - Neither touches TPM-sealed credentials with an empty policy; neither is in 261.5.
  - Recommendation: (A), with the TEST override, a VM test on the product (the "Done when" item), a lint check of both images' command lines, and the names the product honours written as "none" in the spec.
  - Not (B), not (D). The SMBIOS cmdline-extra hole recorded in sealing.md as a VM-only, host-is-trusted limit, and a note to move to systemd.import_credentials_filter= when the base reaches 263.
  - The other two "Done when" items (no SSH listener, no SSH announced) are separate small pieces: the generator is already masked (T216);
  - the avahi ssh.service record is a file to leave out of the product.
- 2026-12-19T03:12Z Stopped here for the coordinator's decision on the form; nothing built.
  - Sources read: systemd v261.5 src/core/import-creds.c (import_credentials, import_credentials_boot), src/basic/proc-cmdline.c (cmdline_get_key: the last occurrence wins), src/boot/stub.c (cmdline_append_and_measure_smbios), units/ (24 stock units with ImportCredential= or LoadCredential=);
  - upstream main's NEWS and man/systemd.xml for 262 and 263.
- 2026-12-19T03:32Z started
- 2026-12-19T03:32Z Form chosen by the OS coordinator from the agent's options: product images import no system credentials from outside the signed image (systemd.import_credentials=no on the signed kernel command line; the TEST/dev image turns it back on in a test-only file).
  - Asked for before the run: the behaviour tried in a VM through the SMBIOS command-line string, every unit that imports a credential listed with what it does without one, the order of the arguments in the sealed image checked by position,
  - test D2 turned into a refusal on the product, and the agent's new finding examined (the boot stub appends an SMBIOS string to the command line even under Secure Boot outside confidential VMs: can a VM's host, or an add-on on the ESP, undo the switch).
  - Both outside reviewers before the merge
- 2026-12-19T03:45Z Building option A as decided by the OS coordinator.
  - Mac VM trial first (aarch64 TEST image of base run 50425448809 under HVF, swtpm; no Secure Boot in that firmware), using the stub's SMBIOS string io.systemd.stub.kernel-cmdline-extra=systemd.import_credentials=no:
  - a TPM-sealed (empty PCR policy) tmpfiles.extra planted on the ESP was applied at a normal start (control: 'Received untrusted credentials: rouge.dev.authorized_keys, tmpfiles.extra', its marker written), and with the switch it was not;
  - login.issue through SMBIOS and system.hostname through fw_cfg not imported either (no /run/credentials/@system or @encrypted, hostname rouge);
  - PID 1 logged 'systemd.import_credentials=no is set, skipping importing of credentials.' at 1.2 s (initrd) and 3.0 s (after the switch to the root); system running, no unit failed.
  - The 24 units with ImportCredential= in the image, each with the switch:
  - gettys (agetty/login/shell options: none given, defaults), firstboot and sysusers (condition not met on our image, inactive), homed-firstboot (disabled), imdsd (not used), fsck-root, quotacheck (no fsck/quotacheck options: defaults),
  - tmpfiles-setup/-dev/-dev-early/-clean (no tmpfiles.extra, login.issue/motd, network.hosts or ssh key: our own files only), sysctl, vconsole-setup, journald,
  - networkd, resolved (no extra settings: defaults; all active), network-generator (inactive, its condition), udev and userdb load-credentials (active, nothing to load).
  - Also found: spec 21 section 2.7 says systemd.image_policy= is on the sealed command line; it is not (read from /proc/cmdline).
  - Commit 97159d8a on base/esp-credentials: 40-rouge-credentials.toml (every image, no), test-dev 90-rouge-test-credentials.toml (yes, after it); base.yml lint by kargs.d position;
  - integrity.yml check on each sealed UKI's command line by position (dry-run: right order passes, reversed fails); integrity test PC (memory group) and PC2;
  - sealing.md 2.6 and dev-image.md updated. Base run 50439350061 started by hand on the branch.
- 2026-12-19T05:29Z Coordinator: the agent waits on base run 50439350061 (in progress; its arm64 image job is slow for the cache reason of T228)
- 2026-12-19T05:47Z Base run 50439350061 (97159d8a), read before it ended: integrity PC pass, PC2 recorded.
  - On the product (Secure Boot, product keys, the TEST disk's TPM): the TPM-sealed tmpfiles.extra planted on the ESP was not applied while the TEST image's control start on the same TPM applied it;
  - PID 1 logged 'systemd.import_credentials=no is set, skipping importing of credentials.' at 1.6 s and 3.1 s; the product's command line holds 'no' only.
  - PC2 confirms the finding under Secure Boot: SMBIOS io.systemd.stub.kernel-cmdline-extra=systemd.import_credentials=yes put '=yes' last on the product's command line and the planted credential applied.
  - Sealed command lines (integrity job): test [no yes], product [no]. D1 pass, D3 pass, D2 recorded (TEST still applies, by design).
  - Two faults of mine: (1) lint failed in the new check (a kargs.d file without the switch makes grep exit 1 under GitHub's pipefail); fixed in e98b2df1, dry-run with right and wrong orders.
  - (2) PC's SMBIOS (login.issue) and fw_cfg (system.hostname) markers were blind: they did not show even in PC2 with the import on (/etc/hostname is set; agetty does not show issue.d).
  - Rewritten in 1c… (next commit): every way in is a tmpfiles.extra writing its own kernel log line, with a control start each on the TEST image (fw_cfg checked on the Mac first: applied, CONFIG_FW_CFG_SYSFS=y).
  - The aarch64 image job has been in Build for over two hours (usually 7 min), so the run is not over; not pushing until it ends, so as not to cancel it.
- 2026-12-19T06:04Z Run 50439350061 ended: failure only in lint x86_64 and aarch64 (the pipefail fault, fixed in e98b2df1); every integrity, accounts and updates job passed.
  - Its aarch64 image job took 134 min instead of about 17: the freedesktop-sdk pin key moved on main (fdsdk-aarch64-d80a511c…, no entry for it yet), so the job built 174 freedesktop-sdk elements the public cache lacks (fdsdk_elements_built=174; the same cause as T228, not this branch).
  - It saved fdsdk-aarch64-d80a511c…-run-50439350061-1, and main has one too, so later runs restore it. Pushed e98b2df1 and 299e5425 (the PC rewrite), started base run 50452183764 on 299e5425.
- 2026-12-19T06:56Z Base run 50452183764 on 299e5425: success, every job (51.5 min; aarch64 image 18.9 min with the freedesktop-sdk entry restored).
  - Lint, by kargs.d position: rouge [no], rouge-nvidia [no], rouge-test [no yes] on x86_64; rouge [no], rouge-test [no yes] on aarch64. Sealed UKIs (integrity job): test [no yes], product [no].
  - PC pass: TEST image on one TPM, a start per way in, each applied there (ESP TPM-sealed, SMBIOS, fw_cfg: one kernel log line each);
  - the product on the same TPM with all three applied none, PID 1 logged the switch at 1.4 s (initrd) and 2.9 s, its command line holds 'no' only.
  - PC2 recorded: SMBIOS io.systemd.stub.kernel-cmdline-extra=systemd.import_credentials=yes put '=yes' last on the product's command line under Secure Boot and the planted credential applied (twice: initrd and after).
  - D1 (dev door) pass. Branch base/esp-credentials, commits 97159d8a, e98b2df1, 299e5425; ready for the coordinator and the outside reviews.
- 2026-12-19T06:56Z checked: A VM test plants a TPM-sealed credential on the ESP of the product image and shows that nothing applies it
- 2026-12-19T06:58Z Coordinator: the agent's run 50452183764 is green on every job.
  - Read its report. The fix is with both outside harnesses (the diff and six questions; the one that matters most: with write access to the ESP and no signing key, can anything unsigned still change the signed image's command line or configuration on hardware under Secure Boot).
  - Merge waits for both readings
- 2026-12-19T07:06Z Coordinator: both outside readings read (kept under build/, not tracked).
  - Both keep the form. Astra 6.3 read the tests and the claims and asked for changes (a missing artifact skips a check; the test never asserts PID 1's skip lines; the product-side positive control is only recorded; the lint reads text, not TOML);
  - it said it would not search for further ways around the boot policy, which is not worked around.
  - Gemini Neon 4 did that reading: with only our key in Secure Boot's list, no unsigned file on the ESP re-enables the import by its reading;
  - it found a stale-buffer fault in test PC2, four spellings PID 1 accepts that the checks miss, and a gap in the image itself:
  - the extension-image units (sysext, confext) are enabled in the preset while spec 21 says they are masked with an image policy, and the boot stub hands unsigned extension images from the ESP to the initrd.
  - Whether such an image is merged on the product is being tested first, before anything else; the tests and the docs are corrected after. Merge waits for that and a second reading
- 2026-12-19T07:09Z T218 A, first result (Mac VM, aarch64 TEST image of run 50425448809, no Secure Boot in that firmware; the product-under-Secure-Boot run follows in CI):
  - unsigned ext4 sysext (/usr marker) and confext (/etc marker), ID=_any, planted in <uki>.efi.extra.d/ and loader/extensions/:
  - the stub packs them (PCR 13 extended) but NOTHING merges, in the initrd or on the host.
  - Why: our dracut initrd has no systemd-sysext at all (1722 entries in the UKI's initrd, none for sysext/confext), and on the host /.extra is gone and nothing copies it to /run/extensions (261.5 sources: discover-image.c search paths, no tmpfiles or unit copies it).
  - Control: the same sysext merges on the running host from /run/extensions (host default policy accepts unsigned);
  - the confext is well-formed (systemd-dissect --mtree) but cannot merge on our host /etc (overlay on our overlay /etc: EINVAL), so its positive control needs another place.
  - Also read in 261.5: systemd.image_policy= is read only by gpt-auto-generator and udev's dissect builtin, NOT by systemd-sysext;
  - the switches sysext honours are systemd.sysext=0, systemd.confext=0, rd.systemd.sysext=0, rd.systemd.confext=0 (unit conditions and the binary) and ImagePolicy= in systemd/sysext.conf, confext.conf.
  - So not open today, but only by the initrd's contents; closing it as you asked (masked units, kernel switches) next.
- 2026-12-19T07:13Z A, the switch, tried in the Mac VM (TEST image):
  - a drop-in /run/systemd/sysext.conf.d/50-rouge.conf with [SysExt] ImagePolicy=root=signed+absent:usr=signed+absent (and confext.conf.d, [ConfExt] ImagePolicy=root=signed+absent) makes systemd-sysext and systemd-confext refuse the planted unsigned images ('Image does not match image policy');
  - the same sysext merges with --image-policy=root=unprotected+absent:usr=unprotected+absent (control).
  - Side finding: systemd-confext says 'Merged' on our host but nothing appears in /etc (the merge stays in its child mount namespace);
  - not ours to fix here, the units are being masked. dracut ships its 11systemd-sysext module in the image; it is not in our initrd today, and will be named in omit_dracutmodules.
  - Plan for the close: the three units masked (presets.bst, /etc/systemd/system -> /dev/null) and their enable lines dropped; the two ImagePolicy drop-ins under /usr/lib/systemd;
  - dracut omit; and the product test planting both, with tmpfiles drop-ins inside the images whose kmsg line would show a merge.
- 2026-12-19T07:20Z Commit 89f173bb pushed on base/esp-credentials (merged origin/main 6c1daa8d first): A closed (sysext/confext units masked in every image, ImagePolicy= drop-ins refusing unsigned images, dracut's systemd-sysext module omitted, image-job checks);
  - D (os/tools/kargs.py with 16 unit tests, passing locally; lint by TOML/byte order/match-architectures and install/*.toml; integrity.yml fails on a sealed variant without uki-cmdline.txt, which seal-image reads back from the signed UKI; 90- file in the dev-door absent list);
  - B and C in test PC, now recording PC, PA, PE (one product start per way in; mandatory SMBIOS =yes control; add-ons unsigned/self-signed/db-signed in loader/addons and beside the UKI; four unsigned extension images);
  - E (sealing.md 2.6 narrowed, stale lines removed; dev-image.md; group comment).
  - Not run locally: the integrity test itself (needs x86 Secure Boot firmware); the add-ons are built in CI by ukify from the sealing tools.
  - Waiting for the base run. imdsd: systemd-imdsd is 'Cloud Instance Metadata Access (IMDS)', for cloud VMs; nothing of ours uses it (no reference outside the preset).
- 2026-12-19T07:22Z Base run 50459389135 dispatched on 89f173bb (workflow_dispatch, as before).
  - Waiting with os/tools/ci-wait (one call per pass, at least two minutes apart; usual length about 50 minutes, so a question at 60).
- 2026-12-19T07:55Z Coordinator: read the whole diff of 89f173bb (17 files, 835 lines): the parser follows what I remember of proc_cmdline_get_bool (a bare key marks it found and keeps an earlier value; a value that is no boolean leaves the import on, and the parser then says on, the safe direction);
  - the product-side control is now part of the verdict; the extension units are masked in the element that every image takes.
  - Sent to both outside readers for a second reading at 07:58 UTC, with the diff in the prompt and their inputs closed, while run 50459389135 builds;
  - a reading that is not back in 60 minutes gets looked at
- 2026-12-19T08:10Z Run 50459389135 (89f173bb): failed. lint (both arches): python3 -I -m unittest test_kargs did not import the module (Ran 1 test, errors=1), as both readers said; the step failed loudly.
  - Integrity memory: PC failed only on the product's SMBIOS control (import on, credential not applied: 'Failed to unseal secret using TPM2: No locks available', the shared TPM in dictionary-attack lockout after many starts of two images);
  - PE failed as both readers predicted (control staged only loader/extensions; markers written by hand were not on the console). PA passed (unsigned/self-signed refused, db-signed taken).
  - Product negatives showed 'Secure boot enabled' and two skip lines each.
- 2026-12-19T08:10Z Second readings (astra2, neon2), checked against the code and the 261.5 / bootc 1.17.6 sources.
  - Accepted and done: (1) results pass only when every mandatory check ran and held (Verdicts class; exception or failed SSH = fail);
  - (2) PE stages and judges each of the four images one by one, sysext and confext by each tool's own exit status and refusal line;
  - TEST boot asserted (nothing merged by either tool, no /.extra, no marker), start 3 requires SSH;
  - (3) confext control: the image mounted by systemd-dissect and its tmpfiles line run, marker read from dmesg (tried in the Mac VM: fires); claim narrowed in crit_pe and sealing.md;
  - stub pickup NOT observed: neither CI nor my VM trial saw it (PCR 13 identical with images in both folders, in one, and none: my earlier 'PCR 13 extended' was an inference, withdrawn);
  - (4) kargs.py: separators only ' \t\n\r' (WHITESPACE), one joined line for kargs.d, NUL ends the line;
  - flags read in proc-cmdline.c 184: EXTRACT_UNQUOTE|EXTRACT_RELAX|EXTRACT_RETAIN_ESCAPE, so backslashes are ordinary (extract-word.c 120, 142), docstring fixed;
  - bootc 1.17.6 parse_kargs_toml: arches.iter().any(), so an empty match-architectures matches nothing (kargs.py already did; unit case added);
  - 22 unit tests pass; both gates now require the exact switch list;
  - (5) tests run directly with python3 -I os/tests/test_kargs.py;
  - (6) skip lines told apart by PID 1's two 'running in system mode' lines, one each required;
  - (7) PA control: db-signed add-ons carry =yes with the global credential planted and must apply it;
  - (8) every product start requires 'Secure boot enabled';
  - (9) all eight sysext/confext units masked, lint requires every such unit masked, no ExtensionImages=/ExtensionDirectories= in unit files, no other sysext/confext config;
  - ImagePolicy=~ (deny, image-policy.c 365) tried on the TEST image: tools run, report nothing merged, refuse an image; sealing.md says the masks rest on the transient /etc (spec 21 2.6);
  - (10) add-on stub by architecture, podman cp errors other than missing fail, initramfs check tells no match from no listing, sealed variants from the step's conditions, docs narrowed.
  - Also: each product start now runs on a fresh copy of the TPM state taken after sealing (the lockout above), and the SMBIOS control runs first.
  - Rejected: none. Not done (per brief): initrd-side positive control. Commit 2b? see next entry.
- 2026-12-19T08:10Z Commit f0926549 pushed on base/esp-credentials (merged origin/main first); base run 50463724397 dispatched by hand.
  - Waiting with ci-wait (one call per pass, at least two minutes apart; question at 60 minutes).
- 2026-12-19T08:12Z The coordinator asked what put the shared TPM into lockout in run 50459389135. From its serial logs: the five TEST starts each ended orderly ('reboot: Power down', after systemctl poweroff over SSH).
  - None of the product starts did: each was ended by the harness (vmtest.VM.stop: SIGTERM to QEMU, so no TPM2_Shutdown), which is a non-orderly shutdown for the TPM.
  - No unseal was tried before the control: in the four negative starts PID 1 skipped the import, so nothing was decrypted, and no unseal failure appears in either log.
  - The lockout ('Failed to unseal secret using TPM2: No locks available') showed at the fifth product start, right after four non-orderly ends.
  - In run 50452183764 the same control came after a single product start and worked.
  - My reading, not verified in this run (the test prints no swtpm counters, and I did not read libtpms's source):
  - TPM 2.0 adds one to failedTries at TPM2_Startup after a non-orderly shutdown (when recoveryTime is not 0), and a TPM state that swtpm creates itself has a low maxTries (3, as I remember the libtpms default).
  - So it is the test's own doing (many VMs ended without shutdown on one TPM state), and the fix of a fresh copy of the state per start removes it.
  - For real machines the same rule would apply to power cuts on a real TPM (with the maker's maxTries and recoveryTime), and it locks out only objects without noda.
  - The machine area's key is created with noda (rouge-machine-area: tpm2_createprimary ... noda), and in the locked-out start the machine area still opened.
  - A credential sealed by systemd-creds is not noda and was refused. Whether a credential that fails to decrypt (a policy mismatch, not a wrong password) also raises the counter was not shown here.
- 2026-12-19T09:07Z Base run 50463724397 on f0926549: success on every job (55.0 min). Lint, both arches: 22 parser unit tests ran and passed;
  - the switch exactly [no] in rouge and rouge-nvidia and [no, yes] in rouge-test; all eight sysext/confext units masked and the no-image drop-ins in every image;
  - no systemd-sysext in any initramfs. Signed UKIs: product [no], TEST [no, yes].
  - Integrity memory: PC, PA and PE pass. PC: all four TEST controls applied;
  - the product's SMBIOS control applied the credential;
  - each of the four negative product starts had Secure Boot on, the switch exactly [no], one skip line in the initrd and one on the root, no credential taken in, no marker.
  - PA: db-signed add-ons in both places, carrying =yes, were taken and the credential applied (control, and the limit shown); unsigned and self-signed ones in both places changed nothing.
  - PE: each of the four images listed, refused by the policy (exit 1) and its marker written when let in by hand; the TEST boots with the four on the ESP showed nothing merged, no /.extra, no marker;
  - the product showed no marker. Ready for the coordinator's reading; the branch has not merged main past 114503c9 (Node).
- 2026-12-19T09:10Z Coordinator: read the last round's changes (the parser, the policy drop-ins, the eight masks, how a result now passes only when each of its checks ran) and the evidence of run 50463724397 in its report:
  - PC, PA and PE pass with every control holding (the product's control and the db-signed add-ons apply the planted credential; each negative start shows Secure Boot on, the switch exactly [no], PID 1's skip line once in the initrd and once on the root, no credential taken in; the four extension images are each listed, refused and shown to work when let in by hand).
  - Merged into main with decision D178 and spec 21 section 2.7 brought to what is built; conflicts with the Node merge resolved by me (the memory group now runs M1, D1, N1 and PC).
  - The TPM lockout in the earlier run: the test's own doing by the agent's reading (four VM ends without a TPM shutdown on one TPM state), not verified;
  - the question it raises for real machines (what repeated power cuts do to TPM-sealed things that are not exempt from the lockout) is added to T248
- 2026-12-19T09:10Z checked: The names the product honours are written in a spec (none, or a short list with reasons)
- 2026-12-19T09:10Z Its two remaining items are carried by the follow-ups and close there: the SSH announcement by T247 (what the preset enables), the PCR 12 question by T248
- 2026-12-19T09:11Z done
