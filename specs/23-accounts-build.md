# 23 — Accounts, as built

**History. The front end over systemd-homed described here was removed on 2026-12-27 (T1503). The last commit that holds it is `8aeb1c7123e5`. Our own account service replaced it ([26](26-account-service.md), D134).**

**Status: Implemented in part, 2026-12-12 (week four). The homed stress test of spec 04 section 14.1 fails.** On x86_64 in CI (run 49028093396), one power cut during a password change left a user whom neither the old nor the new password let in (fail condition 1, section 6.12). The cause is in homed, not in our front end, so by spec 04 section 14.1 the D114 condition is not met and the choice goes back to the owner. The same run also fails Part F, where folders taken back in after their records were lost slowly used up the partition (section 6.13). Every other part passes at full counts: A, B with homed killed, B with the service killed, C, D and E. So do the ordinary path (O1 to O10) and the integrity tests. Accounts survive reboots, through a machine area that the TPM opens, and every request goes through our account service.

This is the as-built record for user accounts on our image: the machine area that keeps homed's records across reboots, the first version of our own account service (the front end over systemd-homed that decision D114 requires), the tests of the ordinary path, and the homed stress test of [04](04-state-model.md) section 14.1. It was written by a delegated agent on the `base/week4` branch, merged into `main` on 2026-12-12. Since D134 (2026-12-14) the image's default account service is the one of spec [26](26-account-service.md), which does without homed; the front end described here could still be built with the build option `accounts=homed` (`rouge/accounts-homed.bst`) until it was removed. Paths and sizes below are as of week four: the homed variant's unit and drop-ins are now in `os/accounts/` (the crate root and `os/accounts/homed/`), and the crate has grown to four direct dependencies and about 9,900 lines. Nothing here changes a decision: choices made on the owner's behalf are in section 9, questions in section 11, and proposed edits to other specs in section 12.

## 1. Terms

- **homed** (systemd-homed): systemd's home-directory manager. Each user's folder is a LUKS2 image file with btrfs inside (`/home/<user>.home`), opened at sign-in and mounted at `/home/<user>`. `homework` is the helper process homed starts for each operation. homed keeps three copies of each user's signed record: on the machine (`/var/lib/systemd/home/<user>.identity`), in the LUKS header, and in the folder's root (`~/.identity`).
- **The front end, or account service** (`rouge-accounts`): our service through which every call to homed is made (D114). Its client is the same binary.
- **The lock**: the read-only mount over a signed-in user's folder root (spec 04 section 1.1). **A window**: a moment the service lifts the lock so homed can write its record into the root.
- **The machine area**: a small LUKS2 image in the `@machine` subvolume, opened at boot through the TPM (spec 04 sections 1.3 and 3.6). **The cards**: homed's machine-side records and blob directories, kept in it (D111).
- **Signed in / signed out**: the folder is open (its encrypted device and mount exist) / closed (neither exists).

## 2. What exists

| Piece | Where | What it does |
| --- | --- | --- |
| Machine area | `os/files/machine-area/`, element `rouge/machine-area.bst` | `rouge-machine-area.service` runs `/usr/libexec/rouge/machine-area start` before homed: creates the area at first boot, opens it with a secret the TPM computes, mounts it, bind-mounts `cards/records` on `/var/lib/systemd/home` and `cards/blobs` on `/var/cache/systemd/home`. homed requires it (a drop-in). |
| Account service | `os/accounts/` (Rust), element `rouge/accounts.bst` | `rouge-accounts serve` (`rouge-accounts.service`), a root-only Unix socket at `/run/rouge/accounts/socket`, and the client commands `list`, `status`, `create`, `signin`, `signout`, `signout-all`, `passwd`, `update`, `admin`, `wipe`, `reconcile`, `ping`. |
| Tests | `os/tests/accounts.py` (host), `os/tests/accounts-guest.py` (guest) | The ordinary path (O1 to O10) and the stress test (Parts A to F). |
| CI | `.github/workflows/accounts.yml` | After every build (called by `base.yml`): the ordinary path and the short stress test. By hand with `mode=full`: the full counts, one job per part, and a job that merges them into one results file. |

Both elements are in `rouge/system.bst`, so both images (product and test) carry them.

### 2.1 The machine area

