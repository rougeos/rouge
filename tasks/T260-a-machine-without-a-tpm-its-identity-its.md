---
id: T260
title: A machine without a TPM: its identity, its machine area, and the seam for a variant's own keeper of the secret
status: done
owner: coordinator
area: os
created: 2026-12-19
updated: 2026-12-21T04:15Z
---

## Goal

The Mac hardware coordinator's first need (2026-12-19, its message after stage 1b):
- a machine with no TPM,
- Apple Silicon first,
- must have a machine identity,
- a machine area and accounts that sign in,
- and a hardware variant must be able to plug in its own keeper of the machine's secret (on a Mac, the Secure Enclave) without the OS coordinator in the loop.

Today a machine without a TPM starts and is reachable (test D3), and its machine area is not opened.

Stage one is a proposal with trials in a VM without a TPM:
- what breaks today and where;
- the seam (who asks for the machine's secret, in what form, what a backend must promise);
- the machine ID without a TPM;
- what each choice protects against and what it does not;
- what is the owner's to decide (above all what a product image may promise, or refuse to do, on a machine with no hardware keeper).

Nothing is built into the image before the form is chosen

## Choice

Yes, we can, and the piece it needs is already on main: a variant image may bring its own keeper of the machine's secret, and a passphrase asked at start is one such keeper.

So:
- the main product image refuses to install without a TPM 2.0 or a supported security chip;
- a second variant, which we make harder to find, installs on such a machine and asks for a machine passphrase at every start.

What it costs:
- a prompt at every power-on, before anyone can sign in, and no unattended restart (an update that restarts at night waits at the prompt);
- a forgotten passphrase loses the machine's own area (saved Wi-Fi passwords, paired devices, the list of accounts).
Each account's files have their own key and are not lost with it, which I will check before promising;
- one more image to build and test, though it differs from the product by a few files.

Not started: it is not a brick, so it is queued behind them unless you say otherwise.

With it I take my two leans as agreed unless you object:
(a) a chip that ties the secret to the machine but not to which system was started is accepted, and Settings says so truthfully;
(b) a machine installed with a chip that later shows none stops with a clear message and never falls back to the passphrase or to a key on the disk.

Is that the decision?

1. Yes: the product refuses without a chip; a separate passphrase variant, harder to find; (a) and (b) as you lean
2. The product refuses without a chip; no passphrase variant for now
3. Something else, or let us discuss

Lean: 1

## Answer

- 2026-12-21T04:14Z option 1: Yes: the product refuses without a chip; a separate passphrase variant, harder to find; (a) and (b) as you lean; Yeah so an "unsecure" variant, that either does the passphrase thing, or just doesn't need any (less secure of course).

## Done when

- [x] A proposal with trials: what happens today without a TPM, the seam's form, the machine ID, the threats each option answers, and the owner's questions
- [x] The form chosen by the coordinator, the owner's questions asked
- [x] Built, tested in every build with a VM that has no TPM, and written in the variant guide so that a variant adds its backend alone

## Log

- 2026-12-19T11:43Z started
- 2026-12-19T11:43Z Trial set-up: a copy of os/tools/mac-vm with the TPM device removed, under build/no-tpm/src (from origin/main 9ff26148);
  - disk from green base run 50475130589's image-aarch64, in build/mac-vm-notpm, SSH port 2301
- 2026-12-19T11:53Z Trial, aarch64 VM without a TPM (run 50475130589): start 1 degraded, one failed unit rouge-machine-area (waits 10.5 s for a TPM, then 'no TPM-less mode yet');
  - rouge-accounts and rouge-dev-user fail on the dependency; sshd starts after the area's wait with a host key for this start only.
  - Start 2: machine ID and host key both changed; a plain file written on @machine at start 1 was still there.
  - Kernel: CONFIG_TRUSTED_KEYS not set; no DMI product_uuid, no device-tree serial-number in this QEMU VM
- 2026-12-19T11:55Z Trial: a stand-in keeper plugged in late (a runtime drop-in replacing only derive_key with a key file on @machine, run by hand about 30 s after the start, as a keeper that answers only in the running system would):
  - the area was made and opened (320 ms first, 55-60 ms after), the account service and the test account followed (made at start 2, signed in again at starts 3 and 4: the record survived), the SSH host key was the same at starts 3 and 4 once sshd was restarted after the area.
  - Nothing else had to change. Costs measured with no TPM: 5.3 s of the initrd's 7.0 s is rouge-machine-id waiting for a TPM, and the area waits 10.5 s before failing, which holds sshd back;
  - the machine ID changes at every start, so the test journal on @machine gained one folder per start (4 after 4 starts)
- 2026-12-19T11:56Z Change of plan: the coordinator relayed what the other team's Secure Enclave keeper can promise (derive LABEL, clear, describe; no boot-state binding; answers only in the running system, after ~1.5 s, and needs a root-only folder on persistent storage for two wrapped blobs).
  - The proposal answers its five points (a) to (e) as well. Writing it to build/no-tpm/proposal.md
- 2026-12-19T11:58Z Proposal written (build/no-tpm/proposal.md, gitignored):
  - today without a TPM, the seam (machine-secret: probe/derive/describe/clear, one executable per backend, HKDF of ours after every output, keeper state in a root-only folder on @machine made by us, backend chosen by the image's list and the machine's probe, never by the disk; a variant ships its backend within its existing paths),
  - the machine ID without a TPM (a random ID kept on @machine and read by the initramfs, not a hash of the serial number), 'none', a threat table, five stages, three questions for the owner.
  - The coordinator's points (a) to (e) are answered in sections 2.2 to 2.7. Stage one done from my side; not marked done
- 2026-12-19T11:59Z Coordinator: the proposal is read in full (build/no-tpm/proposal.md) and the form is chosen from it.
  - (1) One program of ours, machine-secret, with four verbs (probe, derive, describe, clear) and one executable per backend; 'derive LABEL' gives 32 bytes;
  - the labels are ours, fixed and versioned; our code always passes a backend's answer through HKDF with the use and the backend's name before it is a key.
  - (2) A keeper's own files in a root-only folder on the machine subvolume, made by us; whoever can write it can at worst stop the area from opening.
  - (3) The image lists the backends allowed, in order; the machine's probe picks; nothing recorded on the disk ever picks.
  - (4) A machine without a TPM gets a random machine ID kept on the machine subvolume, not a hash of a serial number (guessable, the same after a reset).
  - (5) 'none', a key on the disk, in the TEST/dev image only, labelled.
  - (6) Areas made before the seam are re-keyed at their first start under it, the old key slot removed only after the new one has opened the area.
  - Stages 1 (no wait for a TPM that is not there; the stable ID) and 2 (the seam with the TPM backend) are built now on base/no-tpm;
  - stage 2 changes how the area that holds every account is opened, so it goes to both outside readers before it merges.
  - The variant hook (stage 4) waits for the other team to confirm two points of its backend.
  - What a product image does with no keeper, or with one that is not bound to what started, is the owner's: asked on this task
- 2026-12-19T11:59Z checked: A proposal with trials: what happens today without a TPM, the seam's form, the machine ID, the threats each option answers, and the owner's questions
- 2026-12-19T11:59Z asked: On a machine with no security chip the OS can use (an old PC without a TPM 2.0, a VM without one, a Mac before its Secure Enclave support exists), what does a PRODUCT image of Rouge do?
  - Today it starts and nobody can have an account, because the machine's own encrypted area (saved Wi-Fi passwords, paired devices, the list of accounts) needs the chip.
  - Nothing waits on this now: the test and dev images will get a plainly labelled key-on-the-disk mode so that VMs can be used.
  - My lean is the first option: it is one honest rule, no weak mode to keep safe, and it can be relaxed later; Windows 11 made the same requirement.
  - Two related points, each with my lean, say if you disagree:
  - (a) a chip that ties secrets to this machine but not to which system was started (the Secure Enclave as its team describes it, and our own TPM code as it is built today, until the binding of task T248 exists) is accepted on a product image, and Settings says so truthfully;
  - (b) a machine that had a chip and no longer shows one (switched off in the firmware) stops with a clear message and never falls back to the weak mode, otherwise someone with the machine could switch the chip off and plant their own area.
  - (1: Refuse to install: a product image needs a TPM 2.0 or a supported security chip;
  - 2: Install with the key on the disk, shown as 'Reduced protection': works everywhere; anyone who takes the disk can read saved Wi-Fi passwords and plant a device;
  - 3: Install and ask for a machine passphrase at every start: protected, but a prompt at every power-on and no unattended restart;
  - 4: Let the person choose between the last two at setup)
- 2026-12-19T12:00Z Stages 1 and 2 started in worktree build/worktrees/no-tpm, branch base/no-tpm
- 2026-12-19T12:01Z Coordinator, from the Mac coordinator's answer (another agent's claims, read from driver source and unit tests, to be tried on a real machine before stage 4): the four verbs and the state folder fit its driver with no change.
  - One thing for stage 4's contract: its probe loads its kernel module itself and hands it the state folder, so the folder must exist and be passed to probe too, not only to derive.
  - On the two questions: (1) a blob the enclave did not make is refused, by its reading, so someone with the disk can at worst stop the area opening;
  - another OS started on the same Mac can still ask the enclave, as with our TPM code today;
  - (2) an old blob put back after clear: not verified, a test on real hardware is planned. Stage 4 waits for both tests
