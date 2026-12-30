# Sealing: what the image binds to the machine today

Task T229. Written for whoever adds a second backend beside the TPM, first the Apple Silicon work: those Macs have no TPM, and that team proposes a backend on the Secure Enclave. This page says what exists on `main` today, file by file. Section 5 is a proposal, marked open; it is not a decision. Decisions are the OS coordinator's and the owner's, and the design they come from is in specs [04](../../specs/04-state-model.md) sections 3.6 and 8.4 and [21](../../specs/21-boot-integrity.md).

"Read in our tree" means read in this repository. Statements about systemd are about the version we ship, 261.5, and say where they come from: systemd's documentation or source, not our tree.

## 1. The short version

- **Nothing of ours is sealed.** No secret of ours is a blob encrypted by the TPM and stored on disk. Our code uses the TPM for one thing: it asks the TPM to compute an HMAC of a fixed label with a key the TPM derives from its own seed. The same answer comes back at every boot, and nothing secret is stored.
- **That is done in two places:** the machine ID in the initramfs (a shell script that calls `tpm2_createprimary` and `tpm2_hmac`), and the machine area's key after the root is up, which asks `machine-secret` (section 5), whose `tpm2` backend calls them (T260).
- **Neither is bound to the boot state.** No PCR, no signed policy, no password. Any system booted on the same machine gets the same values. The specs' design binds them to our signed boot policy; that part is not built.
- **The UKI carries no signed PCR policy.** The sealing step signs for Secure Boot only.
- **Without a TPM** the image starts, but the machine area does not open, so the account service does not start and no account can exist. This is the gap a second backend fills.
- **One TPM use that is not ours:** systemd applies credentials left on the EFI system partition when they decrypt with this machine's TPM, with no PCR policy needed. Product images import no system credential (task T218, section 2.6).

## 2. Every secret or value tied to the machine

### 2.1 The machine area's key

The machine area is a 128 MiB LUKS2 image with btrfs inside, `/var/lib/rouge/machine/machine.area`, on the `@machine` subvolume. It is mounted at `/var/lib/rouge/area`. Its key is the only real secret our image derives from the TPM.