- A 128 MiB file, `/var/lib/rouge/machine/machine.area`, on the `@machine` subvolume (mounted at `/var/lib/rouge/machine`, spec 08 section 7.2), copy-on-write off, preallocated. LUKS2 with one key slot (slot 0, PBKDF2 at 1,000 iterations: the secret is 256 random bits, so a slow derivation adds nothing). btrfs inside, label `rouge-machine`. Mounted at `/var/lib/rouge/area` with `nodev,nosuid,noexec`.
- Inside: `shared/` (empty: nothing uses shared config yet) and `cards/records`, `cards/blobs`, all mode 0700.
- **The secret.** The HMAC-SHA256 of the label `rouge machine-area v1` under a primary keyed-hash key of the TPM's owner hierarchy, with the same template as the machine-ID key (spec 08 section 7.2): the TPM derives the key from its seed and the template, so the same secret comes back at every boot and nothing secret is stored. It is written to `/run/rouge/machine-area.key` (mode 0600, in memory) only for `cryptsetup open` and deleted right after.
- **Opening.** `cryptsetup open --key-file … --key-slot 0 --disable-external-tokens`: only slot 0 and no token are tried, so a token planted in a replaced header is never run (spec 04 section 3.6.2, proof step 4).
- **First boot.** If the file is missing, it is made as `machine.area.new` and renamed once formatted, so a power cut while making it leaves no half-made area. If the file exists and does not open, the service fails and nothing is recreated: the area is never silently replaced (test O8).
- **homed's signing key pair** (`local.private`, `local.public`) is made by homed at its first start, in `/var/lib/systemd/home`, which is the area. So it is the same at every boot (test O5 compares it across a reboot) and it is as safe as the area. This is the stand-in spec 04 section 14.1 allows for the derived key of section 8.4.
- **No dictionary-attack protection** on the key (`noda`, as on the machine ID's key): section 6.9 explains why and what it gives up.
- **Left out, against spec 04 sections 3.6 and 8.4:** the key is not bound to our signed boot policy (any system booted on the machine can compute the secret); the TPM is not talked to over an encrypted session; there are no per-user key slots (so a TPM that refuses leaves the area closed and homed not started, rather than opening it at the first sign-in); there is no TPM-less mode; the key is a primary key re-derived at every boot, not a key in the TPM's non-volatile memory; homed's key pair is homed's own, not derived. Shared config (NetworkManager, BlueZ, the hostname) is not moved into `shared/`.

### 2.2 The account service

One Rust binary, about 1,500 lines, two crates from crates.io (`libc`, `serde_json`; twelve crates in all with their dependencies, each pinned by its checksum in `Cargo.lock` and in the element's `cargo2` source). It runs as root; the socket is root-only, so only root can ask it anything (the greeter will need a narrower door; section 11).

**What it does, each through homed:**

| Request | How |
| --- | --- |
| `create USER [--admin] [--size] [--real-name] [--recovery-key]` | `homectl create` with `--storage=luks --fs-type=btrfs --luks-discard=no --luks-offline-discard=no --auto-resize-mode=off --enforce-password-policy=no` (the image is allocated in full and stays so; sections 6.6 and 6.7), an empty skeleton (`--skel=/usr/lib/rouge/skel`: the image's `/etc/skel` holds `.bashrc` and `.profile`), `--member-of=wheel` for an administrator. Then it opens the folder once, makes `apps`, `config` and `user` as btrfs subvolumes owned by the user (mode 0700), the XDG directories under `config/xdg` (spec 04 section 1.2) and an empty `config/xdg/config/git/config`, checks that the root holds nothing else than those three and homed's two entries, and closes it. |
| `signin USER` | homed's `ActivateHome` over D-Bus with the password, then the lock. If the folder is already open, the password is still checked (`AuthenticateHome`). |
| `signout USER` | Ends the user's programs (SIGTERM to the user's slice and to every process with the user's ID, 5 seconds' grace, SIGKILL), removes the lock, `homectl deactivate`, then checks that the folder is closed: homed's state, no mount, no encrypted device. |
| `passwd USER` | `ChangePasswordHome` over D-Bus, the lock lifted around it if signed in. homed needs the current password **and the recovery key** (section 6.2). |
| `update USER --real-name` | `homectl update`, the lock lifted around it if signed in; on a closed folder with `--offline` (homed writes the change into the folder at the next sign-in). |
| `admin USER on|off` | `homectl update --member-of=`; refuses to demote the last administrator (D131). |
| `wipe USER` | Refuses the last administrator (D131). Signs the user out, erases every LUKS key slot of the image (`cryptsetup luksErase`), then `homectl remove`, and checks that the image, both record copies on the machine and the encrypted device are gone (D128). |
| `list`, `status USER` | homed's view, plus the kernel's (mounted, locked, encrypted device open). |

**The lock.** As the proof's step 1 found: each of `apps`, `config` and `user` is bind-mounted onto itself, then the folder's own mount is remounted read-only. The service lifts it (`remount,rw`) only around homed's record writes (password, record and group changes) and before sign-out, and writes every window, with nanosecond times, to `/run/rouge/accounts/windows.log`. A per-user mutex serialises the service's requests for one user; a global one serialises creating users and administrator changes.

**Getting homed's state right after a crash.** At every start the service (`reconcile`):
- waits until homed has finished whatever it was doing on each folder, then locks every open folder whose lock is off (a service killed during a window left it off);
- takes down what a killed `homework` left behind (an encrypted device and loop device with homed calling the folder closed), which otherwise makes homed refuse to open that folder again;
- asks homed to take back in (`homectl adopt`) every folder image in `/home` that homed has no record for (records emptied, Part F).

It does the second also before opening or changing a closed folder, and at sign-out.

**How it talks to homed.** Requests that carry a secret (sign-in, password change, password check) go over D-Bus, through a small client written in the service (`dbus.rs`, about 200 lines), not homectl: homectl reads `$PASSWORD` only on its first attempt and, after an authentication error, asks the password agent and waits there for an answer that never comes, whatever `--no-ask-password` says (section 6.1). The other requests use `homectl`, run in a mount namespace of its own where the password agents' directory is an empty read-only tmpfs, so a prompt fails at once instead of waiting; `/home` is detached in that namespace, since a copy of a user's mount held there kept the folder busy and homed could not close it.

**What else talks to homed.** `systemd-homed-activate.service` ran `homectl deactivate-all` at shutdown; a drop-in replaces it with `/usr/bin/true`, since it would fail on a locked root, and the service's own stop signs everyone out. **Not closed:** freedesktop-sdk's PAM stack (`system-auth`) includes `pam_systemd_home`, so a PAM login of a homed user (a console `login`, `su`) would call homed directly; nothing in the image does that today (the test image logs in root only). homed's D-Bus interface is also reachable by root and, through polkit, by users (section 11).

### 2.3 The tests

`os/tests/accounts.py` boots an overlay of the installed TEST image under QEMU with swtpm, Secure Boot on with the job's throwaway test keys enrolled (x86_64), and a second console (virtio, `/dev/hvc0`) logged to a file on the host: the guest's journal is forwarded to it (`ForwardToConsole=`), so a power cut does not lose its last lines. Each part has its own TPM state, kept across that part's reboots (the machine area's key comes from it). The script copies `accounts-guest.py` into the guest at every boot and runs one command at a time on the serial console; the test state (passwords, recovery keys, every file written and synced and its hash) is kept on the host.

Every request goes through the service's client. The checks read the kernel's view (`/proc/self/mountinfo`, `/dev/mapper`) and never call homed.

**Rate limit.** homed refuses more than 30 authenticating requests (sign-in, password check, password and record changes) per user per minute (`DEFAULT_RATELIMIT_BURST`, systemd's `user-record.c`). The tests keep homed's default and pace themselves at 25 per user per minute.

## 3. How to run

In CI: every push to `main` that changes `os/` (in week four also `base/week4`) runs `base.yml`, whose `accounts` job calls `accounts.yml` in short mode. Since D134 the tests are written for the default account service of spec 26, not for this front end. The full stress test: run `accounts.yml` by hand with the base run's ID and `mode=full`.

By hand on an x86_64 Linux machine with KVM, QEMU, OVMF, swtpm and `virt-fw-vars`, from a base run's `image-x86_64` artifact: load the test image, seal it with `os/tools/test-keys` and `os/tools/seal-image`, install it with `os/tools/make-disk-subvol IMAGE test.raw 12G 1G`, then:

```
sudo python3 os/tests/accounts.py --disk test.raw --keys KEYDIR --out OUT --parts O
sudo python3 os/tests/accounts.py --disk test.raw --keys KEYDIR --out OUT --parts A,B-power,B-homed,B-frontend,CDE,F [--short]
```

On an Apple Silicon Mac (aarch64, HVF, no Secure Boot): add `--arch aarch64 --accel hvf --code CODE.fd --vars-template VARS.fd` with edk2's aarch64 firmware.

Results: `OUT/results.md` and `results.json` (one record per test or part, with evidence), `OUT/stress-results.txt` (one line per part: counts and verdict), `serial-*.log` and `journal-*.log` per part.

## 4. The ordinary path

| Test | What | Pass criterion |
| --- | --- | --- |
| O1 | The machine area | created at first boot, opened through the TPM: a 128 MiB LUKS2 image, btrfs inside, `shared/` and `cards/`, homed's directories bind-mounted from `cards/`; the area, homed and the service active |
| O2 | Create two users | each folder a LUKS image with btrfs inside; the root holds exactly `apps`, `config`, `user`, `.identity`, `.identity-blob` |
| O3 | The user cannot write the root | signed in, the user's attempts to create a file, a directory and a symlink in the root and to rename `user/` all fail; writing in `user/` works |
| O4 | Password and administrator | a password change succeeds; administrator on and off succeed; demoting the last administrator is refused |
| O5 | After a reboot | both users sign in with their current passwords; every file written and synced before is unchanged; the root locked, sign-out closes the folder; homed's key pair and the machine ID unchanged; the recovery key opens the folder |
| O6 | Wipe | wiping the only administrator is refused; wiping the other user leaves no record, image, folder or user; the remaining user is untouched |
| O7 | After another reboot | the wiped account stays gone; the other signs in, files unchanged |
| O8 | Another TPM | the area does not open, homed and the service do not run, the area's LUKS header is unchanged |
| O9 | Back on the right TPM | the area opens, the user signs in, files unchanged |
| O10 | No crash | no homed, homework or service crash or assertion during the run |

**Results.** All ten pass on x86_64 in CI under Secure Boot with the job's test keys: runs 49005505429 and 49028093396, job "accounts O". They also pass on aarch64 on the Mac (HVF, no Secure Boot), on the final service and image (`build/week4/local/F5`).

## 5. The stress test (spec 04 section 14.1)

### 5.1 How each part is run

- **Three users** (`u1` an administrator, `u2`, `u3`), 1 GiB folders, created through the service at the start of each part. Each part runs on a fresh copy of the installed disk with a fresh TPM.
- **Part A.** Two workers, each taking the least-used free user, so two users are signed in at a time and the three take turns. A round: sign in; start the probe; write and sync a 4 KiB file in `~/user/ag/`; change the display name; every fifth round change the password; sign out; check the folder is closed. Every 50th round also checks every file written so far; at the end every user signs in and every file is checked. Any failed request fails the part (limit 6).
- **The probe** (fail condition 5): a program run as the user, in the user's slice (`systemd-run --uid --slice=user-UID.slice`), that tries every 2 ms to create a file in the folder's root and logs each success with its times. A success outside every window of the service's log fails the part; successes inside a window are counted (the exception D114 accepted).
- **Part B.** One job per kind of interruption (power cut, homed killed, service killed), 100 each, a third at least during a password change (34 password changes, 22 sign-ins, 22 record changes, 22 sign-outs). homed or the service is killed from inside the guest at a random moment into the request (uniform over 0 to 95% of its measured duration), and the guest records whether the kill came before the request ended. A power cut is the host killing QEMU at a random moment between when, in calibration, the request was seen to start and to end; it landed if the request's end mark is not in the console log. An interruption that did not land during a request does not count and the request is tried again, up to three times the count. After each: every user signs in (with the old or the new password after a password change), every file is checked, the root is locked, a new file is written and synced, the user signs out and the folder is closed; the interrupted user's recovery key is tried; and the interrupted request, if it did not take effect, is made again and must succeed (limit 7).
- **Part C.** On `u2`, signed in: (1) the folder filled (a preallocated file, then 64 KiB files, then 1-byte files, until the file system refuses); (2) separately, the partition holding `/home` filled the same way. Each time a password change and a record change, then sign-out and sign-in with the disk still full; then the space is freed, the user signs in (any password), and any refused request is made again and must succeed; then the full check with the recovery key.
- **Part D.** 200 pairs of requests for the same user at once, in three kinds taken in turn (a password change during a sign-out, a record change during a sign-in, two record changes), started 0 to 0.3 s apart. A refusal is allowed; afterwards the root must be locked if the folder is open, every refused request must then succeed, and every tenth pair the full check runs.
- **Part E.** 100 sign-outs, each with, running as the user from the folder: a program holding 21 files open (and its working directory in `~/user`); a sandbox started the way Flatpak starts an app (`bwrap --unshare-all` with a root file system from `~/apps` and `~/user` bound in); and a rootless podman container running from a root file system in `~/apps`, its storage under `~/config/xdg/data`. Every sign-out must succeed (limit 6) and close the folder within 15 seconds after the programs are ended (limit 8).
- **Part F.** 100 restarts of the machine: every second one with homed's machine-side records emptied (homed stopped, every `*.identity` and blob directory removed, the signing key pair kept); 10 of them are power cuts (5 of each kind), the ones with records present taken with two users signed in. After each, every user must be known again with the same administrator flag (taken back in from the folder alone when the records were emptied), sign in with the password, and find every file.
- **Crashes** (fail condition 4): this boot's journal at every login and at the end of each part, and the journal forwarded to the second console, are searched for a core dump, an abort, a segmentation fault, an assertion, a Rust panic or a crashed homework, in lines of homed, homework or the service. homed killed by Part B shows as `status=9/KILL`, which is not counted.
- **Short version**, after every build: Part A 50 rounds; Part B 20 interruptions (7 power cuts, 7 homed kills, 6 service kills); Part C as in full; Part D 14 pairs; Part E 7 sign-outs; Part F 7 restarts, 2 of them power cuts. The counts for C to F are our choice; spec 04 names only the 50 rounds and 20 interruptions.

### 5.2 Results

The final run is 49028093396 (commit `7d449cc`, x86_64, Secure Boot with test keys, a 12 GiB disk, three 1 GiB folders). Its merged results file, `accounts-stress-results` (`stress-results.txt` in it), reads:

```
A           verdict=pass  rounds=1000/1000 ops=3200 failed_ops=0 probe_attempts=1125836 probe_in_window=902695 window_ms_max=12636.0 passwd_s_median=8.301 signin_s_median=1.049 signout_s_median=0.231 fail1=0 fail2=0 fail3=0 fail4=0 fail5=0
B-frontend  verdict=pass  landed=100/100 attempts=110 passwd=34 signin=22 update=22 signout=22 recovery_key_opens=110/110 fail1=0 fail2=0 fail3=0 fail4=0 fail5=0
B-homed     verdict=pass  landed=100/100 attempts=110 passwd=34 signin=22 update=22 signout=22 recovery_key_opens=110/110 fail1=0 fail2=0 fail3=0 fail4=0 fail5=0
B-power     verdict=fail  landed=100/100 attempts=109 passwd=34 signin=22 update=22 signout=22 recovery_key_opens=108/109 boots=110 fail1=1 fail2=0 fail3=0 fail4=0 fail5=0
C           verdict=pass  cases=2 refused_while_full=0 signin_while_full_refused=0 signin_after_free=0/0 recovery_key_opens=2/2 fail1=0 fail2=0 fail3=0 fail4=0 fail5=0
D           verdict=pass  pairs=200/200 refused_or_failed=0 fail1=0 fail2=0 fail3=0 fail4=0 fail5=0
E           verdict=pass  signouts=100/100 failed=0 deactivate_s_max=0.15 end_programs_s_max=5.16 running=100/100/100 fail1=0 fail2=0 fail3=0 fail4=0 fail5=0
F           verdict=fail  restarts=100/100 present=50 emptied=50 power_cut=10 taken_back_in=50/50 admin_unknown_until_signin=50/50 boot_s_max=53.8 fail1=5 fail2=0 fail3=0 fail4=0 fail5=0
```

(The `seconds=` fields are left out here.) Reading it:

- **Fail condition 1 in Part B with power cuts: one user locked out by homed.** In interruption 81, the power was cut during a password change, after homed had replaced the password's key slot but before it had written the new record (section 6.12). Neither password then opened the folder. The same change made again, with the old password and the recovery key, repaired it. The results file shows the recovery key as not opening in that one case (108/109): the harness did not try it, because the check stopped once the passwords failed (since fixed, not rerun). That it opens is inferred from the repair, which could only have unlocked the folder through the recovery key's slot.
- **Fail condition 1 in Part F: five sign-ins refused for lack of disk space, after restart 95.** Each time homed took a folder back in after its records were emptied, it gave the image's free space back and allocated it again. That cycle loses partition space (section 6.13).
- **Fail conditions 2 to 5:** none occurred in any part: no lost or damaged file, no folder left open, no homed or service crash, and no write in the root outside a window.
- **Limits 6 to 8:** every operation in Parts A and E succeeded. In Part F, every operation succeeded except the five sign-ins above. Every sign-out in Part E finished within 0.15 s of the programs being ended, which took at most 5.16 s. In Parts B, C and D no request was refused that did not then succeed.
- **Recorded:**
  - Sign-in takes about 1.05 s and sign-out about 0.23 s (medians).
  - A password change takes about 8.3 s, and the root is writable for all of it: the longest window was 12.6 s.
  - The user's probe got a file into the root 902,695 times, every one inside a window. That is the exception D114 accepted, measured.
  - The recovery key opened the folder after every interruption it was tried after.
  - With records emptied, the administrator flag was unknown until the user's first sign-in, every time (section 6.8).
- **Part C** now has nothing to refuse: with folders allocated in full and kept so, a full partition does not reach a folder (section 6.7).

**The first full run, 49013926086** (commit `1bd64ce`), found three faults that were then fixed:
- the space leak of section 6.7: sign-ins refused in Parts A, B with the service killed, and F;
- the busy relock of section 6.10: the root left writable, the probe got in outside a window, and limit 6 failed in Part A;
- the harness misreading the console (section 6.11): Part B with homed killed and with power cuts gave no result.

C, D and E passed at full counts in that run as well. Its results file is kept at `build/week4/evidence/full2/run1-stress-results.txt`.

**Short version in CI** (run 49005505429, commit `1bd64ce`): every part passes, on the image before the last two fixes. On the Mac (aarch64), the short version of every part passes on the final service (`build/week4/local/F5`), and so does Part A at full count (`build/week4/local/A5`: 1,000 rounds, no failure, no probe file outside a window).

## 6. Findings

### 6.1 homectl waits forever for a password after a wrong one

homectl reads `$PASSWORD` and `$NEWPASSWORD` on its first attempt only. When homed answers that a secret is wrong or missing, homectl asks again through the password agent (`systemd-ask-password`), and `--no-ask-password` does not stop it (systemd 261.5, `homectl.c`, `handle_generic_user_record_error`). With no agent answering, the call hangs. Seen on the first password change on our image: homed asked for the recovery key and homectl waited 10 minutes until the service's time limit. Hence D-Bus for every request with a secret, and the prompt-proof namespace for homectl.

### 6.2 A password change needs the recovery key

homed rebuilds every LUKS key slot from plaintext on a password change, so it needs the plaintext of every secret the record holds: the current password and, if the account has one, the recovery key (`homework.c`, the check that every hashed password and recovery key has a plaintext). Without the recovery key homed refuses (`BadRecoveryKey`). So with a recovery key made at account creation (spec 04, "Recovery key at account creation"), every password change must be given the recovery key as well. The service passes it from the client (`$RECOVERYKEY`). This is a question for the owner (section 11).

### 6.3 The windows are long

The root is writable for the whole of homed's request, not only for its record write: about 0.25 s for a record change and 7 to 8 s for a password change on the Mac (homed derives a new key with Argon2 for each slot). In Part A on the Mac, the probe created files in the root thousands of times during those windows, and every one was inside a window. This is the exception D114 accepted, measured: a user's program that watches for it can put entries into the root during any password change.

### 6.4 A homework killed during a request blocks the folder

Killing homed during a password change on a closed folder left the folder's encrypted device and loop device open. The restarted homed called the folder dirty and refused to open it ("Device mapper device /dev/mapper/home-u2 already exists, refusing") until those were removed by hand or the machine restarted: the user could not sign in. Found by the short Part B on aarch64; fixed in the service (section 2.2), not in homed.

### 6.5 Locking the root while homed is still writing locks the user out

When the service was killed during a password change and restarted, it locked the root at once, while homed was still changing the password. homed had already replaced the LUKS key slots, then could not write `~/.identity` ("Read-only file system"), and neither the old nor the new password opened the folder: the proof's lockout, caused this time by our front end. Fixed: the service waits until homed's state has settled before it locks a root. The general weakness stays in homed: it replaces the key slots before it writes the record, with no way back if the write fails.

### 6.6 A full partition locked the user out with sparse folder images

With the proof's sparse images (`--luks-discard=yes`), the folder's file system can run out of room on the partition before it is full itself. Part C, run on the Mac (aarch64, systemd 261.5 from freedesktop-sdk 26.08.6, 1 GiB folder, `--storage=luks --fs-type=btrfs --luks-discard=yes --auto-resize-mode=off`, one recovery key), produced fail condition 1, the proof's lockout again. The exact sequence, from the journal (times in seconds):

1. User `u2` signed in; the service's lock in place (folder root mounted read-only, `apps`, `config`, `user` bind-mounted read-write).
2. As root, the partition holding `/home` (the btrfs partition the image file `/home/u2.home` lives on) was filled with preallocated files, then small files, until ENOSPC.
3. The loop device's writes into the now-full backing file failed. At 15:44:02.268 the kernel logged `critical space allocation error, dev loop4` and `BTRFS warning (device dm-1): bdev /dev/mapper/home-u2 unexpected block io error: 3`. At 02.272 it logged `BTRFS error (device dm-1 state A): Transaction 77 aborted (-EIO)` and `forced readonly`. The folder's own file system was read-only from here on. The user did nothing in it; only btrfs's own metadata writes failed.
4. At 02.328, `u2` changed its password through the service: homed's `ChangePasswordHome` with the old password and the recovery key (the service lifts its lock first). homed went `active → passwd-while-active`. Then homework ran:
   - `Discovered used LUKS device … validated password`, `Provided password unlocks user record`;
   - `Reconciling header user identity completed`, then the same for the embedded identity;
   - 08.145 `Added LUKS key slot 2.`, 10.137 `Added LUKS key slot 3.`;
   - 10.142 `Destroyed LUKS key slot 0.`, 10.147 `Destroyed LUKS key slot 1.`;
   - 10.150 `Wrote LUKS header user record.`;
   - 10.151 `Failed to create .identity file in home directory: Read-only file system`.

   homed then logged `Change operation failed: Read-only file system` and went back to `active`. The caller got `System.Error.EROFS`.
5. A record change got the same EROFS. Sign-out succeeded: homework logged `Discarded unused 901M`, unmounted and closed the device.
6. Sign-in with the old password: `Provided password unlocks user record` (homed's machine-side record still held the old password's hash), then `No valid password for LUKS superblock` (the old slots were gone). homed answered BadPassword.
7. Sign-in with the new password: `None of the supplied plaintext passwords unlock the user record's hashed passwords or recovery keys` (the machine-side record was never updated). BadPassword.
8. The space was freed. Sign-in with either password failed exactly as in steps 6 and 7, so freeing the space does not repair it.
9. A password change given the old password and the recovery key succeeded at 15:44:23: the recovery key opens the new slots, and the record unlocks with the old password. After it, sign-in with the new password worked and every synced file was intact.

**The defect, in homed's terms.** During a password change, homework writes the new key slots, destroys the old ones and writes the new record into the LUKS header before it writes the record into the folder (`~/.identity`). When that last write fails, it reports the error but leaves the new slots and the new header record in place, and homed keeps its old machine-side record. The old password then matches homed's record but no key slot. The new password matches a key slot but not homed's record. Only the recovery key gets the user back in. Any failure of the `.identity` write after the slots are replaced does this: here a file system forced read-only by the full partition; equally an I/O error, or a read-only mount over the root, which our own front end caused once (section 6.5). The evidence is the journal excerpts `build/week4/logs/partC-local-passwd.txt` (steps 3 to 5) and `build/week4/logs/partC-local-homed.txt` (steps 5 to 9), on the build machine and not in the repository. Nothing has been reported upstream.

**What changed here.** The service then made folders allocated in full while open (`--luks-discard=no`, homed's default), and later in full always (section 6.7). With either, the same Part C passes:
- the folder's file system never runs out from under it;
- the password and record changes succeed with the partition full;
- sign-in with the partition full is refused cleanly ("Not enough disk space for home u2"), which limit 7 allows;
- once space is freed, sign-in succeeds with the new password.

This keeps the stress test honest, but it changes what users get, and it is a question for the owner (section 11, question 3, and section 6.7).

### 6.7 What full-size folder images mean for disk space, and the space they leaked

**Three ways to store a folder image, measured.** Each was measured on our image on the Mac, with a 1 GiB folder over 12 to 20 cycles. One cycle is: sign in, write and sync 8 MiB, sign out, sync the partition. The measures are the partition's used space (`btrfs filesystem usage`) and the image's allocated size. The evidence is in `build/week4/evidence/space/` (`space.log`, `space2.log`, `space-after-fix.log`).

| Image | homed options | Image's allocated size | Partition space used per cycle |
| --- | --- | --- | --- |
| Sparse (the proof's) | `--luks-discard=yes` | what the folder holds: grows 8 MiB a cycle | about 8 MiB, the data written |
| Full size while open (homed's default) | `--luks-discard=no` | all 1 GiB at sign-in, given back at sign-out ("Allocated additional 900.9M", "Discarded unused 901M") | **about 256 MiB, never returned**: 5 GiB lost in 20 cycles that wrote 160 MiB; still lost 40 s later and after `sync` |
| Full size always (now used) | `--luks-discard=no --luks-offline-discard=no` | all 1 GiB, always | 0 |

**The leak.** With homed's default, every sign-in re-allocates the free part of the image with `fallocate`, and every sign-out punches it out again. btrfs frees a data extent only when no part of it is still in use. Writing a few MiB into a freshly allocated region keeps the large extents it lands in, so the rest of those extents is never returned to the partition. This explanation is inferred from btrfs's known behaviour; what was measured is the loss. In the first full CI run (run 49013926086, a 12 GiB test disk), sign-ins began to be refused with "Not enough disk space" in Part A after about 300 rounds, in Part B with the service killed after about 75 interruptions, and in Part F after 95 restarts, with nothing new in the folders to account for it. Those refusals are counted as fail condition 1 in that run. They come from our choice of image options (section 6.6), not from homed's handling of an interruption.

**Now used: full size always.** The service makes folders fully allocated, and they stay so (`--luks-discard=no --luks-offline-discard=no`). The same measurement then shows no loss at all (`space-after-fix.log`). A full partition can no longer reach a folder's file system, so the lockout of section 6.6 cannot come from it either. The cost is the one D101 meant to avoid: **every folder holds its whole size on the partition, open or closed, from the day it is made.**

- **Default size.** The service gives a folder 2 GiB unless asked, with automatic resizing off (`--auto-resize-mode=off`). It changes only on request: the service has no resize request yet; `homectl resize` would do it. Three users with 64 GiB folders take 192 GiB of the disk however little they keep in them.
- **Sign-in on a nearly full disk** needs no free space now, since nothing is allocated at sign-in. But a folder cannot be created or grown unless its whole size is free.
- **Alternatives, none tested here beyond the measurements above:**
  1. **Sparse images with a reserve.** Keep `--luks-discard=yes` (no leak, space shared) and keep a share of the partition free that users cannot fill: a reserve file the service shrinks when needed, or a btrfs quota on the users' subvolume. That makes a full partition rarer, not impossible, and the lockout of section 6.6 stays one step away.
  2. **homed's own resizing** (`--auto-resize-mode=shrink-and-grow`, homed's default for LUKS with btrfs, with `--rebalance-weight`). homed grows open folders into free space and shrinks them at sign-out. It may hit the same extent loss as the default, and it adds more moments where homed writes; it needs its own Part C and space measurement. It was turned off following the proof.
  3. **A fix in homed** for the lockout of section 6.6: write `~/.identity` before replacing the key slots, or keep the old slots until every copy of the record is written. This makes sparse images safe whatever fills the partition. It would be a carried patch or an upstream change; spec 04 section 14.1 sends that choice to the owner.
  4. **Our own account service** (the alternative to D114): it would own the image's allocation and the key-slot and record order.

### 6.8 After the records are emptied, the administrator flag is unknown until sign-in

With homed's records emptied (Part F), homed still lists every folder image it finds in `/home` (state `unfixated`), but knows nothing of it but its name until the user signs in: the record, with the administrator flag, the display name and the picture, is read from the folder at that sign-in. So the sign-in screen would show bare names and nobody as administrator until each user has signed in once. Part F's check of the flag is made after every user has signed in again; it records how often the flag was unknown before (every time). This is what D111 keeps the records in the machine area to avoid; it happens only when the area's records are lost.

### 6.9 Power cuts put the TPM in dictionary-attack lockout, and then nobody could sign in

The short Part B with power cuts, run on the Mac on the image with every other fix, failed after its third cut: from the fourth boot on, the machine area did not open (`tpm2_hmac`: "authorizations for objects subject to DA protection are not allowed at this time because the TPM is in DA lockout mode"), homed did not start, and every sign-in failed (15 times fail condition 1). The machine-ID unit in the initrd failed the same way.

The cause: both keys (the machine ID's and the machine area's) were primary keys with dictionary-attack protection, the TPM's default. A TPM counts an unorderly shutdown after such a key was used as one failed authorization. A local run that only booted, used the keys and cut the power (`build/week4/evidence/tpm-da/da.log`) shows the counter at 0, 0, 1, 1, 1, 2 over six boots. swtpm allows 3 failures (`TPM2_PT_MAX_AUTH_FAIL` 3), then refuses for 1,000 seconds per failure (`LOCKOUT_INTERVAL`, `LOCKOUT_RECOVERY` 0x3E8). Real TPMs have their own limits, commonly larger, but the mechanism is the same: a laptop whose battery runs flat a few times would lock its users out until the TPM forgives it.

Fixed: both keys are made with `noda`. With the area's key so made, the same experiment kept the counter at 0 over nine boots and eight power cuts (`build/week4/evidence/tpm-da/da-after-noda.log`; the local image's initrd, and so its machine-ID key, was still the old one, so the area's key alone made the difference there). Their authorization value is empty, so the protection guarded nothing. The derived machine ID and the area's secret change with the template; no installed machine depends on them yet. Evidence of the failure: `build/week4/evidence/tpm-da/` (an excerpt of the serial log and the results). **What `noda` gives up (commit `1bd64ce`).** The TPM's dictionary-attack protection limits how often someone can try to guess an object's authorization value: each wrong guess counts, and after the limit the TPM refuses every protected object for a while. Our two keys have an empty authorization value. Nobody has to guess anything, and a wrong guess cannot happen, so the protection never stopped anyone. Its only effect was the count on unorderly shutdowns, which locked out our own boot. With `noda`:
- **Not given up:** anyone who can run commands against the TPM on this machine could already compute both secrets as often as they liked, with or without the protection. What actually guards the machine area's secret is still missing: binding the key to our signed boot policy (section 2.1, "Left out"). Until that exists, any system booted on the machine can open the area, as before.
- **Given up:** if a later design gives these keys a real authorization value (a PIN, or a password-derived value for a TPM-less fallback), that value would be guessable without limit. Such a design must drop `noda` and handle unorderly shutdowns another way, for example with a policy that needs no authorization value.
- **Gained, besides the fix:** a power cut no longer adds to a counter that is shared by every protected object on the TPM. So our boot no longer uses up the attempts of other protected keys on the machine (a disk-encryption PIN set up by the owner, for instance).

The template change also changes the derived values: on a machine that already has an area, the new key would not open it, and the machine ID would change. No installed machine has one yet. Changing either again later would need a migration step.

This is outside accounts in part (the machine ID is spec 08's) and is reported as a proposed edit to spec 08 (section 12).

### 6.10 A file held open in the root kept the root writable

In the first full Part A (run 49013926086), 7 of the service's attempts to lock a root again after a record or password change failed with "mount point is busy". The kernel refuses to make a mount read-only while any file on it is open for writing, and the probe (the user's program that keeps creating files in the root, then closing and deleting each) had one open at that moment. The root then stayed writable; the probes got files in outside any window 107 times (fail condition 5; the results file counts it once per user, 3); and the service reported the password change as failed although homed had made it. A program that means to could create a file in the root during any window and hold it open, and keep the root writable for good. This is a front-end bug, and it undoes the lock that D114 relies on.

Fixed in the service: the remount is retried for half a second. After that, every process of the folder's user that holds a file in the root (not in `apps`, `config` or `user`) open for writing is killed with SIGKILL, and the remount is tried again, for up to 2 seconds in all. Programs of other users and root's are never killed. Part A also now tries the new password after a password change reported as failed, so that a misreported change is not counted as a lockout.

### 6.11 The harness misread the console once in about 600 commands

Two of the first full run's jobs (Part B with homed killed, and with power cuts) stopped with a harness error, not a verdict: the shell's prompt landed in front of the driver's output on the serial console, and the harness could not parse it. The harness now takes the JSON object from wherever it starts on the line. Those two parts have no result from that run.

### 6.12 A power cut during a password change locked a user out (homed)

Part B with power cuts, interruption 81 (run 49028093396), had `u3` change its password with its folder closed. The journal (`build/week4/evidence/full2/B-power-81-lockout.txt`):
- homework opened the image, then logged `Added LUKS key slot 2.` (the new password) and `Added LUKS key slot 3.` (the recovery key, re-added);
- 11 ms later it logged `Destroyed LUKS key slot 0.` (the old password);
- the power was cut there, before slot 1 was destroyed and before any record was written.

After the restart, homed's machine-side record still held the old password and the old recovery key; the LUKS header held the new password's slot and the old recovery key's slot.
- The old password matched the record but no key slot: "No valid password for LUKS superblock".
- The new password matched a key slot but not the record: "None of the supplied plaintext passwords unlock the user record's hashed passwords or recovery keys".

The user could not get in with either password: fail condition 1.

The same password change, given the old password and the recovery key, then succeeded: homed authenticated the old password against its record and opened the image with the recovery key's slot. It rebuilt the slots and wrote every copy of the record. This is the same defect as section 6.6, with a power cut instead of a failed write: homed destroys the old password's key slot before any copy of the new record exists, and nothing ties the two together.

The danger is limited to the moment between the old slot's destruction and homed's write of its machine-side record, a small fraction of the 7 to 8 seconds a change takes. That fits 1 lockout in the 34 password changes cut in this run. By spec 04 section 14.1 this is "a lockout … that comes from homed itself": the D114 condition is not met. The repair needs the recovery key. Our service could do it automatically when a sign-in with either password fails after an interrupted change, but fail condition 1 says the user must not need the recovery key or any repair.

### 6.13 Taking a folder back in loses disk space

When homed's records are emptied (Part F), homed's first sign-in of each folder takes it back in. It then gives the image's free space back ("Discarded unused 1004.4M") and allocates it again at once ("Allocated additional 1004.4M"), although the folder's record says the space is to be kept allocated. It seems to work from defaults until it has read the folder's record (inferred). Each such cycle loses partition space as in section 6.7. Over 50 restarts with emptied records, on the 12 GiB test disk, that was enough for sign-ins to be refused for lack of space from restart 96 on. Evidence: `build/week4/evidence/full2/F-adoption-discard.txt`. This happens only after the machine area's records are lost, but every such loss costs each folder's free space.

## 7. Verified, inferred, not done

**Verified** (by a test whose results file was read, or by a measurement kept under `build/week4/`):
- Accounts survive reboots: they are created, used and wiped through the service, on x86_64 under Secure Boot, and on aarch64 on the Mac (O1 to O10).
- The machine area does not open with another TPM and is left untouched (O8). Without dictionary-attack protection on its key, power cuts no longer raise the TPM's lockout counter (section 6.9).
- The stress test's results, in section 5.2. That includes the homed lockout of section 6.12, which was read in the journal.
- The space measurements of section 6.7. The full-size-always images lose no space over 20 cycles.

**Inferred, not verified:**
- That the recovery key opened the folder in Part B interruption 81: from the repair, not from a sign-in.
- The btrfs mechanism behind the space loss (section 6.7), and homed's reason for discarding at take-back (section 6.13).
- That real TPMs behave like swtpm on unorderly shutdown (section 6.9). Their limits differ.
- That the relock fix holds against a program that holds a file open on purpose. The full Part A on the Mac had no failure and never needed to kill a program, so the kill path is untested.

**Not done:**
- aarch64 in CI. The image builds there; the accounts tests ran on aarch64 only on the Mac.
- A real Flatpak app in Part E: a bwrap sandbox stands in for it.
- Everything section 2.1 lists as left out of the machine area.
- PAM, a greeter, and requests from users rather than root.
- A full rerun after the last harness change (the recovery key tried when the passwords fail).

## 8. CI runs

| Run | Commit | What | Result |
| --- | --- | --- | --- |
| 49005505429 | `1bd64ce` | build, integrity, ordinary path, short stress test | ordinary path and short stress test pass; integrity fails on E1 only, because the test did not yet expect the machine area to persist (fixed in `275be2f`) |
| 49013926086 | `1bd64ce` | full stress test (dispatched base run) | fails: A, B with the service killed and F on the space leak; B with homed killed and with power cuts on harness errors; C, D, E pass; integrity E1 as above |
| 49028093396 | `7d449cc` | full stress test (dispatched base run) | fails: B with power cuts (homed lockout, section 6.12) and F (space at take-back, section 6.13); A, B with homed and with the service killed, C, D, E, the ordinary path and every integrity test pass |

Earlier runs on `base/week4` (48994411819, 48995474670, 48996431497, 49001384164, 49001912529, 49002885989) were cancelled by later pushes and give no result. The full runs were started as dispatched base runs with `accounts-mode=full`, because `accounts.yml` cannot be dispatched by itself until it exists on `main`.

## 9. Choices made on the owner's behalf

1. **The machine area's secret from an unbound TPM primary key** (section 2.1), like the machine ID: no boot-policy binding yet.
2. **homed's own signing key pair, kept in the machine area**, rather than one derived from the TPM (spec 04 section 8.4).
3. **No per-user key slots on the machine area**: a TPM that refuses leaves homed off and nobody can sign in.
4. **Folder images allocated in full, always** (`--luks-discard=no --luks-offline-discard=no`), unlike the proof's sparse images (`--luks-discard=yes`) and unlike homed's default, which gives the space back at sign-out: sections 6.6 and 6.7. Kept for the stress test; it goes against D101's shared free space, so it is an owner question (section 11, question 3), not a settled choice. Also `--auto-resize-mode=off` and `--enforce-password-policy=no`. 1 GiB folders in the tests; the service's default is 2 GiB.
5. **Recovery keys at creation are optional in the service** (`--recovery-key`); the tests create every account with one.
6. **Refusing to demote the last administrator**, like refusing to wipe it (D131 speaks of wiping only).
7. **Wipe erases the LUKS key slots before homed removes the image**, so the data is unreadable even if the file's blocks remain.
8. **An empty skeleton** for new folders, rather than editing the image's `/etc/skel`.
9. **The service is root-only**: no request from users yet.
10. **NSS lookups of homed users** (homed's userdb, used by `id` and `ls`) are not counted as calls to homed.
11. **The read of "the same request then succeeds"** for a password change: if the new password works after the interruption, the change took effect and is not made again; otherwise the same change is made again and must succeed.
12. **The Flatpak app in Part E is a bwrap sandbox started as Flatpak starts apps**, not a Flatpak app: the image has no Flatpak runtime and the test machine no network, and Flatpak itself would need a writable `~/.var` in the read-only root (spec 04 section 1.2 covers the redirection, not built).
13. **Part B's interruptions count only when they land during a request**, with retries up to three times the count; a kill or cut after the request had ended is logged but not counted.
14. **Pacing under homed's rate limit** (25 a minute per user) rather than raising the limit.
15. **`StartLimitIntervalSec=0`** for the service: systemd restarts it however often it stops.
16. **Sign-out gives programs 5 seconds after SIGTERM** before SIGKILL.

## 10. What comes next

- **The owner's choice on D114** (spec 04 section 14.1, "If it fails"): a small carried homed patch that orders the slot replacement after a record copy exists (or keeps the old slots until every copy is written), or our own account service.
- **The owner's choice on folder storage** (sections 6.6 and 6.7; section 11, question 3).
- Rerun the full stress test after either change. The harness now tries the recovery key in every case.
- Deal with the take-back discard (section 6.13). The service could pass the folder's record to homed before the first sign-in, or the space could be reclaimed afterwards; neither has been tried.
- Make `accounts.yml` dispatchable on its own, by merging it to `main`.

## 11. Questions for the owner

1. **Password changes need the recovery key** (section 6.2). Options: ask for the recovery key at every password change; make accounts without a recovery key; keep a copy of each recovery key where the service can reach it (the machine area, which defeats part of its purpose); or our own account service, which could keep the recovery key's slot untouched.
2. **The windows** (section 6.3): the root is writable for 7 to 8 seconds during every password change. D114 accepted a window; is one this long acceptable?
3. **How folder images use the disk** (sections 6.6 and 6.7). Sparse images locked a user out when the partition filled. Full-size images given back at sign-out (homed's default) leaked about 256 MiB of the partition per sign-in. Full-size images kept allocated (now used) do neither, but every folder holds its whole size, open or closed, against D101's "free space is shared, no sizes fixed at install". Options: keep them; sparse images with a reserve kept free; homed's own resizing (to be measured); a homed fix (carried patch or upstream) for the record write failing after the key slots are replaced; or our own account service.
4. **PAM.** freedesktop-sdk's PAM stack calls homed directly on any PAM login of a homed user (`pam_systemd_home`). For every homed call to go through our service, our image's PAM configuration must leave it out, which means our own PAM configuration rather than freedesktop-sdk's. Spec 04 section 8.2 plans session start through PAM with `pam_systemd_home`; it should go through the service.
5. **Who may ask the service what**: users signing in, users changing their own password, administrators adding users. When this was written only root could ask anything. **Answered** in [26](26-account-service.md) section 18.4: a socket for each kind of caller, with its own requests.

## 12. Proposed edits to other specs and the tracker

Proposed for the orchestrator; none made here.

- **Spec 04 section 14.1:**
  - record the verdict (fails, section 6.12) and the run ID;
  - note that the short version now runs after every build;
  - Part C: a full partition cannot reach a folder that is kept fully allocated, so its meaning depends on the storage choice.
- **Spec 04 section 8.2:** session start should go through the account service, not straight to homed through `pam_systemd_home` (section 11, question 4).
- **Spec 04 section 8.4:** homed's signing key pair is homed's own, kept in the machine area, until the derived key exists.
- **Spec 04, quotas (the paragraph on homed's resizing):** homed's default storage leaks partition space on btrfs (section 6.7); the service turns resizing and offline discard off.
- **Spec 04 section 3.6 (the machine area):**
  - the area as built (section 2.1), with what is left out;
  - the keys are made with `noda` (section 6.9).
- **Spec 08 section 7.2 (the machine ID):** the key template gains `noda`, and the derived machine ID changes with it (section 6.9).
- **D114:** its record should be marked with the stress test's result once the owner has chosen. The stress test's failure is new information for it.
- **D101:** the storage question of section 6.7 bears on "free space is shared".
- **Tracker (`specs/open-questions.md`):**
  - Q118 (the stress test): run, fails on a homed lockout;
  - new questions for the storage choice, password changes needing the recovery key, the window's length, PAM and who may ask the service what (section 11).
