# Proof: the file plan (spec 04) and snapshots (spec 09)

Run in December 2026 by a delegated agent, in one QEMU virtual machine. This is a record of what was tried and what happened; it changes no decision. Proposed changes to the specs are at the end.

The scripts are in [`tools/proof/file-plan/`](../../tools/proof/file-plan/). `vm.sh` prepares and runs the virtual machine; the `guest/` scripts run inside it, in the order of their numbers.

## Verdicts

| Step | What was tested | Verdict |
| --- | --- | --- |
| 1 | systemd-homed, LUKS2 home with btrfs, two users, locked when signed out, a read-only root with three subvolumes | **Partly.** Homes, locking and subvolumes work. A root-owned root breaks homed. An immutable root (`chattr +i`) left two homes unrecoverable after a password change. A read-only bind mount over the root works, but needs a helper around every homed operation, and one homed crash was seen. |
| 1e | Sign-in with homed's host-side copies gone (`cards/` emptied), `homectl adopt` | **Pass.** `adopt` of the image, then sign-in with the password, 1.5 s. |
| 2 | XDG directories under `~/config/`, read-only home root | **Pass, with findings.** The variables reach the session and the user manager. git, gpg and ssh fail or degrade when they try to write to the root; Python and sqlite lose their history silently. |
| 3 | Flatpak per-user installation at `~/config/cache/flatpak`, overrides, app data location | **Partly.** Installation works, and a user-level global override can limit apps to `~/user`. Three things fail as designed: no app starts with a read-only home root, the machine-wide override is ignored for a user installation, and specific paths an app requests (such as `~/config/...`) survive `!home`. App data in `~/apps/<id>/` works only through a root helper's private mount namespace. |
| 4 | Machine area: LUKS2 image opened at boot with a TPM-computed secret, user key slots, TPM refusal | **Pass.** The computed (not sealed) secret works. The token question has two answers: systemd-cryptsetup does not try tokens when given a key file, but plain `cryptsetup open` does. |
| 5 | NetworkManager, BlueZ and the hostname keeping state in the machine area | **Partly.** NetworkManager: pass; Wi-Fi joined at boot with nobody signed in. Hostname: works only through a load-and-save pair of units. Bind mounts and symlinks fail. BlueZ: not testable, because there is no virtual Bluetooth controller in the test bed. |
| 6 | Rootless Podman as a homed user, storage in the user's folder, `~/user` mounted; bubblewrap inside a container | **Partly.** Podman with `--userns=keep-id` works. Rootless `--userns=auto` cannot reach `~/user` at all. A root-started `--userns=auto` container with an idmapped mount works. bubblewrap and Flatpak inside a rootless container need `seccomp=unconfined` plus `systempaths=unconfined`, or `--privileged`. |
| 7.1–7.2 | Spec 09: snapshot creation latency and count (0, 50, 200, 500 snapshots) | **Partly.** Idle creation took 7–60 ms at every count. Under fio load p99 was 0.63–1.3 s: within 2 s, but over spec 09's 1 s mark at 200 snapshots. One or two writes per 40 s took 0.5–1 s once snapshots existed. Space ran out at 523 snapshots, so 1,000 were not reached. |
| 7.3 | Spec 09: deletion, with quotas off, simple quotas and full qgroups | **Fail.** Deleting 50 snapshots stalled foreground writes for up to 5–6 s with quotas off, whether all at once or paced 1 per 2 s. Simple quotas: up to 4 s. Full qgroups: the cleaner managed 13 snapshots in about 8 minutes, which confirms the pitfall. |
| 7.4 | Spec 09: `btrfs send --no-data` between two snapshots | **Pass.** All 1,000 scripted changes were reported, in 0.24 s. File renames show up as `link` plus `unlink`, not `rename`. |
| 7.5 | Spec 09: fanotify attribution | **Pass, with one condition.** A filesystem mark is refused (`EXDEV`) through the home mount and through any path inside a subvolume. It is accepted through a mount of the filesystem's top level, and that mark then sees writes made through every mount, idmapped ones included. 100% of 46,000 events named the right writer's cgroup, including writers that had already exited. Overflow was not forced. |
| 7.6 | Spec 09: restore by reflink, through a container's bind mount and an idmapped mount | **Pass.** A 3 GiB file was restored in 6–8 ms by every route. A whole tree of 200,000 files took 29 s; a writable snapshot of the whole subvolume took 0.4 s. |
| 7.7–7.10 | Spec 09: space policy, SQLite WAL, review mode, cadence | **Not run** (time). |
| 8 | Sign-in time; I/O inside the home versus outside | **Pass.** `homectl activate` took 3.2–4.2 s (11.2 s on a cold first run). A password sign-in over ssh took 4.5–4.6 s. No throughput loss was visible inside the LUKS home. |

## Test bed and versions

- Host: an Apple Silicon Mac. QEMU 11.1.4 with hvf; an aarch64 `virt` machine with 4 CPUs and 4 GiB of memory. swtpm 0.10.2 as a TPM 2.0 (`-device tpm-tis-device,ppi=off`; without `ppi=off` hvf refuses the device). edk2 firmware. The host was heavily loaded by other builds (load average 117–189), so every time below is noisy and probably pessimistic.
- Guest: Fedora 45 Cloud, kernel **7.3.8-300.fc45.aarch64** (the run started on 7.2.11; `kernel-modules-extra` brought in 7.3.8, and every snapshot and fanotify number is from 7.3.8).
- systemd 262 (262-3.fc45). homed is part of the main systemd package in Fedora 45; there is no separate `systemd-homed` package.
- cryptsetup 2.8.9, btrfs-progs 7.1, tpm2-tools 5.8.
- Flatpak **1.18.6** (rpm `flatpak-1.19.0^really1.18.6-1.fc45`), bubblewrap 0.13.1.
- podman 6.1.3, crun 1.29.1.
- NetworkManager 1.58.1, wpa_supplicant 2.12.1, bluez 5.88, fio 3.42.
- SELinux was set to permissive, as a test-bed workaround that the design does not need (D18: no SELinux). In enforcing mode, homed's LUKS homes and the machine area's files carry no label: sshd could not enter the home, and NetworkManager ignored the profile in the area.
- What this test bed is not: it is not our image (`/etc` and `/var` were persistent, not in memory), and there was no graphical session or compositor.