| | Today | From |
| --- | --- | --- |
| What it is | 32 bytes from `machine-secret key machine-area`: HKDF-SHA256 of the backend's answer for the label `rouge machine-area v2`, with the info `rouge/machine-area/tpm2`; the answer is the TPM's HMAC-SHA256 of that label. The key of LUKS2 slot 1. Areas made before T260 had slot 0, keyed with the HMAC of `rouge machine-area v1` as 64 hex characters; they are migrated (below) | `os/files/machine-area/rouge-machine-area`, `machine-secret`, `machine-secret-tpm2` |
| The TPM key | A primary keyed-hash key in the owner hierarchy, made at every boot with `tpm2_createprimary -C o -G hmac -g sha256 -a 'fixedtpm\|fixedparent\|sensitivedataorigin\|userwithauth\|sign\|noda'`, empty authorization value. A primary key is derived from the hierarchy's seed and the template, so it is the same at every boot until the TPM is cleared. It is flushed after use | same |
| Bound to | This TPM's owner seed, nothing else. No PCR, no policy, no password. `noda`: no dictionary-attack lockout (it guarded nothing with an empty authorization, and power cuts were counted as failures until the TPM refused the key; spec 23 section 6.9) | same; spec 23 section 2.1 |
| Session | Plain, not encrypted: the result can be read off the bus of a discrete TPM | script header; spec 23 section 2.1 |
| Who creates the area | `rouge-machine-area start`, on the first boot where `machine.area` is missing: made as `machine.area.new`, formatted (`luksFormat`, slot 1, PBKDF2 at 1,000 iterations, label `rouge-machine`), btrfs made, then renamed. A half-made area is never used | script, `create` |
| Who opens it | `rouge-machine-area.service` (`Type=oneshot`, `RemainAfterExit=yes`, wanted by `multi-user.target`). It runs `cryptsetup open --key-file <(machine-secret key machine-area) --keyfile-size 32 --key-slot 1 --disable-external-tokens`: the key comes through a pipe, and a short or empty answer is an error. Only that slot and no token: a token planted in a replaced header is never tried. An area made before T260 (slot 0 only) is opened with its old key and migrated: the new key added to slot 1 and proven with `--test-passphrase`. Slot 0 is kept: the previous image, which bootc keeps and a failed update goes back to, knows only slot 0, and the rule is that what a new image writes, the previous image must still open. Removing slot 0 is a later step, for a release from which no image before T260 can be gone back to. Any failure keeps slot 0 and the area open. An area made new by this image (slot 1 only) does not open under an image from before T260; that is a fresh install followed by a switch to an older image, which is not supported (integrity tests MS1 and U3, U3 with a rollback) | `os/files/machine-area/rouge-machine-area.service`, script `open_new`, `open_old`, `migrate` |
| When | After the root and `/var` are up: after `systemd-tmpfiles-setup.service`, with `RequiresMountsFor=/var/lib/rouge/machine` (the `@machine` mount made by `os/files/bootc/rouge-data-mounts`), ordinary default dependencies, so after `sysinit.target`. Before `rouge-accounts.service`. It waits up to 10 s for `/dev/tpmrm0` | unit; script |
| When it is closed | Only at shutdown, after the services that keep files in it have stopped: the account service, NetworkManager (T897) and Bluetooth. Each has `After=rouge-machine-area.service`, and systemd stops in the reverse order of the start. While NetworkManager runs, the area cannot be closed: systemd gives the service a mount of its own there (`StateDirectory=`; MS1 and MS2 found no other holder on 2026-12-24), so whoever closes it by hand stops NetworkManager first. BlueZ, `rouge-bluetooth`, `rouge-network`, UPower, the idle guard and the computer's answers stop with the area (`PartOf=`). Closing it so disconnects Bluetooth keyboards until it is opened again. A call to the socket of `rouge-bluetooth` or `rouge-network` while it is closed starts that service, and so opens the area again | `rouge-accounts.service`; `50-rouge-network.conf`; `50-rouge-bluetooth.conf`; the shutdowns in base run 51482816710; MS1 and MS2 in run 51490033752 |
| Before opening | Makes the `@machine` folder root's alone (0700) and refuses a link or a non-regular file in place of the image | script, `secure_dir` |
| Stored on disk | Nothing secret. The key goes from `tpm2_hmac` through pipes to `cryptsetup`, never through a file, an argument or the environment (machine-secret is waited for before cryptsetup reads the pipe, so a refusal never reaches cryptsetup. Seen in MS1: a sample of the processes' command lines and environments, taken from `/proc` in a loop while the unit migrates an area, about 1,700 passes in a minute, and the journal hold neither key; a sample, not proof that no process ever did). The TPM key's context file, the TPM's handle for this start, is in a root-only folder under `/run` while the backend runs | `machine-secret`, script |

What it holds (read in our tree):

- `shared/`: shared config. `shared/computer/`: the computer's language, keyboard, time zone and name ([computer-answers.md](computer-answers.md)). `shared/bluetooth/`: the paired Bluetooth devices and their keys, BlueZ's own files. `shared/networkmanager/`: the saved networks and their passwords, NetworkManager's own files (T897). `shared/networkmanager-state/`: whether Wi-Fi is on, NetworkManager's own file (T2344).
- `accounts/`: the account service's durable files (section 2.2).
- `crash/`: kernel crash records copied from pstore at boot (`os/files/crash-logs/rouge-crash-logs`).
- `dev/ssh_host_ed25519_key`: on the TEST/dev image only, and only on a machine given a developer key (`os/files/test-dev/rouge-dev`, `host-key`).

When it cannot be opened (read in the script and the units; the no-TPM case also measured by integrity test D3, task T216):

| Case | What happens | Recoverable? |
| --- | --- | --- |
| No TPM device | If the firmware says there is none (`/usr/libexec/rouge/tpm-expected`, T260), the script logs "no TPM on this machine (...); the machine area cannot be opened (no TPM-less mode yet)" at once; if a TPM is expected and does not appear, it waits 10 s as before. Then the unit fails. The system starts, `degraded` | Nothing to recover: no area was ever made. No account can be made either |
| TPM present, image missing (first boot) | The area is made | — |
| TPM refuses the key | The unit fails (`set -eu`). Nothing is recreated | Next boot, if the refusal was passing |
| PCR change (update, firmware change, Secure Boot switched off) | No effect: nothing is bound to PCRs. The area opens | — |
| TPM cleared (including systemd's factory-reset path, `systemd-tpm2-clear.service`, off in our preset), TPM or main board replaced, disk moved to another machine | The seed changed, so the key changed. `cryptsetup open` fails and the unit fails. The existing image is never replaced (spec 23 section 2.1, test O8) | Not by the system. The area's contents are lost. Users' folders are intact and still open with their password or recovery key, but the account service does not start without the area, and taking a folder back into a new area is not built: its header copy is signed by the old area's key (spec 26 sections 7 and 11). Someone must delete `machine.area` by hand for a new, empty one to be made |
| Another OS booted on the same machine | It computes the same key and opens the area, reads and rewrites it | That is the open gap of Q138, not a failure case |

**Administrators' keys to the area (task T2362, the first half of the way back).** Each administrator's folder holds 32 random bytes in `rouge/area.key`, in its root-only part, which the person's programs never see, and the area's LUKS2 header has a key slot for them (PBKDF2 at 1,000 iterations), named by the account's ID in a token of type `rouge-area-key`. Slots 8 to 31 are these keys' (24 administrators); 0 and 1 stay the keeper's. The account service keeps them up (`os/accounts/src/area_key.rs`): the key and slot are made at an administrator's sign-in, or at once when somebody signed in is made one; they go at the change when the person stops being one or the account is erased, by the account's name in the token, whatever other record cannot be read (a folder that is shut then loses its file at the next sign-in). A slot named only for accounts that are no administrator is also removed at the next change of accounts or start of the service, unless a record cannot be read. A slot with no token stays: a cut can leave an administrator's working key that way, and their next sign-in names it. An earlier slot of somebody goes only after its replacement is added, tried, named and synced. Adding a slot is authorised by the keeper's key, which the service asks `machine-secret` for, with one limit of time over the whole call and without holding anything that another sign-in waits for; removing a slot needs no key. `rouge/area.mark`, which says which area the key was made for, is written before anything in the area is, then the key, then the slot; if the mark cannot be written the area is not touched. A full disk or a failing keeper keeps nobody out: the next sign-in tries again. If the key does not open an area with another mark, or the header is not as we make it (flags stored in it included), nothing is changed, the log says so and `rouge-accounts list` shows `"area_key": "does_not_open"`. Every look at the header is at a copy in memory, since libcryptsetup repairs a header as it loads it. New areas have a 64 KiB header, which holds all 24 administrators; an area with the earlier 16 KiB one takes 12. Past that, `list` shows `"no_room"`. An image from before this ignores the slots, the tokens and the files.

`rouge-accounts area-open [--check] FOLDER` (root, without the service) opens the area with the key of an administrator's folder whose top level is mounted at FOLDER. It tries only slots made as ours are (AES, PBKDF2 of at most 1,000 iterations, a data segment encrypted with AES), with a limit on memory and time, and prints only fixed sentences.

Not built yet: the start-up screen that asks an administrator to sign in when the keeper's key opens nothing, the binding of the chip's key, and setting aside an area that a key does not open (D110). So today a keeper that refuses still leaves the area closed at start.

### 2.2 What the account service keeps in the area

The account service (`os/accounts`, spec 26) calls no TPM. It keeps these in `accounts/` (`os/accounts/src/store.rs`):

- `key`: 32 random bytes, made by the service at its first start (`Area::key`). It signs, with HMAC-SHA256, the copy of each record kept in the LUKS2 header of the user's folder image. Its only protection is the area's encryption: it is as strong as the area's key, and today any system booted on the machine can read and change it.
- `users/<name>.json`: the records, which hold the volume-key check and key-slot fingerprints, the administrator flag, the IDs.
- `intents/`, `revoked`: changes in progress, and the volume-key checks of wiped accounts.

Users' folders are LUKS2 images keyed by the password (argon2id) and a recovery key (PBKDF2), nothing else (spec 26 section 4; `os/accounts/src/steps.rs`). The TPM binding of user folders decided in D120 is not built: the record format leaves room for a slot kind for it.

The unit: `rouge-accounts.service` has `Requires=` and `After=rouge-machine-area.service` (`os/accounts/own/rouge-accounts.service`), and its start-up opens the area's `accounts/` folder and its `key`, panicking if it cannot (`os/accounts/src/own.rs`, `expect("the machine area's key")`). No area, no service.

### 2.3 The machine ID

Not a secret ("an identifier, not a secret", says the script), but it is the other value derived from the TPM, and it uses the same mechanism, so a backend has to provide it too.

- `os/files/bootc/dracut/90rouge-machine-id/`: a dracut module. `rouge-machine-id.service` runs in the initramfs, after `bootc-root-setup.service` has mounted the OS at `/sysroot`, before `initrd.target`. It makes the same kind of primary key (same template), takes the HMAC of `rouge machine-id v1`, formats the first 128 bits as a version 4 UUID, and writes it to `/sysroot/etc/machine-id` (the in-memory `/etc`), before PID 1 of the real system reads it.
- Bound to: the TPM's owner seed only. Another system on the machine derives the same ID.
- Whether to wait for a TPM: `tpm-expected` (from `rouge/machine-area.bst`, copied into the initramfs) reads what systemd's `ConditionSecurity=tpm2` reads (our loader's `LoaderTpm2ActivePcrBanks`, ACPI's TPM2 table, the event log), plus a device already there and a TPM in the device tree. It says "none" only when every one of them says no: unlike systemd, a loader's 0 with an ACPI TPM2 table or an event log is a TPM expected. Only its own "no" (exit 1) skips the wait: a TPM the firmware reports but whose device is not there yet is waited for (5 s), and so is anything it cannot judge (T260; unit tests `os/tests/test_machine_id.py`).
- A TPM expected and not answering in 5 s: nothing is written, and systemd makes a new ID for that start, as before.
- No TPM (the firmware says so): the ID kept in `machine-id` at the top of `@machine` (the root's own btrfs, mounted read-only in the initramfs for the read). `rouge-machine-id-keep.service` writes it at the first start, from the ID systemd made at random, so the first start's ID is every later start's. A file that is not exactly one ID (33 bytes, lowercase hex and a newline, root's with mode 600, not a link) is refused and left as it is; the keep service then fails and says why, and that start's ID is not kept. A person removes the file to have a new one kept. With a TPM nothing is kept there. Integrity tests D3 and E1.
- TPM cleared or replaced: a new ID. Nothing of ours keys anything to the ID, as far as this tree shows.

So the backend is needed in two places: in the initramfs, with only what dracut put there (today: `tpm2_createprimary`, `tpm2_hmac`, the TCTI device library and the TPM drivers), and in the running system.

### 2.4 Measured boot: who extends which PCR

Nothing of ours extends a PCR or reads one. What extends them is the firmware and systemd:

| PCR | What | By | Source of this statement |
| --- | --- | --- | --- |
| 0 to 7 | Firmware, boot programs, Secure Boot state and keys (PCR 7) | Firmware | Spec 21 section 3.1. Integrity tests B0 and T10 record PCR 7, 11 and 12 with Secure Boot on and off (`os/tests/integrity.py`); with it off, PCR 7 differs and PCR 11 does not |
| 11 | Every section of the UKI, the `.cmdline` with the composefs digest included, then the boot phases | systemd-stub; systemd-pcrphase for the phases | systemd's documentation (TPM2 PCR measurements page), as summarized in spec 21 section 3.1. Whether the pcrphase units run on our image was not checked here; nothing of ours disables them |
| 12 | Command line, add-ons and credentials the stub accepted, the ESP's `loader/credentials/*.cred` included | systemd-stub | Same; and task T216's reading of systemd 261.5's source |
| 15 | Machine ID and similar | systemd | Same; not checked on our image |
| NvPCRs | systemd's NV-based registers | Nobody: off (below) | `os/files/presets/50-rouge-no-nvpcr.conf`; integrity test TT1 |

Turned off by us:

- `systemd-tpm2-setup.service` (the main system's half): kept from running by a condition never met (`os/files/presets/50-rouge-no-tpm2-setup.conf`). The initramfs half still runs and creates systemd's storage root key (SRK) if missing. Nothing of ours uses the SRK.
- NvPCRs (task T1548): their four definitions are masked in the system and in the initramfs, and `systemd-pcrproduct.service` and `systemd-pcrlogin@.service`, which would write one, do not run. With them a power cut counts as a failed try on the TPM, and it no longer should. A TPM that already has the indices keeps them, unwritten and unused, and an `nvpcr-anchor.*.cred` file that an earlier image left on the ESP stays and is read by nothing. An encrypted partition must not be set to measure into an NvPCR (`tpm2-measure-keyslot-nvpcr=`, which systemd's partition discovery sets for an encrypted root): it would fail. Ours are not opened that way.
- The seven `systemd-pcrlock-*` services: off by our preset (`os/files/presets/10-rouge.preset`). With `/var` in memory they made a new NV index at every boot (Q131).

Left on: `systemd-pcrextend.socket` (measurements on request, for root; nothing of ours asks). `systemd-tpm2-clear.service` and `systemd-factory-reset.socket` are off until our reset is designed (D110).

### 2.5 Signing, and what does not touch the TPM

`os/tools/seal-image` signs systemd-boot and the UKI for Secure Boot (`systemd-sbsign`, `db.key`), signs kernel modules (`sign-file`, `module.key`), and puts the composefs digest on the UKI's command line. It calls `bootc container ukify` with Secure Boot keys only and no PCR key, so the UKI has no `.pcrsig` or `.pcrpkey` section: there is no PCR policy signed by our key (read in `seal-image`; that `ukify` adds those sections only when given a PCR key is from systemd's documentation). Keys are TEST keys today (D133); no release key exists (spec 21 section 6).

**The key that signs is a generation's (D440, spec 21 section 5).** The firmware's db holds two offline certificates; `db.key` and `db.crt` are the generation's key and a certificate one of them issued (`os/tools/test-keys` makes test ones, with a second generation). Sealing labels the image with the generation (`org.rouge.boot.signer`: the SHA-256 of the certificate's to-be-signed part, read from the signed UKI), and the updater does not stage one that dbx lists. A notice that withdraws a generation is made by `os/tools/revoke-signer` (tests only, so far), committed under `os/files/update/dbx/` and carried by every later image; `rouge-update keys` hands it to the firmware once everything the computer needs to start is of a later generation (`os/files/update/rouge_signer.py`). A start file that is not its version's own makes the notice wait until that version is replaced; so does a start from another partition, or from a file the updater does not replace that is signed with the older key. A computer installed from an image that carries a notice has no kept version, so it waits until its first update. The installer that enrolls the keys is to put the notices into dbx with them (D428, not built); nothing enrolls keys on a real computer yet. Sealing refuses an image that carries a notice it cannot use: one not signed by the key-exchange key, in a form firmware does not take (SHA-256, no signed attributes), without a date, or naming a certificate the computer starts from. As soon as an image carries a notice, a release's key folder needs `KEK.crt` and both offline certificates beside `db.crt`: without the offline ones the build cannot hold a notice against them, and only the computer's own check is left. A notice for the development computers (signed by the KEK in `os/files/image-policy/keys`) is left out of an image sealed with another KEK, a job's throwaway keys: without this, the first real notice would stop every such sealing.

Sealing needs the relink kit of the image's kernel in its tools (the module certificate goes into the kernel with it). It stops, naming the kernel's release and the kits the tools hold, when the kernel has an empty certificate slot (ours and a hardware variant's) or no configuration to read, and the tools hold no kit for that release. It seals a kernel as it is, without the module steps, only for a kernel with no slot (freedesktop-sdk's, signed by its own build) and when told the kernel is not ours (`SEAL_KERNEL_NOT_OURS=1`, which `os/tools/swap-kernel` sets without `--kit`). Self-test: `os/tools/seal-image-test`.

The update path (bootc) does not touch the TPM: since nothing is bound to PCRs, an update needs no re-enrollment and changes nothing for the area.

The initramfs has no disk unlock: `os/files/bootc/dracut-rouge.conf` leaves out `crypt`, `systemd-cryptsetup`, `fido2` and `pkcs11`. The root is not encrypted (spec 04 section 1.3). So `systemd-cryptenroll` and `systemd-cryptsetup` are not used anywhere in our image.

### 2.6 Credentials from outside the signed image (task T218)

`systemd-creds` and PID 1 can decrypt credentials with the TPM. We use none of that ourselves. But, as read in systemd 261.5's source by task T216 and confirmed by integrity test D2 (base run 50414087971): files under the ESP's `loader/credentials/` are passed on by systemd-stub (measured into PCR 12), PID 1 in the initrd copies them unread to `/run/credentials/@encrypted`, and each unit that imports one has PID 1 decrypt it when the unit starts. A credential encrypted to this machine's TPM with an empty PCR policy (what `systemd-creds encrypt --tpm2-pcrs=` gives) decrypts, so anything that once had root and the TPM on a machine, or another system started on it, could leave settings applied at every start. A null-key credential is refused under Secure Boot with a TPM; a plain-text one under a name a stock unit imports makes that unit fail.

**Decided (OS coordinator, 2026-12-19):** every image carries `systemd.import_credentials=no` on its signed command line (`os/files/bootc/40-rouge-credentials.toml`). PID 1 reads it in the initrd and again after the switch to the root (`src/core/import-creds.c`, `import_credentials`), before any import: nothing from the ESP, SMBIOS type 11 or QEMU's fw_cfg reaches `/run/credentials`, and PID 1 logs "systemd.import_credentials=no is set, skipping importing of credentials." twice. The TEST/dev image turns the import back on with `systemd.import_credentials=yes` in a later file (`os/files/test-dev/90-rouge-test-credentials.toml`; bootc puts kargs.d files on the line by name, and for this switch the last occurrence wins, `src/basic/proc-cmdline.c`), for the dev door and the tests that give credentials through SMBIOS. Nothing of ours uses imported credentials in the product; the 24 stock units that import some (gettys, firstboot, sysusers, tmpfiles, sysctl, vconsole, journald, networkd, resolved, udev and userdb loaders, fsck, quotacheck, homed's first boot, imdsd) find none and run as without them (checked on the TEST image with the switch given at start: system running, no unit failed). When something of ours needs a credential (an installer, provisioning), the move is to systemd 263's `systemd.import_credentials_filter=`, a named list.

What the claim is, exactly: **product images do not import system credentials.** In a VM the host can undo that (below) and can add any kernel argument it likes; on hardware it rests on Secure Boot's `db` holding only signers we trust; and an older signed UKI without the switch would still start until rollback protection exists. No UKI without it has been or will be signed with a real key: only TEST keys exist so far.

Checked:
- The image job's lint (`base.yml`) reads each image's `kargs.d` with `os/tools/kargs.py`, joined into one line as bootc 1.17.6 joins it (TOML, file names in byte order, `match-architectures`, an empty list matching nothing), and reads `systemd.import_credentials=` the way our reading of systemd 261.5's source says PID 1 does (words split on space, tab, newline and carriage return only, quotes removed and an open quote running to the end, backslashes kept, the line ending at a NUL, the hyphenated key, a bare key, a value it cannot parse, `rd.`; unit tests in `os/tests/test_kargs.py`, run by the job). It does not rest on that reading alone: the switch's occurrences must be exactly `[systemd.import_credentials=no]` in a product image and `[=no, =yes]` in the TEST image, so any other spelling fails the build. No bootc install configuration (`bootc/install/*.toml`) may carry the switch; bootc does not use their kargs with a prebuilt UKI anyway.
- The integrity job applies the same reading and the same exact list to each sealed UKI's command line: `uki-cmdline.txt` is the `.cmdline` section that `seal-image` reads back from the signed UKI file after ukify has built and signed it. A variant the job was asked to seal without that file fails the job.
- Integrity test PC: on the TEST image, one start per way in shows that each works on the machine (a credential sealed to the TPM with no PCR policy, planted on the ESP globally and beside the UKI; one through SMBIOS; one through fw_cfg). The product is then started once per way in, each time on a copy of the TPM state the credentials were sealed with: Secure Boot on (the kernel says so), the credential does not apply, PID 1 takes no credential in, the command line carries the switch exactly once, `=no`, and PID 1 logs the skip once in the initrd and once on the root (told apart by its own start lines). Its control, run first: the same product with the SMBIOS string `io.systemd.stub.kernel-cmdline-extra=systemd.import_credentials=yes` applies the planted credential; it must.

Limits, recorded:
- **systemd-stub appends SMBIOS `io.systemd.stub.kernel-cmdline-extra=`** to the command line, outside confidential VMs, under Secure Boot too (`src/boot/stub.c`, `cmdline_append_and_measure_smbios`; measured into PCR 12). In a VM the host sets SMBIOS and turns the import back on (test PC's control does exactly that); the host of a VM owns the guest anyway. On hardware, SMBIOS tables are built by the firmware; type 11 strings are set by the vendor or in firmware set-up tools. Linux exposes the tables read-only (`/sys/firmware/dmi`); we know of no interface by which the running system sets type 11 strings for the next start, but could not establish it for every vendor's tools.
- **UKI add-ons** (`*.addon.efi` in `loader/addons/` or the UKI's `.extra.d/`) append their `.cmdline` after ours, and are loaded with the firmware's `LoadImage` (`src/boot/stub.c`, `load_addons`, `shim_load_image`): under Secure Boot only an add-on that `db` (or a shim's MOK list) accepts is taken. Integrity test PA, with the global credential planted: unsigned and self-signed add-ons carrying `systemd.import_credentials=yes`, in both places, change nothing on the product; the same add-ons signed with its `db` key, in both places, are taken and make the credential apply (the control, and the limit shown). So the switch holds as far as `db` holds only signers we trust: our key (we sign no add-ons), and on a machine that keeps Microsoft's third-party UEFI CA, anything Microsoft signed (spec 21 section 2.1).
- **An older signed UKI** without the switch would still start, until rollback protection exists (spec 21). Only TEST keys have signed anything so far.
- The PCR 12 binding of the machine area is not part of this.

**System and configuration extensions** (`*.sysext.raw`, `*.confext.raw`): systemd-stub 261.5 reads them from `loader/extensions/` and beside the UKI, signed or not, and packs them into the initrd's `/.extra/` (`src/boot/stub.c`; read, not observed: neither our tests nor a trial in a VM have seen the stub take them, and PCR 13 did not change in that trial). Nothing of ours uses extensions, and none is merged: the initrd has no systemd-sysext (`dracut-rouge.conf` leaves its module out, and the image job fails if the initramfs carries it); on the root, nothing copies `/.extra` past the initrd; every sysext and confext unit systemd ships is masked (the image job fails on one that is not, and on any unit using `ExtensionImages=` or `ExtensionDirectories=`); and drop-ins in `sysext.conf.d` and `confext.conf.d` set `ImagePolicy=~`, no image at all, for anything that still calls the tools (`rouge/presets.bst`). The masks are in `/etc`, which is rebuilt from the signed image at every start (spec 21 section 2.6), so a root that once ran cannot remove them for the next start. systemd 261.5's `systemd-sysext` does not read `systemd.image_policy=` from the kernel command line (only `gpt-auto-generator` and udev's image dissection do), so no such argument is used. Integrity test PE: on the TEST image, each of four unsigned, correctly labelled images (two system, two configuration; global and beside the UKI) is listed by its tool and refused by the policy, and its `tmpfiles.d` line writes its marker when let in by hand (a system one merged with a permissive policy; a configuration one read from the image mounted by `systemd-dissect`, because a confext merge does not show in our overlay `/etc`); with the four on its ESP, the TEST image shows nothing merged and no `/.extra`; the product, with the four on its ESP, shows no marker. For configuration images the test therefore shows the unit masked, the policy refusing and no tool in the initrd, not a merge that would have been seen.

The dev image's own credential, `rouge.dev.authorized_keys`, is plain text on purpose and read by our script from `/run/credentials/@encrypted` without decryption (`os/files/test-dev/rouge-dev`); it seals nothing.

### 2.7 The signed start file, and the picture of start-up (T217, D424)

The start file (UKI) that `seal-image` makes and signs holds systemd-stub, the kernel, the initramfs, the command line, the boot entry's `os-release` and, since D424, a picture: the `.splash` section, `/usr/share/rouge/splash.bmp` of the image (`os/files/splash/make-splash`, a placeholder for now). The stub measures the sections and then draws the picture, centred on black and never scaled, before the kernel starts. `seal-image` adds it when the image has the file, so an image from before still seals, and stops if the signed file does not hold those bytes.

What keeps it on the screen until the desktop draws:

- The kernel's text console takes the screen only when there is text to show (`FRAMEBUFFER_CONSOLE_DEFERRED_TAKEOVER`), and the kernel draws no logo of its own (`os/elements/kernel/linux.bst`).
- The product images start with `quiet loglevel=3 vt.global_cursor_default=0` (`console-kargs` of `os/elements/oci/image.bst` and `oci/nvidia/image.bst`). These are for every console, the serial one too: the journal has the kernel's lines, and the serial console shows only levels 0 to 2 of them.
- The TEST and development image keeps its text: none of the three, so the picture is there only until the kernel's first line.

What brings text to the screen on a product image: the first thing written to a virtual console. Today that is the login prompt on the first one (`getty@tty1`), until a desktop takes its place; systemd's status lines when a unit fails or takes long (`ShowStatus=auto`, `50-rouge-quiet-console.conf`); and a kernel message of level 0 to 2. A kernel panic before the console has taken the screen is drawn by `DRM_PANIC`, where the graphics driver supports it, and not as text.

Checked: the lint job reads that every image holds the picture, that the product images' `kargs.d` has the three words and the TEST image's none; the integrity job reads the same from each signed command line; test P3 reads the product image's screen in a VM from power on to the login prompt; P2, PN and PC, which read the kernel's lines on the serial console, give their product starts an add-on signed with the product's key that sets `loglevel=7`.

## 3. What depends on the machine area

| Depends | How | Without the area |
| --- | --- | --- |
| `rouge-accounts.service` | `Requires=`, `After=` | Does not start. No user is known to the system (it is also the userdb source), nobody can sign in, no account can be made |
| `rouge-computer.service` and the watch that starts it | `Wants=`, `After=`, a condition on the mount | Not run: the list of answered questions is not there. localed, timedated and hostnamed answer as the image does (localed names no language), and refuse a change (a new keyboard holds for that start only) |
| `rouge-crash-logs.service` | `Wants=`, `After=` | Copies nothing; the records stay in pstore for a later boot |
| `bluetooth.service` | `Wants=`, `After=` (`os/files/bluetooth/50-rouge-bluetooth.conf`) | Starts, with its folder in memory: what is paired then is forgotten at the next start |
| `sshd` on the TEST/dev image | `Wants=` (`os/files/test-dev/sshd-rouge-dev.conf`) | Starts with a host key for this start only |
| `rouge-dev-user.service` (dev image) | waits for the account service | Fails: no test account |

Not dependent on it: the boot itself, the OS's integrity (Secure Boot and composefs), the network, SSH by key on the dev image. Of shared config, the network is not stored in the area yet, so it is not lost either; it is not kept at all (`/etc` and `/var` are in memory).

A machine without any backend therefore starts and runs, but has no accounts, no lasting crash records and a new machine ID at every boot.

## 4. Who calls the TPM, and how

| Caller | What it does with the TPM | Ours? |
| --- | --- | --- |
| `90rouge-machine-id/rouge-machine-id.sh` (initramfs) | `tpm2_createprimary`, `tpm2_hmac` | Ours |
| `machine-secret`'s `tpm2` backend (`/usr/libexec/rouge/machine-secret.d/tpm2`), for `rouge-machine-area` | `tpm2_createprimary`, `tpm2_hmac`, `tpm2_flushcontext` | Ours |
| `os/accounts` | Nothing | Ours |
| systemd-stub, systemd-pcrphase, PID 1 | PCR 11, 12, 15 measurements | systemd |
| `systemd-tpm2-setup-early` (initramfs) | SRK | systemd |
| PID 1, `systemd-creds` | Decrypt ESP credentials (section 2.6) | systemd |
| `systemd-tpm2-clear` | Clears the TPM on a factory reset request (off in our preset) | systemd |
| `systemd-cryptenroll`, `systemd-cryptsetup`, pcrlock | Not used | — |

So a second backend is one more executable beside `tpm2` (section 5), and nothing in the machine area's script changes. The machine ID does not use the seam: on a machine without a TPM it is kept on `@machine` (section 2.3). systemd's own TPM users simply find no TPM on such a machine; that is systemd's behaviour without a TPM, not ours to change, except the factory reset (section 5.3).

## 5. The seam

**Status (T260):** the form below was chosen by the OS coordinator on 2026-12-19, and its first part is built: `machine-secret` (`os/files/machine-area/machine-secret`, installed at `/usr/libexec/rouge/machine-secret`) with the verbs `probe`, `describe`, `key USE`, `legacy-key machine-area-v1` and `clear`; one executable per backend in `/usr/libexec/rouge/machine-secret.d/` (`tpm2` today); the image's ordered list in `/usr/lib/rouge/machine-secret/backends`. The first backend whose `probe` answers is used, chosen by the machine, never by the disk; only a probe's own "not on this machine" (exit 1) moves on to the next, and a listed backend that is missing, not root's or failing stops the start, so a failing keeper never hands over to a weaker one. Every verb gets `ROUGE_KEEPER_STATE`, the backend's own folder `/var/lib/rouge/machine/keeper/<backend>/`, made by the seam, root's alone, refused if a link. Our labels are fixed and versioned, and a backend's answer always goes through HKDF-SHA256 with the use and the backend's name (Python's `hmac` and `hashlib`, in the image already; RFC 5869's test vectors in `os/tests/test_machine_secret.py`, run in the image job's lint step, with the refusals of a backend that gives 31, 33 or 0 bytes or fails). The TEST/dev image adds a stand-in keeper, `none` (stage 3, `test/machine-secret-none.bst`, never in a product image): a key file in its state folder, so whoever has the disk has the key; it comes after tpm2 in an appended list (`/usr/lib/rouge/machine-secret/backends-test`), so it answers only where tpm2 says "not here", and the area logs a critical warning at each opening with it. The name of the keeper that made an area is kept beside it (`machine.area.keeper`) for messages only; nothing chooses a keeper from it. A hardware variant brings its own keeper through a hook (stage 4): one executable at `/usr/libexec/rouge/variants/<name>/machine-secret` and one line naming it in `/usr/lib/rouge/variants/<name>/machine-secret.conf`, asked first, before the image's list; at most one; the contract a keeper's author reads is in [hardware-variant.md](hardware-variant.md), "Your keeper of the machine's secret". Not built: moving an area from one keeper to another. Also not built, known and accepted for now:

- Removing slot 0 (the key from before T260). A later release may, once no image before T260 can be gone back to, and only after proving that slot 0 is the old key (it opens with it), never by its number alone.
- An area made with one keeper does not open when a later image lists another first and that one answers: the machine chooses, never the disk. For stages 3 and 4: the maker's name recorded beside the area, for the message only ("made by none; sep answers now"), and going from `none` to a real keeper is a deliberate re-key or a new area.
- A keeper that answers wrongly but the same way for a whole start cannot be told from a right one; with slot 0 kept nothing is lost today, and the next start replaces slot 1.
- An area made before stage 3 has no maker's name until it has been opened once by its own keeper (the name is recorded then). If another keeper answers first, the message cannot name the maker; it should say "made before the maker was recorded", and says only that the key does not open the area.
- A power cut between publishing a new area and recording its maker's name leaves the same gap; the name is recorded at the next start that opens the area. The text below is the proposal it came from, kept for its reasons.

**Status: proposed by the agent that wrote this page. Not decided.** Spec 21 section 6.10 already asks for one interface ("release a machine secret only to our signed system; record a version") so that a Mac backend can be added without changing folders, backups or recovery keys. This section says what that interface would be, given the code as it is.

### 5.1 Derive, not seal

Today's design does not seal a stored secret; it asks the device to compute one. Spec 04 section 3.6.2 chose that on purpose: sealing to a TPM needs only public information (the TPM's storage key and the policy), so anyone could build a machine area that our boot would open, with planted contents. With a computed key, only the device can produce the key, so only the device can make an area that opens. A backend must keep that property. So the core verb is "derive", not "seal/unseal". A backend that can only seal must show that nobody outside the device can make a blob it accepts.

### 5.2 The smallest interface

One program, say `/usr/libexec/rouge/machine-secret`, present in the initramfs and in the system, with backends behind it (`tpm2`, a Secure Enclave one, and possibly `none`):

| Verb | Contract |
| --- | --- |
| `probe` | Exit 0 and print the backend's name if a backend is usable on this machine, within a bounded wait (today 5 s in the initramfs, 10 s after). Exit non-zero otherwise |
| `derive LABEL` | Write 32 bytes to stdout, the same for the same machine, label and policy at every boot; different for every label; impossible to compute off this device; changed by a factory reset. Fails, never returns something else, when the device refuses |
| `describe` | Print what the binding means on this machine, as fixed fields: `machine-bound` (yes/no), `boot-state` (`none`, `pcr`, `signed-policy`, or the backend's own word), `survives-os-update` (yes/no), `cleared-by` (what resets it), `bus-protected` (yes/no). Settings and the "reduced protection" label of spec 21 section 7.3 read it |
| `clear` | Make every derived value change (factory reset). For the TPM it is the firmware's clear; `systemd-tpm2-clear`, which asks for one, is off |

Labels in use today: `rouge machine-id v1` (in the initramfs) and `rouge machine-area v1`. Today's two scripts would call `derive` instead of `tpm2_*`, and keep their own formatting (hex key file, UUID).

Later needs, not built and not part of the minimum: a monotonic counter (rollback of the area, Q138 (b), spec 21 section 5); `derive LABEL` mixed with a password, with a rate limit, for the TPM-bound folders of D120.

### 5.3 What a backend must give for the specs' argument to hold

| Property | Why | TPM today | For another device to map |
| --- | --- | --- | --- |
| Bound to this machine | A copied disk opens nowhere else | Yes: owner seed | A key that never leaves the device |
| Not computable off the device | Nobody can build an area our boot accepts (5.1) | Yes | Same |
| Bound to the boot state | Another OS booted on the machine must not get the key (D103's second point). Not met today by the TPM either (Q138) | Not built. Designed: a policy on PCR 7 (Secure Boot state) plus PCR 11 signed by our PCR key, so any UKI we signed is accepted without re-enrollment (spec 21 section 3.2) | **The hard one.** A signed PCR policy (a list of acceptable boot states that our key can extend, checked by the device) has no obvious equivalent. Whatever stands for it must tie the key to "our signed system started" and survive our updates without asking the user. On Apple Silicon the boot chain is anchored by Apple's boot policy for the first-stage loader (Q114); what the Secure Enclave can be told about what booted after that is for that team to say |
| Survives updates | No prompt at every update | Yes (nothing bound) | Same, once bound |
| Changed by factory reset | Old accounts stop being trusted | Yes (`tpm2_clear`) | A way to destroy or rotate the key |
| Usable in the initramfs | The machine ID is written before PID 1 reads it | Yes | Or the machine ID moves later, or comes from elsewhere |
| Answers without a person | The area opens with no prompt | Yes (empty authorization) | Same: no Touch ID or password at boot |
| Bus not readable | A discrete TPM's bus can be sniffed | Not met (no encrypted session) | Likely moot for an on-chip enclave |
| Rate limit on password guesses | Only once a password is involved (D120) | Not used (`noda`) | Needed then |

### 5.4 The no-backend case

D110 records, as recommended and not separately confirmed: on a machine with no TPM the area's key is kept in a plain file, unprotected, and setup says so. That mode is not built ("no TPM-less mode yet" in the script). A `none` backend behind the same seam would be one way to build it. Whether a Mac uses that until an enclave backend exists is not decided.

### 5.5 Core dumps

**Built (T362).** `machine-secret` sets its own core limit to zero, soft and hard, as the first thing `main` does, before any keeper is asked or any secret is held, and again at the entry of `call()`, so that a caller of `call()` other than `main` ends at zero too. A keeper inherits the limit, and so does everything the keeper starts; raising it again takes `CAP_SYS_RESOURCE` (below). The one process that reads the key, the machine area's unit (`rouge-machine-area.service`: its shell and `cryptsetup`), runs with `LimitCORE=0`, and its script lowers its own limit (`ulimit -c 0`) before it asks, for a run by hand. A host test (`os/tests/test_machine_secret.py`, class `Callers`) lists every file that names `machine-secret`, so that a new caller fails the lint until it runs with no core dumps too.

Before T362 a keeper ran with the core limit of whoever called `machine-secret`, and `rouge-machine-area.service` had none (`LimitCORE` infinity, read on the TEST image): MS3 run against that code found a kept dump that held its marker, on x86_64 in CI and on aarch64 in a VM.

What is promised, for a crash, under the conditions below: no core of the crashed process's memory is kept, on the disk or in the journal, and no backtrace is made from one. Not promised: that nothing about the process is recorded. systemd-coredump still writes a journal entry for the crash with what it reads from the process's own memory and names: its command line, its environment, its auxiliary vector, its process and thread names, the targets of its open descriptors, its working and root folders, and its maps, limits, status and control group. So a keeper never puts a secret in an argument, the environment, a process or thread name, or a path; ours give it only through a pipe.

Why a zero limit is enough on our image, read at our versions:

- The image's `kernel.core_pattern` is systemd's: `|/usr/lib/systemd/systemd-coredump %P %u %g %s %t %c %h %d %F %I` (systemd 261.5, `sysctl.d/50-coredump.conf.in`; freedesktop-sdk builds systemd with coredump on, and nothing of ours changes it), with `systemd-coredump.socket` active and `coredump.conf` at its defaults (`Storage=external`). Read on the running TEST image by MS3.
- For a pipe, the kernel ignores a limit of zero: `coredump_pipe()` sets the limit to infinity for every value but 1 and streams the whole memory to the handler (Linux 7.3.8, `fs/coredump.c`). A limit of exactly 1 is the kernel's own guard against a handler that crashes: with it the kernel calls no handler at all. The limit goes to the handler as `%c`.
- systemd-coredump then decides: `save_external_coredump()` stores nothing when `%c` is below a page, before it makes any file, and with nothing stored it makes no backtrace and puts no core in the journal, whatever `Storage=` says (`src/coredump/coredump-submit.c`). Its journal entry says the process "terminated abnormally without generating a coredump".
- With a file pattern instead, the kernel itself writes nothing below `min_coredump` (`coredump_file()`).

The conditions: the receiver is the host's systemd-coredump at that version, or a handler that honours `%c` the same way. A container's own receiver, or another handler, must be read again before it replaces it; if a handler that ignores `%c` ever had to be used, the move would be a limit of 1 (the kernel then calls no handler), which today would read as a mistake and leave no record of the crash. MS3 catches a change of the handler at every build.

What it does not cover:

- A keeper run as root can raise its own hard limit (it has `CAP_SYS_RESOURCE`). Ours do not; a keeper that wanted its answer elsewhere could write it anywhere, so this guards against a crash, not against a keeper.
- A process outside the keeper's own tree that holds the secret (a daemon the keeper talks to) has its own limit: its unit needs `LimitCORE=0`.
- The dumpable flag. A process that clears it (`prctl(PR_SET_DUMPABLE, 0)`) is not dumped at all: the kernel calls no handler, so not even systemd-coredump's record of the crash is made, and other processes of the same user cannot trace it or read its memory. It does not survive an exec, so `machine-secret` cannot set it for a keeper; a keeper may clear it itself after it starts. It is optional: the zero limit is what this section promises.
- What the kernel logs about a crash. `kernel.print-fatal-signals` is 0 on both architectures; at 1 it logs the registers, which may hold part of an answer at that moment. `debug.exception-trace` is 0 on aarch64, where at 1 it logs the registers too; it is 1 on x86_64, where a fault's line gives the fault address, the instruction and stack pointers, and a 64-byte window copied from the process's memory at the instruction pointer (`show_opcodes()`): code, in an ordinary crash, but read from user memory. These are the kernels' defaults and nothing of ours changes them; MS3 judges `print-fatal-signals` at 0, and `exception-trace` at 0 on aarch64. Turning the x86_64 line off would take it away from every program on the system, which is how a crash is diagnosed; it is left on.
- Swap is in memory only (zram, `rouge/memory.bst`), so no page of a keeper reaches the disk that way.

Integrity test MS3 (`os/tests/keeper-dump-guest.sh`) proves it on the TEST image: a test keeper holding a random marker crashes in `derive` (a read at address 0); started by hand with its limit raised, systemd-coredump keeps a dump that holds the marker (the control); started by `machine-secret`, the key is refused, no dump is kept anywhere, and the marker is not in the journal. It also judges the machine area's unit at 0/0 and the two kernel settings above.

## 6. Not determined from the repository

- Whether systemd-pcrphase and the PCR 15 measurement units actually run on our image. Only PCR 7, 11 and 12 values are recorded by our tests.
- Whether `bootc container ukify` adds any PCR-related section by itself. Read: `seal-image` passes no PCR key. The UKI's section list (`uki-inspect.txt`, written by sealing) was not read for this page.
- What a TPM clear followed by a boot does in practice on our image (the area stays closed is read in the script; not run for this page), and how `systemd-tpm2-clear` and our missing factory-reset unit for `@machine` would combine.
- Whether anything outside this repository (the desktop, a future sign-in screen) will read the machine ID as stable.
- Anything about the Secure Enclave under Linux: nothing in this repository says what it can do.