- 2026-12-19T12:05Z Stage 1, test first: D3 rewritten as its own test (two starts of disk X with no TPM: same ID, kept on @machine root-only, no wait over 2 s, journal folders do not grow; disk Y: another ID; a bad kept ID refused and left).
  - Commit 5790899c on base/no-tpm [skip ci]; integrity.yml dispatched on it against main's run 50475130589 with only=D3, to see it fail on main's image: run 50485141300
- 2026-12-19T12:09Z Stage 1 pushed: 2a14faae on base/no-tpm (tpm-expected from the facts ConditionSecurity=tpm2 reads, machine ID kept on @machine, keep unit, unit tests in the lint step, E1 checks nothing is kept with a TPM).
  - Tried first in the VM, by hand from /run: no TPM 16 ms instead of 5.2 s for the ID and 6 ms for the area; with swtpm 'present' and the same derived ID as before (d81a685e...);
  - a non-executable check falls back to waiting (found and fixed: the first version took any failure as 'no TPM'). Base run 50482... see next entry
- 2026-12-19T12:09Z Base run for stage 1: 50485552500
- 2026-12-19T12:19Z D3 on main's image (run 50485141300, only=D3, against main's run 50475130589): fails as it should.
  - Disk X: ID 32647ca1... then 89b71d4e... (changes), nothing kept, waits 5.08 s (machine ID, initrd) and 10.21 s (area) at each start, journal folders 1 then 2; disk Y another ID, nothing kept.
  - (The verdict job reported 'run by 0 jobs' because the failing group uploaded no report: the dispatch's own merge, not the test.)
- 2026-12-19T12:45Z Stage 1 checked on the Mac with the run's own aarch64 image (50485552500), before the run ended:
  - with no TPM the initramfs no longer waits (initrd 1.7 s instead of 7.0 s; area fails in 40 ms instead of 10.5 s; userspace 1.8-4.2 s), and it mounts @machine and reads it, but then stopped at 'rmdir:
  - command not found' (dracut had not put rmdir in), so no ID was kept:
  - the ID changed between starts.
  - With swtpm: the TPM-derived ID, outcome 'tpm', nothing kept on @machine.
  - Fixed in 6th commit (rmdir and rm, cat added; any early stop in that step is now reported as a refusal); the D3 of the running run will fail on this. Waiting for the run to end before pushing
- 2026-12-19T12:46Z Stage 2 tried on the Mac on stage 1's image with swtpm, as U3 will in CI: an area made by today's script (slot 0) with account u3 (made with a password) and a marker;
  - then the stage-2 machine-secret and rouge-machine-area bound over /usr: the unit migrated it (slot 1 only), the marker is there, u3 signs in and its folder mounts.
  - Also checked: the initramfs of stage 1's image does read the loader variable (it took the no-TPM path in 0.01 s), and efivarfs is readable there
- 2026-12-19T12:50Z Stage 1 run 50485552500, group memory: M1, D1, N1, PC pass; D3 fails on the rmdir fault found on the Mac (no ID kept: ID changes, journal folders 1 then 2).
  - The waits are gone: machine ID 0.03 s (was 5.08 s on main), area 0.05 s (was 10.21 s). The fix (65be718e) is pushed when the run ends
- 2026-12-19T12:56Z Stage 1 run 50485552500 ended: failure, 46.5 min, only D3 (the rmdir fault).
  - Green: both images, lint on both (test_machine_id in it), accounts x4, updates F and MS, integrity product, graphics, boot (E1, S1), tamper x2, memory's M1 D1 N1 PC.
  - Pushed fe50ecfe (docs) and 65be718e (the fix) to base/no-tpm
- 2026-12-19T12:57Z Base run for the stage 1 fix: 50490020402
- 2026-12-19T13:21Z Coordinator: stage 1 read at 65be718e (the check for an absent TPM, the initramfs's script, the unit that keeps the ID, the area's script, the module's list of commands).
  - One change asked before it merges: the loader's word alone must not say 'none' when the firmware's ACPI tables describe a TPM (such a machine would take a kept ID in the initramfs where it derived one from the TPM before, so an existing machine's ID could change at the update);
  - 'none' needs every fact that can speak to say no. With a test seen failing first
- 2026-12-19T13:22Z Coordinator asked: 'none' must need every fact to say no. 8f0e5b00: a loader 0 alone no longer says none;
  - ACPI TPM2 table or event log after it -> wait (stricter than systemd's efi_has_tpm2, on purpose). Tests: 3 new, 2 seen failing first, 14 pass.
  - Local: main merged (1445bab4) and stage 2 rebuilt on it (9b32a5f4)
- 2026-12-19T13:27Z Coordinator's reading of stage 2, taken (a3a5957c): (1) slot 0 kept after migration, so the previous image still opens the area after a rollback; state B is the resting one.
  - MS1 has a new check 'previous-image-still-opens', seen failing on 9b32a5f4 in the Mac VM (exit 1) and passing on a3a5957c; U3 now ends with bootc rollback and a sign-in on main's image.
  - (2) only probe exit 1 moves to the next keeper; missing/not root's/exit 2 stop; tpm2 probe exits 2 when a TPM is expected and silent.
  - (3) ROUGE_KEEPER_STATE folder given to every verb. Unit tests 25 (new ones seen failing first). machine-secret's messages now reach the log; describe logged at each opening
- 2026-12-19T13:30Z Coordinator: stage 2 read by me and by both outside readers (at 9b32a5f4). All three put first that the migration removed the old key slot, so that going back to the previous image lost the accounts;
  - fixed by the agent before the readings came back (slot 0 kept; a test that updates, goes back and signs in).
  - Second: a keeper that is there but broken fell through to the next one; fixed (only 'not on this machine' moves on). The first reader declined the search for ways in;
  - the second did it and claims an empty key is accepted when the keeper fails (cryptsetup's key size taken as a maximum): believed wrong, to be shown on our cryptsetup with a test before anything else, and the keeper's exit status is checked in any case.
  - Eleven more points ruled and sent as one list (one keeper per start, a wrong answer during the add repaired, bounds on a backend's output and run time, root only, tests that could pass without testing, the legacy slot made in the test the way the old code made it).
  - Three written down as not built
- 2026-12-19T13:35Z R1 checked on our cryptsetup (2.8.9, Mac VM): with --keyfile-size 32, a key of 0 bytes ('Nothing to read on input') and 31 bytes ('Cannot read requested amount of data') are refused by open, luksFormat, luksAddKey (authorising and new key) and luksKillSlot;
  - 33 is accepted (first 32 read). An empty-passphrase slot cannot be made with the CLI from /dev/null either; open with <(true) and size 32 fails before any slot is tried.
  - Not relied on: the script now waits for machine-secret's exit before cryptsetup reads (ebafa74f). Old code's key file: 64 bytes, no newline.
  - MS1 guest with all R-fixes: every result yes in the Mac VM (1766 /proc passes, no key seen); a refusing machine-secret leaves the area and its slots untouched.
  - Fix run 50490020402: memory group green (D3 passes); accounts and tamper still running
- 2026-12-19T13:36Z 1925b8bf: a mapping left by a failed start is closed by the next start;
  - a second start of an open area exits 0. MS1 gains both (stale-mapping-closed, second-start-ok), all MS1 results yes in the Mac VM. Head 1925b8bf waits for run 50490020402 to end before the push
- 2026-12-19T13:40Z Fix run 50490020402 (65be718e): success, 43.1 min, every job green.
  - D3 passes: disk X same ID at both starts (fbcabf5d...), kept root-only, source new then stored, journal folders 1 then 1, waits 0.04/0.09 s;
  - disk Y another ID; a bad kept file refused ('not 33 bytes long'), keep unit failed, file left. Pushed head 1925b8bf (stage 1 complete 8f0e5b00, merge of main, stage 2): run 50494195565
- 2026-12-19T13:41Z Coordinator: stage one merged into main as 36895eed (at the branch's 8f0e5b00), after run 50490020402 (green, 43 min, D3 passing) and the unit test run locally (14 cases).
  - Decision D180 and spec 04's lines with it. Stage two runs as 50494195565
- 2026-12-19T14:21Z Coordinator: main's run with stage one, 50494352526 (36895eed): green in 38.7 min, every job.
  - On the lab machine, which has a TPM, updated to that image through the lab tag (263 MiB class update, back after 35 s):
  - the machine ID is the same as before the update (derived from the TPM, source 'tpm'), nothing was kept on the machine's subvolume, the keep unit ran and did nothing, the area and the account service are active, 0 failed units, start-up 15.97 s (15.9 before).
  - So a machine with a TPM behaves as before, on real firmware too
- 2026-12-19T14:28Z Stage 2 run 50494195565 (head 1925b8bf): success, 47.5 min, every job green. Lint on both arches (RFC 5869 vectors and refusals, python3 and machine-secret present in every image).
  - U3 passes: main's image made slot 0; switch to image B rc=0, two starts: slots 0:1:, marker, u3 signs in, folder opens; bootc rollback rc=0, main's image again: slots 0:1:, marker, u3 signs in.
  - MS1 passes, all 10 results yes (old key file 64 bytes, no newline; no key in the /proc sample or journal; stale mapping closed; second start exits 0). D3 and every earlier test green.
  - Stages 3 and 4 not started. Ready for the coordinator's merge
- 2026-12-19T14:29Z Coordinator: stage two merged into main after run 50494195565 (green, 47.5 min; verdict lines read in the machine job's log: U3 PASS with slots 0: then 0:1: through the switch, two starts and the rollback; MS1 PASS with its ten results),
  - the last round read by me in full, and the unit tests run locally (38 and 14 cases).
  - Decision D181, spec 04 section 8.4, the plan's row. Next: stage three (a stand-in keeper in TEST/dev images only)
- 2026-12-21T00:42Z Resumed after the usage-limit stop; stage 3 (the stand-in keeper none, TEST/dev only) starting on base/no-tpm-keepers from origin/main
- 2026-12-21T00:46Z Stage 3 written (not pushed): machine-secret.d/none (key file in its state folder, HMAC-SHA256, made whole, never replaced; probe 2 on a bad file),
  - the TEST image's appended list backends-test from test/machine-secret-none.bst (in product-absent; lint checks a product's keepers are tpm2 alone), the maker's name beside the area for the message only, the loud critical line.
  - Unit tests: 54, the none keeper's and tpm2's probe (exit 1 only where tpm-expected says none, 2 when expected and silent or when the check cannot run) seen failing first. D3 and MS1 extended.
  - Trying it in the Mac VM next
- 2026-12-21T00:47Z Coordinator: main's run with stage two, 50499104287 (f8fe1962): green, 57 min; the lab tag moved to its image.
  - On the lab machine (a real TPM), through the lab tag:
  - the update re-keyed the area at its first start ('an area made before machine-secret: adding its new key (slot 1); the old one (slot 0) is kept', 'migrated'), slots 0 and 1, account service active, the test account signed in, the machine ID unchanged, 0 failed units, start-up 16.4 s.
  - Then bootc rollback to the image from before the seam (no machine-secret in it): it opened the area with the old key, accounts there, the test account signed in.
  - Then forward again: opened with the new key, nothing migrated twice. The machine is on main's image, as before the check
- 2026-12-21T00:48Z Stage 3 tried in the Mac VM without a TPM (files bound over /usr): a fresh area made with none (key 600 root 32 bytes, maker file 'none'), the critical warning in the journal, an account made, the area stopped and started again, the account signs in.
  - The VM's old area made with tpm2 is refused by none with the generic message (no maker file then). Pushed 44e29fb4 on base/no-tpm-keepers: base run 50703227256
- 2026-12-21T00:52Z Stage 4 written and committed locally (625f0bbb, not pushed while stage 3's run 50703227256 goes):
  - variant keeper hook in machine-secret (first, one only, half-made refused), variant-check rule 4 with 10 unit tests (seen failing: no rule before), 12 new machine-secret unit tests, integrity MS2 with a test keeper put in /usr at run time (no image carries it, no disk marker).
  - MS2's guest script passed whole in the Mac VM with swtpm: chosen first, 'made by tpm2; hooktest answers now', new area made with it, accounts active after the area (1.7 ms after), back to tpm2.
  - Guide section for a keeper's author in hardware-variant.md
- 2026-12-21T00:53Z MS2 gains the coordinator's case: the variant's keeper here but broken (probe 2) with a TPM present stops the start ('hooktest probe: exit 2; the next keeper in the list is not tried'), tpm2 not asked;
  - passed in the Mac VM with every other MS2 result. Committed 48fbf1a7 (local)
- 2026-12-21T00:54Z Coordinator: stage 3 (the stand-in keeper, TEST/dev images only) is in its run, stage 4 (a variant's own keeper, first in the order; proven with a test keeper bound in from memory at a variant's real paths, nothing on the disk choosing) is committed after it.
  - Both sent to the two outside readers from the agent's commits (the diff with the seam program and the area's script in full for context).
  - My own reading of the stand-in keeper and of the selection: nothing found yet
- 2026-12-21T01:00Z The coordinator's ruled list of the outside readings of stages 3 and 4 is in (K1-K10, T1-T5, G1, N4-N5): working through it, each check seen failing first; stage 3's run left to finish, then one push
- 2026-12-21T01:00Z Coordinator: both outside readings of stages 3 and 4 are in (at 48fbf1a7).
  - The second reader found sound what matters most: nothing on the disk chooses or downgrades the keeper, and only a keeper's 'not on this machine' moves on to the next.
  - Three real faults, each checked against the code by me: the lint that keeps the stand-in keeper out of product images passes without looking (a negated test under 'set -e' never stops the shell: reproduced);
  - the maker's name is written through a link that someone with the disk could plant, as root; a link to any root-owned executable passes as a keeper, against the guide.
  - Also: the build check and the start disagree on a variant's name and file mode; two first uses of the stand-in keeper at once can publish an unfinished key;
  - a keeper that gives no key is treated as 'the key does not open', which can replace an untried key slot (older than these stages; the old slot keeps the area recoverable).
  - Ruled as one list (10 for the code, 5 for the tests, 1 for the guide, 2 written as not built) and sent; the fixes go with stage 4 in one push after stage 3's run
- 2026-12-21T01:07Z K1: os/tools/keepers-check (product/test/self-test, 20 cases) replaces the inline lint; the old inline check shown passing a root with backends-test present.
  - K3/K4/K10 in machine-secret (lstat for every keeper, the variant's conf read as a regular root file with O_NOFOLLOW|O_NONBLOCK, one name rule shared with variant-check, messages name the keeper): 16 new unit tests fail on 48fbf1a7's machine-secret (the FIFO one hangs there), 82 pass now
- 2026-12-21T01:14Z K2/K8/K9 in rouge-machine-area (the maker's name made exclusively after removing .new, synced, mv -T, never through a link; no key from a keeper that answered its probe stops the start before anything is tried or changed; a failed describe stops),
  - K5-K7 in none (flock on the state folder around read-or-make, folder synced after clear, O_NONBLOCK).
  - Seen failing first: MS2's guest with 48fbf1a7's area script in the Mac VM (swtpm) fails no-key-stops-unchanged, describe-failure-stops and maker-link-not-followed (the canary was overwritten with 'tpm2' and the maker's name became a link to it);
  - with the new script all 11 MS2 results pass. Unit tests: 88 + 16 (variant-check), the lock and FIFO ones seen failing on the old none
- 2026-12-21T01:15Z Ruled list done and committed locally: ccc1df8a (K1-K10, T1-T5, G1, N4-N5).
  - Stage 3's VM check repeated with the new area script without a TPM: area made by none, account made, area restarted, signs in, warning logged.
  - Waiting for stage 3's run 50703227256 to end before pushing stages 4 and the fixes in one push
- 2026-12-21T01:43Z Stage 3's run 50703227256 ended: failure only in integrity PE (T218's sysext check: the UKI-beside sysext's marker not written when let in by hand, counter 0; nothing of the keepers), everything else green;
  - D3 PASS on the runner with the new checks (keeper none, warning 1, account made then signed in, host key kept), MS1 in 'machine' PASS, lint green on both arches.
  - Pushed 625f0bbb, 48fbf1a7, ccc1df8a in one push
- 2026-12-21T01:44Z Run of the push: 50709333933 (ccc1df8a)
- 2026-12-21T02:35Z Run 50709333933 (ccc1df8a: stage 4 and the ruled fixes) green in 47 min, every job. Read in the logs: MS2 PASS with all 10 results yes, MS1 PASS (13 yes), U3 PASS, the memory group (D3) green;
  - lint: keepers-check self-test passes every case, and on the images: both products 'pass (tpm2 alone)', rouge-test 'pass (tpm2, then none)'.
  - Stages 3 and 4 are ready for the coordinator's reading; base.yml's branch list (base/no-tpm-keepers) is to be removed at merge
- 2026-12-21T02:36Z Coordinator: stages three and four merged into main with the fix round (run 50709333933 green, 47 min; I read the fix round's code and, in the run's logs, U3, MS1 and MS2 passing with the three stops and the planted link, and the product check on both product images and the TEST image).
  - Left on this task: the owner's three questions
- 2026-12-21T03:43Z answered: Could we have a different image variant that offers the boot passphrase option? (That we'll make harder to find on the website).
- 2026-12-21T03:44Z asked: Yes, we can, and the piece it needs is already on main: a variant image may bring its own keeper of the machine's secret, and a passphrase asked at start is one such keeper.
  - So: the main product image refuses to install without a TPM 2.0 or a supported security chip, and a second variant, which we make harder to find, installs on such a machine and asks for a machine passphrase at every start.
  - What it costs: a prompt at every power-on, before anyone can sign in, and no unattended restart (an update that restarts at night waits at the prompt);
  - a forgotten passphrase loses the machine's own area (saved Wi-Fi passwords, paired devices, the list of accounts; each account's files have their own key and are not lost with it, which I will check before promising);
  - one more image to build and test, though it differs from the product by a few files. Not started: it is not a brick, so it is queued behind them unless you say otherwise.
  - With it I take my two leans as agreed unless you object: (a) a chip that ties the secret to the machine but not to which system was started is accepted, and Settings says so truthfully;
  - (b) a machine installed with a chip that later shows none stops with a clear message and never falls back to the passphrase or to a key on the disk. Is that the decision?
  - (1: Yes: the product refuses without a chip; a separate passphrase variant, harder to find; (a) and (b) as you lean; 2: The product refuses without a chip; no passphrase variant for now; 3: Something else, or let us discuss)
- 2026-12-21T03:50Z Coordinator: the Mac coordinator reports (its claim, measured on its side on an M1): its own keeper, run through our machine-secret contract as merged in 7f7c3fc4, fails closed (exit 2) on a state folder that does not persist, and its describe gives every key the contract names
- 2026-12-21T04:03Z reworded: Yes, we can, and the piece it needs is already on main: a variant image may bring its own keeper of the machine's secret, and a passphrase asked at start is one such keeper.
  - So: - the main product image refuses to install without a TPM 2.0 or a supported security chip; - a second variant, which we make harder to find, installs on such a machine and asks for a machine passphrase at every start.
  - What it costs: - a prompt at every power-on, before anyone can sign in, and no unattended restart (an update that restarts at night waits at the prompt); - a forgotten passphrase loses the machine's own area (saved Wi-Fi passwords, paired devices, the list of accounts).
  - Each account's files have their own key and are not lost with it, which I will check before promising; - one more image to build and test, though it differs from the product by a few files.
  - Not started: it is not a brick, so it is queued behind them unless you say otherwise.
  - With it I take my two leans as agreed unless you object: (a) a chip that ties the secret to the machine but not to which system was started is accepted, and Settings says so truthfully;
  - (b) a machine installed with a chip that later shows none stops with a clear message and never falls back to the passphrase or to a key on the disk. Is that the decision?
  - (1: Yes: the product refuses without a chip; a separate passphrase variant, harder to find; (a) and (b) as you lean; 2: The product refuses without a chip; no passphrase variant for now; 3: Something else, or let us discuss)
- 2026-12-21T04:14Z answered:
  - option 1 (Yes: the product refuses without a chip; a separate passphrase variant, harder to find; (a) and (b) as you lean);
  - Yeah so an "unsecure" variant, that either does the passphrase thing, or just doesn't need any (less secure of course).
- 2026-12-21T04:15Z checked: The form chosen by the coordinator, the owner's questions asked
- 2026-12-21T04:15Z checked: Built, tested in every build with a VM that has no TPM, and written in the variant guide so that a variant adds its backend alone
- 2026-12-21T04:15Z Coordinator: the owner's answer recorded as D188:
  - the product image refuses to install without a security chip;
  - a separate 'unsecure' variant, harder to find, installs with a passphrase at every start or with no protection;
  - a chip that binds to the machine only is accepted and Settings says so;
  - a machine installed with a chip that later shows none never falls back.
  - The variant is not built and is not a brick: its open points are Q174 and it is in the plan's later list.
  - This task's own work (the stable identity, the seam, the stand-in for test images, the variant's hook) is on main and was checked on the lab machine; it is closed
- 2026-12-21T04:15Z done