## Step 1: systemd-homed

Commands: `guest/01-homed.sh`, `01b-layout.sh`, `01c-immutable.sh`, `01d-rofs.sh`, `01e-adopt.sh`.

```
homectl create alice --storage=luks --fs-type=btrfs --disk-size=40G \
  --enforce-password-policy=no --luks-discard=yes --auto-resize-mode=off
```

**Basics: pass.**

- Creation took 9–23 s. `homectl activate` took 3.1–3.8 s; `homectl deactivate` took 3.4 s.
- After deactivation the device-mapper device is gone and `/home/alice` is an empty mountpoint, which homed marks immutable. Signed out means locked.
- The image `/home/alice.home` is a GPT disk image holding LUKS2. It is sparse (40 GB apparent, 17 MB used when new) and has the NOCOW attribute.
- Inside the LUKS volume, the btrfs top level holds a single subvolume, `alice/` (id 256), which is the home. homed mounts it with `idmapped` and `user_subvol_rm_allowed`. Mounting the same filesystem at `subvolid=5` gives a root-only view where a history area can sit beside `alice/`, outside anything the user's session mounts.
- After an unclean shutdown the home showed the state `dirty`. The next activation ran a filesystem check ("File system check completed") and signed in normally.

**What homed writes into the root of the home:**

- `.identity` (0600): the signed user record. It contains `privileged.hashedPassword`.
- `.identity-blob/` (0700): the blob directory.
- The `/etc/skel` files: `.bash_logout`, `.bash_profile` and `.bashrc`.
- On disk these are all owned by uid 65534. homed's idmapped mount shows uid 65534 as the user.

Copies outside the home:

- `/var/lib/systemd/home/alice.identity`. It also holds `privileged.hashedPassword`. This answers spec 04's unverified question: yes, the host-side record holds the password hash.
- `/var/cache/systemd/home/alice/`, the blob directory.
- The LUKS header also carries a copy of the record.

**The layout `apps/`, `config/`, `user/` as subvolumes under a read-only root.** Three approaches:

1. **The root owned by root, mode 0755: fail.** homed maps the on-disk owner of the home's top directory to the user. A root-owned top directory therefore breaks the mapping on the next activation: the subvolumes (on disk 65534) appear as `nobody`, and the user is denied access to their own folders.
2. **`chattr +i` on the user-owned root: fail, and dangerous.** It works for the user, who can then create, rename, chmod and chattr nothing in the root. But homed writes `.identity` into the root on every record change.
   - `homectl passwd` first changed the LUKS key slot ("Destroyed LUKS key slot 0", "Wrote LUKS header user record"), then failed to write `.identity` ("Operation not permitted").
   - The three record copies then disagreed, and **neither the old nor the new password could activate the home**.
   - Recovery failed three ways: adding the old password back to LUKS; `homectl unregister` followed by `adopt` (the home stayed "unfixated"); and removing the embedded `.identity` (homed requires it).
   - Reproduced on a second user, with the password changed while that user was signed out.
   - `homectl remove` then deleted the image but failed on the immutable mountpoint ("Operation not permitted").
3. **A read-only bind mount over the root, with each subvolume bound read-write onto itself: works, with a helper.** The helper locks the root with `mount --bind $H/x $H/x` for each subvolume, then `mount -o remount,bind,ro $H`.
   - For the user and for root, the root is read-only and the three folders are writable.
   - homed itself needs the root unlocked during any record write (`passwd`, `update`) and during deactivation. With the root unlocked, `homectl passwd` worked and the new password activated the home.
   - Deactivating with the submounts still present makes homed retry "busy" for about 30 s, then fail, and the home is left lingering.
   - One `homectl update` issued while the root was read-only, just after such a failed deactivation, crashed homed with an assertion: `Assertion '!h->current_operation' failed at src/home/homed-home-bus.c:487, function bus_home_update_record(). Aborting.`

**Sign-in with the host-side copies gone (spec 04 section 14, step 3), `01e-adopt.sh`: pass.**

- `homectl unregister bob` removed `/var/lib/systemd/home/bob.identity` and the cached blobs. bob was then listed as `unfixated`.
- `homectl adopt /home/bob.home` returned 0.
- `homectl activate` with bob's password succeeded in 1.5 s. homed logged "Home bob is signed exclusively by our key, accepting" and wrote the host-side copies back.
- This works because the record is signed by this machine's homed key (`/var/lib/systemd/home/local.private`). On a machine with a different key, adopting would need that key, or a record signed by a key the machine trusts. That case was not tested.

**Meaning for the design:**

- The root cannot be read-only by ownership or by an immutable flag. Only a mount-level read-only view works, and homed must be coordinated with it: every record change and every deactivation needs the root unlocked first. That is a carried change to homed, or a wrapper that owns all homed operations.
- homed will always want `.identity` and `.identity-blob` in the root and copies `/etc/skel` there. The "exactly three entries" rule must allow homed's two entries; `/etc/skel` should be empty.

## Step 2: XDG relocation and a read-only root

Commands: `guest/02-xdg.sh`, `guest/50-rouge-xdg`.

The variables reached both the PAM session and the systemd user manager through two pieces:

- `pam_env` lines using `/home/@{PAM_USER}/config/...`. `@{HOME}` did not work.
- A user environment generator in `/etc/systemd/user-environment-generators/`.

A first attempt with `/etc/environment.d/*.conf` and `${HOME}` leaked an unexpanded `${HOME}` into the ssh session and overrode `pam_env`.

Programs run in a signed-in session under `strace`:

| Program | Writes aimed at the home root | Result with the root read-only |
| --- | --- | --- |
| `git config --global` | `~/.gitconfig.lock` | "could not lock config file … Read-only file system", exit 255. git would use `$XDG_CONFIG_HOME/git/config` only if that file already exists. |
| gpg | `~/.gnupg` | "Fatal: can't create directory", exit 2. Needs `GNUPGHOME`. |
| ssh | `~/.ssh/known_hosts` | Warning; the host key is not remembered. ssh has no XDG support. |
| python3 REPL | `~/.python_history` | Fails silently. `PYTHON_HISTORY` exists in Python 3.13 and later. |
| sqlite3 | `~/.sqlite_history` | Fails silently. Needs `SQLITE_HISTORY`. |
| bash | `~/.bash_history` | Not exercised (no terminal), but bash writes there unless `HISTFILE` is set. |
| less, wget, vim, tmux, nano, flatpak | none | Clean: they follow the XDG variables. |

Podman needs an `/etc/subuid` entry for the homed user (step 6). homed does not provide one.

**Meaning for the design:** the session must set `GNUPGHOME`, `HISTFILE`, `PYTHON_HISTORY`, `SQLITE_HISTORY` and git's XDG file (create `~/config/xdg/config/git/config`). For ssh, either accept that it cannot remember hosts or patch it (an `~/.ssh` that is a link into `config/` is not possible with a read-only root, unless the link is created before the root is locked).

## Step 3: Flatpak

Commands: `guest/03-flatpak.sh` (`global`, `install`, `probe-app`, `sandbox`, `routes`).

**Installation: pass.**

- `FLATPAK_USER_DIR=~/config/cache/flatpak`. Installed `org.gnome.Calculator` and `org.gnome.TextEditor` from Flathub. They share the GNOME 51 runtime.
- Calculator, with the runtime, took 282 s; TextEditor then took 12 s.
- The installation is 2.5 GB, almost all of it the runtime: Platform 1.2 GB, `GL.default` 26.08 and `26.08-extra` at 461 MB each, codecs 34 MB.
- Everything landed under `~/config/cache/flatpak`.

**With the home root read-only, no app starts: fail.** Flatpak creates `~/.var/app/<id>` on every run:

```
error: mkdirat(.var): Read-only file system
```

**Where grants and overrides go:**

- `flatpak override --user` writes `$FLATPAK_USER_DIR/overrides/<id>` and `.../overrides/global`.
- The portal permission store is in `$XDG_DATA_HOME/flatpak/db`, which is `~/config/xdg/data/flatpak/db`.

**The machine-wide override: fail.**

- `/var/lib/flatpak/overrides/global` with `filesystems=~/user;!home;!host;!host-etc;!host-os;` is shown by `flatpak --system override --show`.
- It is **not applied** to apps from the user installation, even with nothing installed system-wide. A probe app built with `--filesystem=home` still received the whole home, and Calculator did not receive `~/user`.

**The same override at the user level: pass, with a gap.**

- In `$FLATPAK_USER_DIR/overrides/global` it does cancel the app's `home` and grants `~/user`.
- But **specific paths an app requests survive `!home`**. The probe's `--filesystem=~/config/secrets` (read-write) and `--filesystem=~/apps:ro` were still mounted.
- Each must be negated per app (`!~/config/secrets;!~/apps`). That works; verified by marker files that never reached the host.
- `xdg-documents` resolved to `~/user/documents`.

**App data in `~/apps/<id>/`:**

- By default, data goes to `~/.var/app/<id>/{data,config,cache,.local}`.
- **Route A, a per-app `HOME=~/apps/<id>`: fail.** Data lands at `~/apps/<id>/.var/app/<id>/`. `~` in overrides now means the fake home, so `~/user` is lost unless every override uses absolute paths. The app also sees the fake `HOME`.
- **Route B, a root helper with a private mount namespace: pass.** The helper:
  1. runs `unshare -m --propagation slave`;
  2. `rbind`s the real home aside;
  3. puts a tmpfs over `$H`;
  4. binds `apps`, `config` and `user` back;
  5. binds `~/apps/<id>/data` at `.var/app/<id>`;
  6. remounts the tmpfs read-only;
  7. drops to the user and runs `flatpak run`.

  The app's data then lands in `~/apps/<id>/data/`, and `~/user` stays read-write. It needs `rbind` (a plain bind loses the read-write submounts) and slave propagation, because the document portal's FUSE mount arrives after the namespace is made.
- A third route, a Flatpak option for the data directory, does not exist in 1.18.6.

**Not tested:** a graphical run (no compositor).

**Meaning for the design:**

- Spec 04 section 9.1's "machine-wide override from an empty system installation" does not work. The override must be in each user's installation, `~/config/cache/flatpak/overrides/global`, written by the system, and the user must not be able to change it. The user owns `config/`, so they can.
- Requested specific paths must be negated per app at install time. Alternatively, Flatpak needs a patch: a "deny everything outside `~/user`" mode, plus an app data directory option.
- Route B is a root helper on every app launch. Patching Flatpak (a data directory option) is simpler and is probably the honest choice.

## Step 4: the machine area and the TPM

Commands: `guest/04-machine-area.sh` (`setup`, `computekey`, `adduser`, `removeuser`, `verify`, `tokens`, `refuse`), `guest/04b-cryptsetup-tokens.sh`.

**Computed, not sealed: pass.**

- The TPM holds a keyed-hash (HMAC) key created inside it (`sensitivedataorigin`), at persistent handle 0x81000100, with a policy on PCRs 7 and 16.
- The secret is `tpm2_sign` over SHA-256 of a label, in a policy session that is salted with an ECC primary and encrypted (`tpm2_sessionconfig --enable-encrypt`).
- The result is deterministic, 32 bytes, computed in 635–739 ms.
- `tpm2_hmac` did not work with a policy session: `TPM_RC_AUTH_UNAVAILABLE` (0x12F) in `SequenceUpdate`. `tpm2_sign` with the keyed-hash key gives the same HMAC in one command.
- Nothing secret is stored on disk.

**At boot: pass.**

- `machine-area-key.service` computes the key to `/run/machine-area.key` before `systemd-cryptsetup@machine-area`. The crypttab line is `machine-area <image> /run/machine-area.key headless=yes,keyfile-erase,nofail`.
- `systemd-cryptsetup` opened the area in 304 ms with no prompt and erased the key file.
- Boot times: kernel 0.96 s, initrd 4.65 s, userspace 9.0 s.

**User slots: pass.**

- Each user gets 32 random bytes in `~/config/machine/area.key` (root-only), added with `luksAddKey`, plus a LUKS2 token `{"type":"rouge-user","user":…}` naming the slot.
- alice's slot opens the area.
- bob's slot was added, then removed with `cryptsetup token remove` and `luksKillSlot -q` (no key file; with the slot's own key file, batch mode returns 2). After removal bob's secret is refused and alice's still works.

**TPM refuses: pass.**

- After `tpm2_pcrextend 16:sha256=…`, which stands in for a changed boot, `tpm2_sign` fails and the area cannot be opened by the TPM.
- alice's key file opened it in 201 ms.
- Re-enrolling the TPM slot needs the TPM to compute again, which needs a good boot. PCR 16 resets at reboot.

**Does systemd-cryptsetup try tokens when given a key file?** A `systemd-tpm2` token was planted, enrolled for the current PCRs.

| Command | Wrong key file given | Result |
| --- | --- | --- |
| `systemd-cryptsetup attach … headless=yes` | yes | **Refused.** It does not fall back to tokens. Same with `token-timeout=0`. With `tpm2-device=` it logs "Failed to create TPM2 context: Invalid argument" and still refuses. |
| `systemd-cryptsetup attach … headless=yes` | no key file | Opened through the token. |
| `cryptsetup open --key-file WRONG` | yes | **Opened through the token** ("Key slot 2 unlocked"). |
| `cryptsetup open --key-file WRONG` with `--disable-external-tokens`, `--key-slot 0` or `--token-id 99` | yes | Refused. |

**Meaning for the design:**

- The crypttab route with a computed key file is safe from planted tokens.
- Any other code that opens the area with `cryptsetup` (for example, the sign-in path using a user's slot) must pass `--disable-external-tokens` and `--key-slot N`, or a planted token can open the area in its place.
- Not done: building a sealed-slot area from outside with `systemd-cryptenroll --tpm2-device-key`, and putting back an older copy of the area.

## Step 5: shared config in the machine area

Commands: `guest/05-shared-config.sh` (`setup`, `hostname-sync`, `exercise`, `verify`, `wifi`).

The area is mounted at `/var/lib/rouge/area`.

**NetworkManager: pass.**

- `shared/networkmanager` is bind-mounted on `/etc/NetworkManager/system-connections` by a mount unit ordered after the area.
- A Wi-Fi profile saved with `nmcli` landed in the area with its PSK.
- The Wi-Fi fixture is `mac80211_hwsim radios=2`, with hostapd on `wlan1` as `ProofNet` (WPA2).
- After a reboot with nobody signed in, `wlan0` was connected to ProofNet and `nmcli` showed the profile served from the area.
- Two fixture issues: hostapd started before NetworkManager left the AP invisible (order it after NetworkManager), and the profile needed a static address because the fixture runs no DHCP server.

**Hostname: partly.** Three approaches:

1. **A file bind mount on `/etc/hostname`: fail.** `hostnamectl` replaces the file by rename, so it gets "Failed to write '/etc/hostname': Device or resource busy".
2. **`/etc/hostname` as a symlink into the area: fail.** hostnamed replaced the symlink with a regular file, and the area was not updated.
3. **Copy in and copy back: works, with a race.**
   - `rouge-hostname-load.service` copies the area's file to `/etc/hostname` before hostnamed and NetworkManager.
   - A path unit on `/etc/hostname` copies changes back.
   - The hostname came back after a reboot. PID 1 first sets the stale `/etc/hostname`, then the load unit corrects it.
   - The first change after boot raced the load unit and was not saved; later changes were.

**BlueZ: not testable.** There is no Bluetooth controller in the VM. Fedora does not package `btvirt`, and `hci_vhci` alone needs an emulator. The bind mount of `shared/bluetooth` on `/var/lib/bluetooth` is in place but unexercised.

**Not done:** a VPN for alice hidden from bob; and the check that only time sync and update units ran before sign-in.

**Meaning for the design:**

- NetworkManager's state can live in the area as planned.
- The hostname should not be a file in the area. Either our own small hostname service sets it from the area at boot, before PID 1 needs it, or the hostname moves to the kernel command line or credentials.
- The race and the "PID 1 sets it first" ordering argue for setting it in the initrd.

## Step 6: rootless Podman and bubblewrap in a container

Commands: `guest/06-podman.sh` (`prep`, `run`), `guest/06b-bwrap-matrix.sh`.

**Storage in the user's folder: pass.**

- The homed user needed an `/etc/subuid` and `/etc/subgid` range (`prep`).
- `graphroot` was set to `~/apps/agent-manager/containers/storage` through `~/config/xdg/config/containers/storage.conf`. It ran with native overlay; the fedora:45 pull took 5.4 s; the storage was 880 MB after the tests.
- Nothing new appeared in the home root.
- Some overlay layer directories are unreadable to the user outside the user namespace (`du` reports "Permission denied"). Backups and snapshots that read them must run as root.

**`~/user` mounted into containers:**

| Mode | Result |
| --- | --- |
| rootless `--userns=keep-id`, `-v ~/user:~/user` | **Pass.** Files are owned by the user. |
| rootless `--userns=auto` | **Fail.** "chdir to `/home/alice/user`: Permission denied". The container's uids map to none of the user's files. |
| rootless `--userns=auto` with `:idmap` | **Fail.** `mount_setattr`: "Operation not permitted". An unprivileged user may not create an idmapped mount of a filesystem they do not own. |
| rootful `--userns=auto` with `-v ~/user:…:idmap` through homed's mount | **Fail.** `mount_setattr`: "Operation not permitted". The source is already an idmapped mount, and the kernel refuses to idmap it again. |
| rootful `--userns=auto` with an idmapped mount of the raw btrfs view, `idmap=uids=@65534-<uid>-1;gids=@65534-<gid>-1` | **Pass.** The container's user writes files owned by the user. The source must be the subvolume reached through a non-idmapped mount (the `subvolid=5` view), and the mapping must start from 65534, homed's on-disk owner. |

**bubblewrap and Flatpak inside a container** (the user's installation mounted read-only):

| Options (rootless) | `unshare -U` | bwrap with `/proc` | bwrap without `/proc` | `flatpak run` |
| --- | --- | --- | --- | --- |
| `--userns=keep-id` | ok | fail | ok | fail (ldconfig) |
| `keep-id` + `seccomp=unconfined` | ok | fail | ok | fail |
| `keep-id` + `seccomp=unconfined` + `systempaths=unconfined` | ok | **ok** | ok | **ok** |
| `keep-id` + `--cap-add=SYS_ADMIN` | ok | fail | fail | fail |
| `keep-id` + `--privileged` | ok | ok | ok | ok |
| `--userns=auto`, any options | ok | ok with SYS_ADMIN or `--privileged` | ok | fail (cannot read the installation) |

Mounting a fresh `/proc` fails because Podman masks parts of `/proc`. `systempaths=unconfined` removes the masks; with them gone, bubblewrap and `flatpak run` work in a rootless container.

**Meaning for the design:**

- Spec 05's agents can mount `~/user` with `keep-id`.
- `--userns=auto` for agents needs envd, as root, to make the idmapped mount from the raw view. That is one more reason for envd to be root, and the source must not be homed's mount.
- Flatpak inside an agent container needs `systempaths=unconfined` and `seccomp=unconfined`. That is a weaker container; the design should decide whether agents may run Flatpak apps at all.

## Step 7: snapshots (spec 09 section 11)

Commands: `guest/snapfill.py`, `07-snapbench.sh`, `07-delete.sh`, `sendcheck.py`, `fanwatch.py`, `07-attrib.sh`, `attrib_report.py`, `07-restore.sh`.

**The tree.** `user/bench`: 200,000 small files in a source-like tree, 500 photo-sized files (2–5 MB), and a 3 GiB file; 200,501 files and 6.4 GB in all. Filling took 118 s.

This is scaled down from spec 09's 20 GB and 5 GB file, to fit the time and the disk. Snapshot creation cost depends on metadata changed since the last snapshot, not on total size, so the scale matters less than the churn.

- The snapshots go to `history/` at the top level of the user's btrfs, beside `alice/`, reached through a root-only `subvolid=5` mount.
- Quotas are off unless stated.
- Churn between snapshots: 0.2% of the small files (400) rewritten, 2 photos rewritten and 8 MB of the large file rewritten.

### 7.1 and 7.2: creation latency and snapshot count

`07-snapbench.sh`: at each level, the script took 10 snapshots idle and then 10 snapshots while `fio` ran buffered 4 KB random writes into a 1 GiB file in `user/` for 40 s. fio logged the worst latency in each 100 ms window. After that it ran ordinary file operations, then churned and snapshotted up to the next level. Each sample has n=10, so p99 is the maximum.

| Existing snapshots | Idle create p50 / max | Loaded create p50 / max | fio IOPS | fio p99 | fio worst 100 ms window | Windows over 500 ms | Create 10k files + sync | `find` 200k | Delete 10k + sync | Used / free (MiB) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 21 / 37 ms | 381 / 633 ms | 13,088 | 0.98 ms | 268 ms | 0 of 381 | 1.02 s | 0.18 s | 0.48 s | 12,973 / 27,137 |
| 50 | 15 / 30 ms | 317 / 954 ms | 13,975 | 0.97 ms | 544 ms | 2 of 370 | 1.04 s | 0.09 s | 0.28 s | 16,537 / 23,501 |
| 200 | 7 / 60 ms | 358 / 1,315 ms | 15,242 | 0.92 ms | 963 ms | 2 of 361 | 1.00 s | 0.13 s | 0.26 s | 23,737 / 15,858 |
| 500 | 11 / 12 ms | 538 / 1,294 ms | 16,411 | 0.71 ms | 809 ms | 1 of 358 | 1.03 s | 0.27 s | 0.26 s | 36,382 / 2,211 |

- **1,000 snapshots were not reached: the 40 GB home ran out of space at 523.** Each snapshot with this churn pinned about 45 MB: 400 small files, 2 photos and 8 MB of the large file, plus the 1 GiB fio file captured in the loaded snapshots. That is the free-space finding: history grows by roughly the churned data per snapshot, and a 40 GB home filled in about 500 snapshots of modest churn.
- Deleting all 523 at once took 0.1 s for the command. The cleaner then needed **251 s** to finish, about 2 snapshots per second, with the machine otherwise idle.
- Against spec 09's pass marks:
  - idle p99 under 500 ms: **pass** at every level (under 60 ms);
  - loaded p99 under 2 s: **pass** (at most 1.3 s);
  - at 200 snapshots, loaded p99 under 1 s: **fail** (1.3 s);
  - fio throughput within 20% of zero snapshots: **pass** (it rose, which is noise);
  - no write stalled over 500 ms: **fail** from 50 snapshots on. One or two 100 ms windows per 40 s run had a write that took 0.5–1 s.
- The host's load (other builds, load average over 100) makes the stall figures unreliable in both directions. They should be measured again on real hardware before the cadence is set.
- Ordinary operations (create, find, delete) did not slow with the snapshot count.
- Not done: the git checkout and build load.

### 7.3: deletion

`07-delete.sh`. Each round:

1. take 50 snapshots, with churn between them;
2. delete all 50 at once while fio does 4 KB random writes for 60 s;
3. take 50 more;
4. delete them paced, 1 every 2 s (scaled down from 1 per 10 s), while fio runs for 120 s.

"Cleaner done" is when `btrfs subvolume sync` returns.

| Mode | Create 50: p50 / max | Delete 50 at once: cleaner done | fio worst 100 ms window | Windows over 500 ms | Next 50 creates: max | Paced delete: all cleaned | fio worst window, paced | Windows over 500 ms, paced |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Quotas off | 298 ms / 2.1 s | 57 s | **5.0 s** | 11 of 399 | 7.2 s | 135 s | **6.1 s** | 35 of 586 |
| Simple quotas (`quota enable --simple`) | 198 ms / 0.47 s | 69 s (the delete command alone took 1.2 s) | 2.9 s | 26 of 315 | 4.0 s | 138 s | 4.0 s | 45 of 564 |
| Full qgroups (enable plus rescan: 2.9 s) | 891 ms / 3.3 s | **13 of 50 cleaned after about 8 minutes**; round stopped | not recorded | not recorded | not run | not run | not run | not run |

- With full qgroups, `quota disable` took 35 s. The remaining 37 snapshots were then cleaned in 69 s.
- Earlier, with nothing else running, the 523 snapshots of 7.2 were deleted at once: the command took 0.1 s and the cleaner 251 s.
- Against spec 09's pass marks:
  - "paced deletion causes no stall over 1 s": **fail**. Pacing at 1 per 2 s did not help; it spread the stalls over more windows.
  - "full qgroups confirmed worse": **confirmed**, by a wide margin.
- Simple quotas were no worse than quotas off here, and possibly better, but the host noise is larger than the difference.
- For comparison, creating snapshots under the same fio load gave at most a 1 s window (7.1). Deletion, not creation, is what stalls writes.
- Not measured: whether a slower pace (1 per 10 s as specified, or deletion only when the user is idle) avoids the stalls.

### 7.4: what `btrfs send --no-data` reports

`sendcheck.py`: snapshot A, then 1,000 scripted changes in `bench/src`, then snapshot B:

- 400 files modified;
- 200 deleted;
- 200 renamed;
- 190 created in a new folder;
- 10 created and deleted again;
- one folder renamed.

Then `btrfs send --no-data -q -p A B | btrfs receive --dump`.

- **Every change was reported:** 200 of 200 deletions, 200 of 200 renames, 400 of 400 modifications, 190 of 190 creations, and the folder rename. The 10 files created and deleted inside the interval did not appear, which is correct.
- The dump of 3,309 lines took **0.24 s**.
- **File renames appear as `link NEW dest=OLD` followed by `unlink OLD`, not as `rename`.** Only the folder rename (and the temporary names of newly created files) use `rename`. A parser that counts `link` plus `unlink` of the same inode as a rename gets them all. A first parser that looked only at `rename` missed all 200.
- Modifications show as `update_extent` with offset and length, plus `utimes`.

### 7.5: fanotify attribution

`fanwatch.py probe`, as root, kernel 7.3.8:

| Path the mark is placed through | filesystem mark, FID reporting | mount mark, dirent events | mount mark, data events only | inode mark on a directory |
| --- | --- | --- | --- | --- |
| `/home/alice/user` (homed's idmapped mount, a subvolume) | **EXDEV** | EINVAL | EXDEV (FID) / ok (fd mode) | ok |
| `/home/alice` (homed's mount of subvolume `alice`) | **EXDEV** | EINVAL | EXDEV / ok | ok |
| the `subvolid=5` top level, mounted by root | **ok** | EINVAL | ok | ok |

On this kernel a filesystem mark is accepted only through a path whose subvolume is the filesystem's top level. Spec 09's assumption that it can be set "through a subvolume" is false here. A root-only mount of `subvolid=5`, which envd needs anyway for the history area, is enough. Mount marks still refuse create, delete and rename events, as documented.

**The attribution test** (`07-attrib.sh`): one filesystem mark through the top-level mount. It is set with `FAN_REPORT_DFID_NAME`, close-after-write, create, delete and moves, and `FAN_REPORT_PIDFD`. For each event the watcher reads the writer's **cgroup ID from the pidfd** with `PIDFD_GET_INFO` (`PIDFD_INFO_CGROUPID | PIDFD_INFO_EXIT`), and compares it with the cgroup ID each writer recorded for itself.

Four writers ran at once, each doing 2,000 operations (scaled down from 10,000). A quarter of the operations were short-lived `sh -c 'echo x > f'`, a quarter `mmap` writes from a short-lived python, a quarter rename, and a quarter create-then-delete:

1. a host process in its own systemd scope;
2. a "Flatpak-like" process in `app-flatpak-<id>-<n>.scope`;
3. a rootless Podman container (`--userns=keep-id`) with `~/user` bind-mounted;
4. a root-started Podman container with `--userns=auto` and an idmapped mount of the raw `user/`.

| Run | Events | Right cgroup | Wrong | None | Writer's /proc already gone when read | Overflow | Watcher CPU |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Unlimited queue, reader keeping up | 23,773 | 23,773 (100%) | 0 | 0 | 6,230 (26%) | 0 | 4.83 s over about 60 s, about 8% of one core (python, one read per event batch) |
| Limited queue, reader sleeping 0.2 s per read | 22,221 | 22,221 (100%) | 0 | 0 | 13,875 (62%) | 0 | 0.76 s |

- **Attribution was exact for every event, including the 26–62% whose process had exited before the event was read.** `PIDFD_GET_INFO` keeps working on the pidfd of an exited process, and the kernel keeps the cgroup ID for it. That answers spec 09's "(unverified) a cgroup-ID record would be better and does not exist": the record exists by this route.
- Writes made through homed's idmapped mount, the container bind mount and the container's idmapped mount were all seen by the one mark.
- The `mmap` writes were reported through close-after-write.
- Not achieved: forcing a queue overflow. The default 16,384-event queue never filled, because each read drains thousands of events. Overflow handling is therefore unverified.
- The CPU figure is for a python stand-in printing every event, not an optimized envd. It is above the 3% target, and the `git clone` and `npm install` load was not run.

### 7.6: restore

`07-restore.sh`, from a read-only snapshot in `history/`:

| Restore | Time |
| --- | --- |
| A 3 GiB file, `cp --reflink=always` from the snapshot into the live `user/`, as root on host paths | 8 ms (byte-identical) |
| One small file | 7 ms |
| The whole `src/` tree, 200,000 files, `cp -a --reflink=always` | 29.0 s (`diff -r` clean) |
| The whole `user/` subvolume as a writable snapshot (to swap in by rename while `user/` is unmounted) | 0.38 s |
| A 3 GiB file inside a rootless `keep-id` container: snapshot mounted read-only, `~/user` read-write | 6 ms; the file is owned by the user |
| A 3 GiB file inside a root-started `--userns=auto` container with idmapped mounts of both the snapshot and `user/` | 6 ms; the host sees the user as owner |

- `btrfs filesystem du` showed all three copies of the large file fully shared, with 0 bytes exclusive.
- One condition: the snapshot, read through the raw view, is owned by on-disk uid 65534 and is unreadable inside a container until it is idmapped the same way homed does it: `mount --bind -o ro,X-mount.idmap="u:65534:<uid>:1 g:65534:<gid>:1"`, or Podman's `idmap=uids=@65534-<uid>-1`. With that, reflink works through bind and idmapped mounts.

### 7.7 to 7.10

Not run: the space policy, SQLite WAL integrity across 100 snapshots, review mode and the cadence check. The time box was spent on the decisive steps above.

## Step 8: timing

`08-timing.sh`.

**Sign-in:**

| Measure | Round 1 | Round 2 | Round 3 |
| --- | --- | --- | --- |
| `homectl activate` (unlock LUKS, fsck if dirty, mount) | 11.2 s (cold, right after heavy I/O) | 4.2 s | 3.2 s |
| `homectl deactivate` | 3.2 s | 3.7 s | 2.4 s |
| Password sign-in over ssh, to the first command (PAM, homed activation, session) | 4.6 s | 4.5 s | 4.6 s |

Earlier runs under heavier host load: activation took 3.1–3.8 s, and ssh sign-in 5.4–12.9 s. The LUKS key derivation uses homed's default argon2id settings, which are part of every activation.

**Throughput.** fio with direct I/O and libaio at queue depth 16, on a 1 GiB file, for 15 s per test:

| Test | Inside the LUKS home (`~/user`) | `/var/tmp` (same virtual disk, no LUKS) |
| --- | --- | --- |
| Sequential read, 1 MiB | 5,278 MiB/s | 4,206 MiB/s |
| Sequential write, 1 MiB | 697 MiB/s | 657 MiB/s |
| Random read, 4 KiB | 52,646 IOPS | 15,557 IOPS |
| Random write, 4 KiB | 16,884 IOPS | 2,280 IOPS |

The home is not slower, but this does not prove that LUKS is free. homed's loop device sits on a file in the outer btrfs, so `--direct` inside the home does not bypass the guest's page cache under the loop device. The outer `/var/tmp` pays btrfs copy-on-write and checksums on direct I/O, while the home image is NOCOW. The only safe reading is that there is no visible penalty at desktop scale; a fair measurement needs real hardware.

**Who can take snapshots.** Signed in as alice, with no root helper:

- `btrfs subvolume snapshot -r ~/user ~/user/.snap-test` succeeded, and so did a snapshot into `~/apps/`.
- Deleting them also succeeded, because of homed's `user_subvol_rm_allowed`.

So the user, and any process running as the user that can reach a subvolume (an agent container with `~/user` mounted included), can create and delete snapshots inside the home. History must stay at the top level of the filesystem, which only root can reach, as spec 09 already puts it.

## What the design should change

These are proposals for the orchestrator. The specs were not edited.

1. **Spec 04 sections 1.1 and 9.3: the read-only root.**
   - Drop "root-owned" and any `chattr +i` approach. homed maps the root's on-disk owner to the user, and an immutable root can make a home unrecoverable on a password change.
   - Use a mount-level read-only view instead, with the three subvolumes bound read-write. Every homed operation that writes the record, and every deactivation, must be wrapped by a helper that unlocks the root first. In practice this means our own front end owns all homed calls (sign-in, password change, sign-out), or a small carried patch to homed.
   - Allow homed's `.identity` and `.identity-blob` in the root, and ship an empty `/etc/skel`.
2. **Spec 04 section 8.1, Q52: homed is usable, but brittle around its record.**
   - The three copies of the record (host, LUKS header, embedded) can diverge and lock the user out.
   - The host copy holds the password hash.
   - `adopt` from the image alone works on the same machine; a different machine key was not tested.
   - A homed assertion crash was seen during unusual operations.
3. **Spec 04 section 9.3 and spec 03: the XDG variables are not enough.** The session also needs `GNUPGHOME`, `HISTFILE`, `PYTHON_HISTORY`, `SQLITE_HISTORY` and a pre-created git XDG config file. ssh has no relocation: decide whether to patch it or keep `~/.ssh` as a link created before the root is locked. Set them through `pam_env` plus a user environment generator, not `environment.d` with `${HOME}`.
4. **Spec 03 section 4 and spec 04 section 9.1: Flatpak does not fit unpatched.**
   - With a read-only home root, no app starts (`~/.var` is created on every run).
   - The machine-wide override is ignored for user installations.
   - Specific paths an app requests survive `!home`.

   Either carry a Flatpak patch (an app data directory option pointing at `~/apps/<id>`, honouring system overrides for user installations, and a "nothing outside `~/user`" policy), or run every app through a root helper's mount namespace (route B, shown to work). The patch is smaller and less fragile. The global override must also live where the user cannot edit it, which `config/` is not.
5. **Spec 04 section 3.4 and section 8.3: the hostname.** Do not keep `/etc/hostname` as a file in the area; bind mounts and symlinks both fail. Set the hostname from the area early (initrd or a unit before hostnamed), and save changes through our own settings path, not hostnamed's file.
6. **Spec 04 section 3.6: the machine area.**
   - The computed secret works as written. Record that `tpm2_sign` with a keyed-hash key is the way to compute it over a policy session; `tpm2_hmac` fails there.
   - Every `cryptsetup open` of the area outside crypttab must use `--disable-external-tokens --key-slot N`: plain `cryptsetup` opens through any planted token, even when given a key file.
   - btrfs needs at least about 109 MiB, so the area cannot be 64 MiB as btrfs. Use 128 MiB, or a smaller filesystem.
7. **Spec 05: agent containers.**
   - `--userns=auto` with `~/user` needs envd (root) to idmap the raw `user/` subvolume, from a non-idmapped mount, mapping on-disk 65534 to the user.
   - Rootless `--userns=auto` cannot work.
   - Container storage has root-only directories.
   - Flatpak or bubblewrap inside an agent container needs `systempaths=unconfined` and `seccomp=unconfined`.
8. **Spec 09 section 3.3: attribution.**
   - The filesystem mark must be placed through a mount of the filesystem's top level (`subvolid=5`). It is refused through the home or any subvolume path.
   - Replace "(unverified) a cgroup-ID record would be better and does not exist" with: `FAN_REPORT_PIDFD` plus `PIDFD_GET_INFO` returns the cgroup ID even after the writer has exited. That gave 100% exact attribution here, with 26–62% of writers already gone.
   - Overflow handling and envd's CPU under real load remain to be measured.
9. **Spec 09 sections 3.2 and 4.3: the change parser.** File renames come out of `send --no-data` as `link` plus `unlink`. The parser must pair them.
10. **Spec 09 section 4.2 and spec 05: restore into containers.** A snapshot read from the history area must be idmapped (65534 to the user) before a container can read it; then reflink restores take milliseconds.
11. **Spec 09 sections 1.3, 5.1 and 12: deletion is the dangerous operation, not creation.**
    - Creating snapshots stayed under 1.3 s even under load, at up to 500 snapshots.
    - Deleting 50 stalled writes for 3–6 s, paced or not.
    - Thinning should delete in small batches only when the user is idle (no foreground writes), and the cadence should limit how many snapshots ever need deleting.
    - Full qgroups are ruled out (13 deletions in 8 minutes).
    - Simple quotas looked acceptable and deserve a measurement on real hardware.
12. **Spec 09 section 5: space.** With modest churn (about 45 MB per snapshot), a 40 GB home filled at about 500 snapshots, and freeing them took 4 minutes of cleaner time. The free-space floor must account for the cleaner's delay: space comes back minutes after the deletion command, not at once.
13. **Spec 09 section 7: who can snapshot.** homed mounts homes with `user_subvol_rm_allowed`. Any process running as the user can create and delete subvolumes inside the home, an agent's `~/user` included. That is harmless only while history stays at the filesystem's top level, which the user cannot reach. Consider whether `user_subvol_rm_allowed` should be turned off; it is homed's choice, not ours.

## What could not be tested, and why

- BlueZ state in the area: no virtual Bluetooth controller in Fedora (no `btvirt`).
- A graphical session, the sign-in screen, accessibility, and memory for two sessions: no compositor in the test bed.
- Spec 04 section 14 step 1 as written (our image, `/etc` and `/var` in memory) and step 2's derivation of the machine ID, homed keys and NetworkManager key from the TPM key: the test bed is Fedora with a persistent `/etc`. Only the machine area's secret was derived.
- A sealed-slot area built from outside, an older copy of the area put back, the VPN check, and section 10's reset and removal operations: time.
- Spec 09 steps 7 to 10, the git-checkout-and-build load in step 1, the `git clone`/`npm install` CPU check and forced overflow in step 5: time.
- Scale: 6.4 GB and 2,000 operations per writer, not 20 GB and 10,000.
