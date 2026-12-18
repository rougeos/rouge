# 32. The guarantees to the user: what the base system provides

Status: **a proposed design, not built; the eight questions it put to the owner are answered ([D173](../decisions/D173-how-the-guarantees-are-kept-eight-choices.md), section 7), and sections 1 to 6 and 8 were brought in line with those answers on 2026-12-18** (tasks T114 and T113). The five guarantees themselves are decided by the owner (D84 to D88, kept in [15-desktop-guarantees.md](15-desktop-guarantees.md)). Everything below is a proposal written by delegated agents and read by the OS coordinator, who checked on the lab desktop that seatd and logind are both active, that systemd-oomd is active, that gamemode's user service is enabled, and that the image's security modules are `lockdown,capability,landlock,selinux,bpf,ima`. Claims marked ASSUMED are not checked. What is still open is in section 7: the coordinator's questions, and new questions for the owner that the answers raised.


Design for tasks T114 and T113. Read-only design, 2026-12-17/18. Not a decision: what is proposed here is for the OS coordinator, and the questions in section 7 are for the owner or the coordinator.

Marks: **CHECKED** (with where), **ASSUMED** (not checked; to check in the step named). "Image" means `os/elements/rouge/system.bst` at commit 3dd7a63 with freedesktop-sdk 26.08.6 (junction ref `c5c56baf`, matched by the local checkout `build/fdsdk-src`, `git describe` = `freedesktop-sdk-26.08.6`). "Units report" means the CI report `enabled-units-rouge-x86_64.txt` from run 50008435163 (under the gitignored `build/perf-review/`). Upstream pages marked "read 2026-12-18" were read at their latest published version, not at the version in the image.

The owner's words, quoted from the records: D84 "they can NEVER get stuck in an app"; D85 "A user can never be surprised of 'oh there were 10 apps starting at login and running in the background'"; D86 "A single app should never be able to crash or take over the DE. The DE itself always takes priority"; D87 "An app should never be able to silently listen without the user seeing it in some way"; D88 "We should never present dialogs like X port is already in use or Y file is in use and cant be deleted without also naming the responsible app." The owner's answers on how they are kept are quoted in section 7 (D173). No reasons beyond these are given here for the owner's decisions.

---

## 0. What is in the image today, for these five

| Piece | In the image? | Where checked |
| --- | --- | --- |
| systemd 261.5 (logind, user manager, oomd) | Yes | CHECKED `system.bst:47`; version `build/fdsdk-src/elements/include/systemd.yml:10` (`v261.5`); BPF framework on for x86_64/aarch64 `_private/systemd-base.bst:65-66,108` |
| systemd-oomd | Enabled, watches nothing (on branch base/memory: a user's `app.slice` only, as the protection until the memory guard exists, section 2.2.1) | CHECKED units report lines 8, 28, 47; T085 goal: "systemd-oomd runs but no group is set for it to watch" |
| zram, swap | None in use; zram built as a module (on branch base/memory: zram swap at start, sections 2.2.1 and 2.2.2) | CHECKED T085 goal (lab, 2026-12-17); `fdsdk-config.sh:2413-2419` |
| PSI (pressure stall information) | Built | CHECKED `fdsdk-config.sh:2465` |
| PipeWire 1.6.11, pipewire-pulse | Yes, user sockets enabled | CHECKED `system.bst:64` (`vm/config/pipewire.bst`); version `_private/pipewire-base.bst:155`; units report lines 73-74, 78-79 |
| WirePlumber 0.5.19 | Yes, wanted by pipewire.service | CHECKED `pipewire-daemon.bst:25`; `wireplumber.bst:33`; units report lines 76-77 |
| libcamera in PipeWire | Enabled; the LD_PRELOAD shim `pipewire-v4l2` disabled | CHECKED `_private/pipewire-base.bst:53-54`. The V4L2 SPA plugin itself: ASSUMED on (not disabled in the options) |
| Portal frontend 1.22.1 (Camera, Background, ScreenCast...) | Yes; no backend of ours yet | CHECKED `system.bst:57`; version `_private/xdg-desktop-portal-base.bst:64` |
| Flatpak 1.18.6, bubblewrap 0.13.1, xdg-dbus-proxy | Yes (our patched Flatpak on branch base/flatpak, T091) | CHECKED `system.bst:25`; `bubblewrap.bst:23`; T091 log 2026-12-18T00:15Z |
| rtkit (real-time priority on request) | Enabled | CHECKED units report line 25 |
| seatd | Not in the product image since 2026-12-18 (T140): logind only; the TEST image keeps libseat for its compositor, seatd not enabled | spec 24 section 12.10 |
| gamemode daemon | Not in the image since 2026-12-18 (T140); `libgamemode` stays (fdsdk `platform.bst`) | spec 24 section 12.10 |
| sudo | In the image | CHECKED `system.bst:46` |
| util-linux 2.42 with `lsfd`, `lslocks` | Yes, by the element's rules (orphans included) | CHECKED `components/util-linux.bst` (include-orphans, excludes only libs and vm-tools), `_private/util-linux-base.bst:181`; not checked in a file listing |
| `ss` (iproute2, sock_diag) | `ss` yes; but our kernel answered a `NETLINK_SOCK_DIAG` request for TCP over IPv4 with ENOENT (no `inet_diag`/`tcp_diag` handler), so `rouge-who` reads `/proc/net/{tcp,udp}[6]` instead when that happens | CHECKED `system.bst:32`; the ENOENT in the VM, base run 50267516791 (T113); kernel options not read |
| `fuser`/`lsof` (psmisc, lsof) | No element in freedesktop-sdk | CHECKED `ls elements/components` (no psmisc, no lsof) |
| fanotify, BPF LSM, sched_ext | Built in the kernel config | CHECKED `fdsdk-config.sh:1642-1643, 2384-2385`. `bpf` is in the active LSM list on the lab desktop (the coordinator's check, status line above) |
| snd-aloop, snd-dummy, uhid (for tests) | Modules | CHECKED `fdsdk-config.sh:1037, 1056, 1334` |
| A desktop session (compositor, shell) | No | CHECKED task brief; spec 02 |

---

## 1. The central piece: "who is this?" and "who holds this?"

All five lean on one thing: turning a process into **a subject the user knows**. D85 needs it for the indicator, D86 to know what to pause and list, D87 to name who records, D88 to name who holds, D84 to know what is in front.

### 1.1 The rule: the cgroup names the subject

Every process the user can meet sits in a cgroup whose name says what it is. This is already true or cheap to make true:

| Process | Its cgroup | Subject | Status |
| --- | --- | --- | --- |
| A Flatpak app and its helpers | `.../user@UID.service/app.slice/app-flatpak-<appid>-<n>.scope` | app `<appid>` | CHECKED in the VM (T113, test W1, base run 50276200520): every process of `flatpak run` (the bwraps, `xdg-dbus-proxy`, the app) sits in `app.slice/app-flatpak-<appid>-<n>.scope`, with `<n>` a number, not the PID; `/proc/<pid>/root/.flatpak-info` of the app's process starts `[Application]` `name=<appid>`. That the portal frontend reads the same file: not fetched |
| Our own host apps (settings, file manager) | `app-<appid>-<random>.scope` or `app-<appid>@<random>.service` | app | CHECKED upstream naming, systemd.io "Desktop Environments", fetched 2026-12-17: "the app ID can be reliably parsed out of the app's cgroup" |
| Compositor, shell, portals, PipeWire, the user bus | `.../user@UID.service/session.slice/<unit>` | the desktop (or a named part of it) | Proposed; `session.slice` is "only processes essential to run the user's graphical session" (CHECKED systemd.io, same page) |
| An agent's or a developer's environment | envd's slice per environment under the user's slice | environment, named by envd | CHECKED spec 05 line 158 ("Each environment is a systemd slice ... under its user's slice"); the name is envd's to give |
| A system service | `system.slice/<unit>.service` | system service, named by its unit | Proposed |
| Another user's process | `user-<otheruid>.slice/...` | "another person on this computer" | Proposed |
| Kernel threads, `init.scope` | root cgroup / `init.scope` | the system itself | Proposed |

Why the cgroup and not the process name: a process cannot leave its cgroup without the service manager's help, and sandboxed apps cannot reach the service manager (Flatpak filters the session bus; CHECKED spec 03 line 55). Host-side user processes are all ours, because there is no host terminal (CHECKED vision pillar 6, `00-vision.md:16`). So the name is trustworthy enough. Flatpak Next plans the same thing upstream as a `systemd-appd` service (CHECKED spec 03 line 96, itself marking its status unverified); our interface should be easy to put on top of it later.

### 1.2 The interface: one small service for the system, `rouge-who`

Status of this section (OS coordinator, T113, 2026-12-18): **built and reviewed on its branch (`base/who`), parked: not merged into the image, to be reworked as a library, probably in the desktop layer.** The owner did not ask for a service: D88 is a principle for the system's own dialogs ("I don't think I said we needed a whole dedicated service for that. This was more of a guiding principles for OS dialogs (like deleting a file in the files app)"). A privileged service that any local process can reach is more than that principle needs. Most of what is below (the walk of `/proc`, the cgroup rule, naming, Identify) works as a library that a system app runs with the user's own rights, about the user's own programs; the socket, the caller check, the capabilities and the budgets then fall away. The rework is not started. What follows records the service as built and tested on the branch.

A system service, socket-activated, running as root with only `CAP_SYS_PTRACE` and `CAP_DAC_READ_SEARCH` (needed to read other users' and services' `/proc/<pid>/fd`). Varlink on `/run/rouge/who.socket`, like the account service's userdb socket (spec 26 section 9). A Rust client crate is the library the system's own parts link; a small command `who-holds` wraps it for our services, tools and tests. Two calls:

```
Identify(pid | pidfd)                       -> Subject
Holders(target)                             -> [Holder]
   target = { path }                        # a file, a folder, a mount point, a disk
          | { port, protocol, address? }    # tcp/udp, v4/v6
          | { device }                      # /dev node or major:minor
          | { lock: path }                  # flock, POSIX or OFD lock on a file

Subject = {
  kind:  "app" | "environment" | "desktop" | "system" | "other-user" | "kernel" | "gone" | "unknown",
  id:    app id | environment id | unit name | null,
  name:  display name, in the caller's language,
  icon:  icon name or file, or null,
  detail: one plain line for "more information": unit, executable, PID(s)
}
Holder = { subject, how: "open" | "mapped" | "working folder" | "listening" | "connected"
                         | "lock (shared|exclusive)" | "mounted" | "inhibits sleep|shutdown"
                         | "unexamined",   # may hold it: could not be examined (section 1.2, Bounds)
           pids: [...] }   # pids only of the same user's processes; none for other users
```

How each target is answered, all with what Linux has:

- **File or folder:** walk `/proc/*/fd`, `cwd` and `root` (statx through the magic link, `AT_STATX_DONT_SYNC`), and `/proc/*/maps` for mapped files, match `(st_dev, st_ino)` (what `lsfd` does; CHECKED `lsfd` is in the image, above). As built (T113): `maps`, not `map_files`, because reading `map_files` needs `CAP_SYS_ADMIN`; `maps` shows the file system's device, which for a btrfs subvolume differs from `statx`'s, and a btrfs snapshot keeps the inode numbers, so a mapping with the target's inode on that device counts only if its path leads, in the host, to the target itself (CHECKED W10: a program mapping the snapshot's copy of a file is not named for the live file, and is for the copy). A folder also matches anything whose path is beneath it, on any file system, mapped files included (CHECKED W2, W10: a mapping on a tmpfs mounted beneath a plain folder), but a path counts only if it is the host's: the target's descriptor is on one of the host's mounts and its path, opened again beneath the host's root, is that same file, and the holder's descriptor is on a host mount or its path leads in the host to the same file (a sandbox's copy of a host folder does). A path from a mount namespace of the caller's own, or a holder's own mount over a host folder, counts for nothing; the answer is then by identity only (CHECKED W13). A mount point stands for the whole of its file system (anything on its device) only when it is a host mount, its path checked, that mounts the file system's root (`/` in mountinfo's root field) on the same device; a bind mount of a folder, the host's or a caller's own, is matched by path only (CHECKED W17: a caller's bind mount of its own folder on itself gets no holder; a host bind mount of `/var/tmp/wgb/sub` names the program working beneath it and not one working elsewhere on the same file system). Very long paths, as built (T113, third round): a line of `maps` or `mountinfo` is read as fields, each kept to 16 KiB and 64 bytes (a path of 4,096 bytes with every byte escaped) and cut beyond that, never an error and never held whole, so one user's process cannot fail anyone's answer. The device and inode come before the path and are always read. A cut mapped path is matched against a folder by its beginning (longer than any target's path) for a process in the host's namespace; in another namespace, and for the btrfs snapshot rule, a cut mapping is matched by device and inode only. A cut mount point or root is never used as a path (a disk whose mount point is cut is Failed). A working folder, a root or a descriptor deeper than `readlink` can say (a page) is decided without its path where it can be, and otherwise said, never left out (T113, after the third outside review): on a mount of the host's whose mount point is beneath the target folder, it is beneath; on the target's own mount, a folder is walked up through its parents (`..`, which asks nothing of the file system) within that mount, at most 4,096 steps, each folder passed remembered for the rest of the call so that a tree is walked up once whatever number of descriptors point into it; on any other mount, it is not beneath. A file on the target's own mount, a folder where the walk could not be made, an entry not on a host mount but on the target's file system, a cut mapping in another namespace on the target's file system: whether it is beneath cannot be told, and the process is a holder with how `unexamined` ("may hold this"), unless it holds the target in another way. It is never a failure of the whole call and never absent. CHECKED W18: another user's file whose path is deeper than a page, in one process mapped (a line of `maps` of 18 KiB), in a second open, and its folder a third's working folder, with a fourth process holding a mount point whose line of `mountinfo` is 20 KiB in its own namespace: root's answer for the top folder names each in its one way, `mapped`, `unexamined` and `working folder`, and root's and the desktop's other answers are given as before. Files opened through the document portal show the portal as holder; the service then looks the path up in the document store and searches for fds on `/run/user/<uid>/doc/<id>/...` to find the real app (ASSUMED feasible; few cases, since apps reach `~/user` directly, D26).
- **Mount point or disk (eject):** the same walk under the mount, plus mounts held in other mount namespaces (`/proc/*/mountinfo`). The account service already does this at sign-out and names the holders (CHECKED spec 26 line 194, "they are named in each sign-out's log line and reply, `holders`"); `rouge-who` copies its approach (the parsed source field, never a substring; nothing opened in the other namespace) rather than sharing code. As built (T113), a copy that is a peer or a slave of the host mount's peer group (`shared:N`/`master:N`) is not a holder, since an unmount on the host takes it too: a Flatpak sandbox's copy is such a slave (CHECKED W5), and so are most system services' namespaces; a private copy is named `mounted` (CHECKED W5, `unshare --propagation private`). A disk or a partition (a block device) stands for itself, for a whole disk's partitions, and for every device built on any of them, transitively (sysfs's `holders`: device-mapper and md; a loop device made over a partition is not listed there and is not found); the answer is who has any of those nodes open, and who holds anything on a file system mounted from any of them, found in the host's mountinfo by its device number or, for btrfs only, which shows a number of its own, by its source when that is a node in `/dev`, looked up in `/dev` and never outside it (CHECKED W11: a FAT file system on a device-mapper device built on the second partition, by the device-mapper node, the partition's node and the whole disk's; a btrfs partition by its number; the whole disk both ways). Any part of that family that cannot be read (a device number, a folder of sysfs), or more than 4,096 devices, makes the answer Failed, not partial (unit test `a_family_that_cannot_be_read_is_an_error`). A multi-device btrfs is found only through the device its mountinfo names. A mount covered by another mount cannot be looked beneath: the answer is Failed, not partial.
- **Port:** `NETLINK_SOCK_DIAG` (`inet_diag`) gives the socket's inode and owner for a port (CHECKED `ss` uses it and is in the image), then the fd walk maps the inode to processes. As built (T113): our kernel answers `ENOENT` for these diagnostics, so the ports come from `/proc/net/{tcp,udp}[6]`, which say the same. An IPv4 socket never answers for an IPv6 address, and an IPv6 socket on `::` answers for an IPv4 address only if it is not `IPV6_V6ONLY`, which neither source shows: the walk takes a copy of that socket (`pidfd_getfd`) for one `getsockopt` (CHECKED W12: IPv4, IPv6-only and dual-stack listeners). Each protocol and family asked is read (the diagnostics, else `/proc/net`); one that cannot be read makes the answer Failed, never a list from the others; IPv6 is left out only when the kernel has none (no `/proc/sys/net/ipv6`), which is told apart from a read that failed (unit test `a_family_that_fails_fails_the_answer`). Flatpak apps that ask for `shared=network` share the host's network namespace (CHECKED spec 03 line 84; W3: a test app listening from its sandbox is named), so their sockets are visible; an app without it has a network namespace of its own, whose sockets this does not see. A rootless container's published port is held on the host by its `pasta` process (ASSUMED); its cgroup or envd maps it to the environment.
- **Device:** the fd walk by `st_rdev`. For sound and camera devices held by PipeWire, the service asks the capture monitor (section 4.2) which client uses that device, so the answer is the app, not "PipeWire". A device an app opened itself (section 4.3) is found by the walk directly.
- **Lock:** `/proc/locks` gives PID and inode for POSIX and flock locks (what `lslocks` reads); OFD locks show PID -1 there, so the fd walk finds the holder (CHECKED W4: `OFDLCK ADVISORY READ -1`). As built (T113), every lock is found by the walk, from the `lock:` lines of each matching descriptor's `/proc/<pid>/fdinfo`, not from `/proc/locks`: that file leaves out a flock whose taker has ended (`flock(1)` locking a descriptor it was handed shows PID 0 there; seen in a Fedora machine). The fdinfo's own `ino:` and `mnt_id:` and each lock's inode must be those `statx` saw through the same descriptor, so a descriptor reused in between counts for nothing.
- **Sleep and shutdown blockers:** logind's inhibitor list carries a PID with a "who" string the caller wrote (CHECKED W8, `ListInhibitors` through `busctl`, `a(ssssuu)`: what, who, why, mode, uid, PID): the service names the subject from the PID, not from that string. As built (T113): logind gives a PID, not a handle, so the service holds it by a pidfd and checks the observation again while it is held: the process must hold one of logind's inhibitor FIFOs (`/run/systemd/inhibit/<n>.ref`) open. A PID that has ended, or whose process holds none (the inhibitor lives on in another process that was given the descriptor, or the PID was reused), is answered as a holder of kind `unknown`, "A program that could not be identified", with no PID: never as nothing, never as the process that has the PID now. A list from logind that is not in its form is Failed, never empty (unit test).

**Who may ask (D173, O6: the service is for the system).** The owner: "Not more than linux allows today. What I had in mind was more that the system should know so that it can provide this info in system errors/dialogs." So:

| Caller | Allowed? | What it gets |
| --- | --- | --- |
| The desktop: processes in the caller's own `session.slice` (compositor, shell, our portal backends) | Yes | Full answers about the same user's processes; system services by name; another user's processes only as "another person on this computer" |
| Our own system apps (the Files app among them, named in D173), as listed by the build (the same list as D85's exemption, section 3.1) | Yes | The same as the desktop |
| System services (logs, the account service) | Yes | Full answers; they write the subject's `name` and `id` into their log line |
| A sandboxed app, whatever its permissions | No | Nothing. No interface tells an app about other apps. It keeps what Linux gives it today: the error code, and inside its sandbox a view of its own processes only (CHECKED spec 03 line 55, "no view of host processes") |
| Environments (the terminal's command line, agents) | Open | Coordinator question C4 |

How the caller is checked, on each connection: the service reads the peer's credentials from the socket (`SO_PEERCRED`: uid and PID; `SO_PEERPIDFD` to hold the process while checking, CHECKED in the VM: kernel 7.3.8 gives one, W9's unit record) and the peer's cgroup from `/proc/<pid>/cgroup`, and applies the rule of section 1.1. As built (T113, after an outside security review), it fails closed: no `SO_PEERPIDFD`, no answer (the PID is never looked up again); the cgroup decides first, and nothing at a caller's root is opened (a caller that is not root and whose root is not the host's root folder is refused, CHECKED W14 with a `.flatpak-info` that is a FIFO, a link or a device node). Root (uid 0) is the system service: full answers, and the only caller that may name a path string or a device by number. `machine.slice` (virtual machines, containers), its own processes included, is refused, root included (CHECKED W14). A unit in `system.slice` that does not run as root gets what the desktop gets, not what root gets: descriptors only (no path string, no device by number), and the desktop's class of answers for its own user ID (full answers about its own user ID's processes, system services by name, everyone else as "another person"). SETTLED by the OS coordinator (T113, 2026-12-18), for least privilege: none of the eight such units in the image today needs more (CHECKED W14: a unit running as nobody may pass a descriptor and may not name a path). A process of a user other than root in `init.scope` is refused. The system units that run as a user other than root today (CHECKED W16, run 50300403769): `avahi-daemon` (avahi), `dbus` (messagebus), `polkit` (polkitd), `rtkit-daemon` (rtkit), `systemd-networkd`, `systemd-oomd`, `systemd-resolved`, `systemd-timesyncd` (each its own user), and `rouge-who` itself; none of ours asks the service today. A caller in the same user's `session.slice` is the desktop. A caller in an app scope is accepted only if the scope is a host app's (`app-<id>-...`, never `app-flatpak-...`) and the id is on the image's list of system apps; only host processes can make such a scope, and every host user process is ours (section 1.1). Everything else is refused. Belt and braces: the socket is not mounted into any sandbox (CHECKED W6: an app whose manifest asks for `/run/rouge` finds no `/run/rouge` in its sandbox; the system's global override resets every filesystem grant).

**As built (T113, steps 2 and 3 of section 8; branch base/who).** Crate `os/who`, element `rouge/who.bst`, which runs the crate's unit tests in every build, in BuildStream's sandbox (`os/who/test-count`: a test or a part of one that the sandbox cannot run prints "skipped: needs ..." and is counted, and the build fails if a test fails or if fewer than 27 ran; on 2026-12-18 all 27 ran there, one part skipped for want of sysfs): `rouge-who.socket` (enabled by preset) starts `/usr/libexec/rouge/rouge-who` as a user of its own, `rouge-who` (from `sysusers.d`), with only the two capabilities above as ambient capabilities (CHECKED W16: its effective, permitted, bounding and ambient sets are those two), `ProtectSystem=strict`, `ProtectHome=read-only`, `DevicePolicy=closed`, `MemoryHigh=192M` under `MemoryMax=256M`, and a system-call filter against `ptrace`, `process_vm_readv`, `process_vm_writev`, `kcmp`, `open_by_handle_at`, `name_to_handle_at`, `userfaultfd`, `io_uring_*`, `process_madvise` and `process_mrelease`, and ends after a minute idle; a program it starts (`busctl`) gets none of its capabilities (the ambient set is cleared before it starts); those settings give it a mount namespace of its own (CHECKED W16: its namespace is not PID 1's and the test mount has another ID in it), which it never uses for an answer: a caller's path string is resolved beneath `/proc/1/root`, a caller's descriptor carries the caller's mount, whose ID is looked up in PID 1's mountinfo (mount IDs are unique across namespaces), and processes are looked at through `/proc`; `who-holds` is the command; the Rust client is `rouge_who::client`. Varlink interface `io.rouge.Who`, NUL-terminated JSON, descriptors passed as `SCM_RIGHTS` and named by index:

```
Identify(pid: ?int, pidfd: ?int) -> (subject: Subject)
Holders(target: Target) -> (holders: []Holder)
Target  (path | pathFd | lock | lockFd | device ("MAJ:MIN" or a path) | deviceFd, block: ?bool
         | port, protocol: ?"tcp"|"udp", address: ?string | inhibitor: "sleep"|"shutdown"|"idle"|"handle-*")
Subject (kind: string, id: ?string, name: string, icon: ?string, detail: string)
Holder  (subject: Subject, how: string, pids: []int)
errors: NotAllowed(reason), BadTarget(reason), Failed(reason)
```

`kind` is one of the eight above; `how` is `open`, `mapped`, `working folder`, `root folder`, `listening`, `connected`, `lock (shared)`, `lock (exclusive)`, `mounted`, `unexamined` (below), `inhibits <what>` or `delays <what>`. Names are English, with the id; a message id would replace the fixed names the service makes up (localization, kit's proposal sections 9.3 and 9.4). A path is opened by the client, as the caller sees it and with its rights (`O_PATH`), and passed as a descriptor; only root may name a path string, which is resolved beneath `/proc/1/root` one name at a time, with no link followed and never into a file system that is not local (below; such a path is Failed at once, CHECKED W19), and opened `O_PATH`.

**File systems that are not local (as built, T113, third round).** The service, with its capabilities, never looks a name up in a folder on a file system that is not local, on the host or under a process's root: FUSE, network file systems (SMB, NFS), the automounter. Users' SMB shares will be mounted on this OS, and "who holds this share" must be answered when the server is slow or gone. Every lookup it makes (a path root names, a caller's path checked in the host, a holder's path checked in the host, a disk's mount point, `/dev` for a btrfs source, a user's desktop file) goes one name at a time from the host's root, and before it looks into a folder it finds that folder's mount (by the mount ID of the descriptor it holds) in PID 1's mountinfo, read at the start of the call, and requires its type to be on a list of local file systems (`tmpfs`, `btrfs`, `ext4`, `xfs`, `vfat`, `erofs`, `overlay`, `proc`, `sysfs`, ... in `sys::LOCAL_FS`); a mount missing from that table counts as not local. Where the way crosses one that is not, the answer for that item is by identity (device and inode, from `statx` with `AT_STATX_DONT_SYNC`, which a FUSE or network file system answers from its cache), or Failed ("could not look"), never a blocked thread. Crossing onto a mount at the last name asks nothing of its file system, so a share's mount point itself is answered by path and by its device. Reading `/proc` (`readlink`, `maps`, `mountinfo`, `fdinfo`) asks nothing of any file system. The file system type of a sandbox's root and of its `.flatpak-info` is found by the device `statx` gives for the descriptor the service holds (a held descriptor keeps its file system, so its device names it and no other), never by a mount ID looked up again (IDs are reused) and never by `fstatfs`, which asks a FUSE daemon (when it allows other users) or a network server. The one gap: the mount table is read once per call, and a local mount unmounted by its owner (root) during the call, its ID then given to a new FUSE mount, would be taken as local; an unprivileged user can unmount only its own FUSE mounts, which are never on the list. Unprivileged FUSE is in the image: `fuse3` comes with Flatpak and the document portal, and `/usr/bin/fusermount3` is set-user-ID root (CHECKED W19's record, run 50341572941: `-rwsr-xr-x root`), so any user can mount a FUSE file system on a folder of their own; `/etc/fuse.conf` leaves `user_allow_other` commented out, so such a mount answers no other user, the service included (the kernel refuses the service's requests there rather than sending them). CHECKED W19: a FUSE file system (its server written in the test, `allow_other`) whose server is stopped: the mount point and the folder holding it are answered with their holders, a path beneath it named by root is refused at once, each within 15 s. The image's list of system apps is `/usr/lib/rouge/system-apps` (one id a line, `#` for a comment), installed empty with a comment; only a host app whose launcher is none or ours may be on it.

Bounds, as built (T113). Each call has one deadline, 10 s, made when the call is read and passed to everything it does: both methods, every collector (the walk of `/proc`, the host's mounts, the sockets, sysfs, logind's list), the naming, and the programs and sockets it waits on (`busctl` gets at most 5 s and never more than is left; the netlink socket's receive timeout is what is left); none makes a deadline of its own. It is checked once more before an answer is given, so an answer found too late is Failed too (unit tests: the deadline passing at every point of a call in turn gives `TimedOut` or the whole answer, never part of it; an Identify whose answer was found after the deadline is Failed). Past it the answer is Failed ("could not tell who holds it"), never an empty answer, and so is any look that could not be completed: a `/proc` entry that could not be read while its process still ran, a namespace whose mounts could not be read, a line of `maps`, `mountinfo` or logind's list that is not in its form (a valid record that holds nothing, such as an anonymous mapping, is told apart from one that could not be read), a protocol or family of sockets, a part of a disk's family. The client reads replies strictly and `who-holds` exits non-zero saying it could not tell (CHECKED W15). A process is `gone` only when its pidfd says it has ended; a look at it that failed while it ran is Failed; one that is there but cannot be put in a place is `unknown` (unit test `gone_only_when_it_has_ended`). Root is told what failed; anyone else only whether it was the time or a look that could not be made (no process number, mount point or path of the system's), and the whole reason goes to the journal at most once a second. Each process is held by a pidfd from before its entries are read until it is named; one that ended meanwhile is left out or named `gone`, never confused with a process that reused its PID. Every read of `/proc` is a stream (descriptors one by one; `maps`, `mountinfo`, `fdinfo` and `/proc/net` a line at a time, `maps` and `mountinfo` as fields cut at 16 KiB, above), duplicates are found with sets, and the walk stops at a process's first matching mapping (CHECKED W15: a process with 150,000 descriptors and 30,000 mappings is named `open` for its file within 5 s, and for another file `unexamined` (its budget, below) within 5 s, the service's memory peak under 192 MiB). **What a look costs is charged to the process looked at** (OS coordinator, T113, after three outside readings in a row found work chosen by one user's process, done for every caller, until the whole call failed). Each process examined has a budget of 200,000 steps, and all of one user's processes together 400,000 in each call; a step is about one system call the service makes for that process's entries (a descriptor 2, a line of `maps` 1, a name looked up in the host 2, a folder walked up 4). Measured on the CI's virtual machine (run 50341572941): 330,000 steps took 1.3 s, about 4 µs a step, so a process costs any call at most about 0.8 s and one user's processes about 1.6 s, out of the call's 10 s; a desktop program costs about 10,000. A process that goes over its budget, or its user's, is not a reason to fail the call: it is a holder with how `unexamined` ("could not be examined within its budget; may hold this"), named like any other holder for the caller's class (another user's as "another person", with no PID), and the rest of the answer stands. The call's deadline stays as the last resort, out of one unprivileged user's reach (CHECKED W20: the second user keeps a folder too deep to name open 3,000 times, maps 3,000 files in a namespace of its own at paths that mirror the host's, and runs three processes with 120,000 descriptors each; root and the first user's desktop, asking at the same time about folders of their own, each get their holder within 5 s, with the three heavy processes `unexamined` and the other two not named; W15: a process with 150,000 descriptors and 30,000 mappings is `open` for its file and `unexamined` for another). Lookups in the host made during a call are remembered for the rest of it: each path once, and each prefix that leads nowhere once for every path beneath it. And a path that came from a process is looked up in the host only when the host's mount that covers that path, decided from the host's mount table alone, has the device of the entry being matched (for btrfs, whose files show a subvolume's device, any device); otherwise it cannot be the same file, and nothing is looked up (unit tests `host_lookups_are_made_once_and_only_where_they_can_match`, `a_deep_entry_is_found_walked_once_or_unknown`, `a_process_over_its_budget_is_unexamined`). Known limit: within a file system that several users share and can bind into a namespace of their own, such as `/tmp`, one user can still make the service look up a path of its choosing, once a call, so whether that path exists can be told from the time an answer takes; any user can look in `/tmp` for itself. At most four walks run at once: one is kept for root, and one user may hold at most two, so that no user stops root's walks or takes every other user's (unit test `walks_keep_a_place_for_root_and_share_the_rest`). A caller is checked as it connects, before it counts against anyone: a refused caller is sent one NotAllowed and closed at once (CHECKED W15: eight refused connections held open do not keep the same user's desktop out); a checked caller has 8 connections a user (root 16, 32 in all), each closed after 30 s without a call or 5 minutes in all; a refusal is logged at most once a second, and only a caller let in keeps the service from ending when idle. The list of system apps is read once. No program is started for a name: unit descriptions come from the unit files (cached for the life of the service, those under `/run` read each time); `busctl` (logind's inhibitors) is started by its absolute path, with what is left of the call's time (at most 5 s), 1 MiB of output and none of the service's capabilities. A user's desktop file is read from `/home/<user>/config`, reached on local file systems only and itself local, without crossing onto another file system, only if that user owns it; `.flatpak-info` at a holder's root is opened `O_PATH`, checked (a regular file of at most 64 KiB, the user's, on a tmpfs, the root on `tmpfs`, `btrfs`, `ext4`, `xfs`, `erofs`, `squashfs` or `ramfs`, each type found by the held descriptor's device) and only then read, and only a valid app id is kept from it; one that fails the checks makes the holder `unknown`. Not built: the document-portal lookup, PipeWire's clients for a device (a marked place in the walk, for step 6), `/proc/swaps`, other network namespaces.

**How an app's error still ends in a message that names the holder.** An app that is refused (`EBUSY`, `EADDRINUSE`, `EAGAIN` on a lock) cannot be told who holds the thing. Proposed: the app framework's standard error dialog (T111) does not draw that message itself. It hands the target, as the app sees it (a path in its sandbox, a port), to a call in our portal backend, which runs in `session.slice`; the backend maps the path to the host's, asks `Holders`, and the shell draws the message, naming the holder. The app gets back only that the message was shown and the user's choice (try again, cancel), never the holder. Nothing the app learns is new: it already knew from the error that something holds the thing. D173 notes that "the framework's error dialogs must allow for" this. Apps not built on our framework show their own messages, which the desktop cannot rewrite (below).

**When there is no app to name (Q203).** The service never returns just "busy". Plain names for system parts are decided (D173, O7); the wording below is proposed:

| kind | What the message says |
| --- | --- |
| `desktop` | "The desktop is using it" plus the part ("the sound service", "the file manager's preview") |
| `system` | "A system service is using it: Printing (cups)". Names come from a small table shipped in the image for every unit we ship (we ship all units: no package manager), falling back to the unit's `Description=` |
| `environment` | "The development environment 'web' is using it" / "Agent 'Refactor' is using it" (envd's name) |
| `other-user` | "Another person signed in on this computer is using it" |
| `kernel` | What the kernel uses it for: "the system is using this disk for swap", "it is mounted as ..." |
| `gone` | "It was in use a moment ago and is free now: try again" |
| `unknown` | "Could not find what is using it" plus `detail` (executable and PID), never empty |

The technical detail sits behind "more information" (D173, O7).

**What it deliberately does not do:** no notification stream (the indicators read their own sources, sections 3 and 4, and call `Identify` to name); no killing or freezing (the shell, the memory guard and systemd do that); no history; no reading of application-level lock files (`.~lock.*#`, browser profile locks), which are the app's own business; no network-namespace walking beyond the host's and envd's answer; no caching of answers (each call walks `/proc` at that moment; CHECKED W9 in a 4-processor x86_64 VM on a hosted runner, about 250 processes and 1,900 descriptors: the service's own time per Holders call 3 to 16 ms, median 8 and 12 ms in two runs of 61 calls (base runs 50276200520 and 50283952890); 6 to 20 ms as `who-holds` sees it, starting the command included; the service uses about 5 MB. After the review round, with a pidfd per process, the host's mounts read for each call and paths checked in the host, median 20 ms and at most 26 ms over 61 calls, 60 of 60 answers checked (run 50300403769); a process with 150,000 descriptors and 30,000 mappings costs about 1.6 s, and the kernel's /proc entries for those descriptors, charged to the service, brought its memory peak to 150 MB of its 256 MB. After the third round (one deadline per call, lookups a name at a time, lines as fields; run 50341572941): median 16 ms and at most 35 ms over 61 calls; the 150,000-descriptor process costs 1.3 s for a call about its file and 1.1 s for a call about another file, and the service's memory peak was 132 MB, under its `MemoryHigh` of 192 MiB).

**What it cannot fix:** a third-party program's own message ("Address already in use" from a tool in a container, a GTK app's dialog). The desktop cannot rewrite those (CHECKED as the desktop coordinator's reading in D88). What we can do: every message the system and our framework show goes through `Holders`; our command-line tools add the line; our services log it.

Note on Linux semantics, for the Q203 list of cases: deleting or renaming an open file **succeeds** on Linux, so "file in use, can't delete" mostly does not arise. The real cases are: eject or unmount (`EBUSY`), a port (`EADDRINUSE`), an exclusive device (`EBUSY`), a file lock (`EAGAIN`), a document an app marks as open elsewhere, and sleep or shutdown held by an inhibitor. (ASSUMED from POSIX and kernel behaviour; uncontroversial.)

---

## 2. The session layout (D86, and the base for D85)

### 2.1 Layout

Proposed, all from systemd's standard slices (CHECKED upstream unit files fetched 2026-12-17: `session.slice` has `CPUWeight=100`, `background.slice` `CPUWeight=30`):

```
user.slice
 └ user-UID.slice                         MemoryMin= (carries the session's reserve down, 2.2)
    ├ user@UID.service  (user manager)     Delegate= + io; OOMScoreAdjust lower (system drop-in)
    │  ├ session.slice                     CPUWeight=1000, IOWeight=1000, MemoryMin=<measured>, never paused or ended
    │  │   compositor.service, shell.service, portal frontend + our backends,
    │  │   pipewire, wireplumber, the user bus, capture monitor, memory guard
    │  ├ app.slice                         CPUWeight=100; paused as a whole by the memory guard (2.2)
    │  │   app-flatpak-<id>-<n>.scope      one per app instance; memory.oom.group=1
    │  └ background.slice                  CPUWeight=30 (our deferred jobs: indexing, thumbnails)
    └ envd's environments (agents, dev)    CPUWeight below app.slice, MemoryHigh/Max, TasksMax
                                           (spec 05 line 158); under memory pressure: open (2.2)
```

- The compositor and shell are user services in `session.slice`, with `Restart=on-failure` and a watchdog (section 5). This is what the desktop side needs first (step 1 of section 8).
- The compositor asks rtkit for real-time priority on its input and display thread (rtkit CHECKED enabled; that mutter does this: ASSUMED). A user service cannot be given capabilities, so rtkit is the route.
- `memory.min` protects only if every ancestor also carries protection, so `user-UID.slice` and `user@UID.service` get it by system drop-ins (ASSUMED from the cgroup v2 documentation).
- The user manager delegates `pids memory cpu` by default, not `io` (ASSUMED from `user@.service` upstream; check). `IOWeight` in user units needs `io` added.
- **CHECKED in a VM (T085, 2026-12-18):** `user@.service` has `Delegate=pids memory cpu`, `TasksMax=infinity`, `OOMScoreAdjust=100`; `user-UID.slice` gets `TasksMax` 33% of the kernel's limit (10350 in a 4 GiB VM); cgroup2 is mounted with `memory_recursiveprot`; the user manager's standard slices exist (`session.slice` `CPUWeight=100`, `app.slice` 100, `background.slice` 30); no oomd drop-in ships in freedesktop-sdk; on aarch64 the active LSMs are `lockdown,capability,landlock,bpf,ima`.
- `IOWeight` only works with the BFQ scheduler or the `io.cost` controller; NVMe usually runs `none`, where weights do nothing (ASSUMED). So I/O priority needs either BFQ or `io.cost` set up: measure first (C6).

### 2.2 When memory runs out (D173, O3; ties to T085 and T086)

The owner's answer: "We pause apps and open a dialog to ask the user what to kill, like on macOS." So in the normal path no part of the system chooses an app and ends it by itself: apps are paused and the user chooses. Proposed order:

1. **zram absorbs** (T085: a zram device, `zswap` off, swappiness chosen from measurement). Disk swap behind it later (T086, D165). systemd-oomd's own manual: swap is "highly recommended"; without it "the system can livelock sooner" (CHECKED man page fetched 2026-12-17).
2. **A memory guard pauses the apps** when memory is about to run out (below).
3. **The desktop asks the user** what to quit, in a dialog drawn by the shell, from memory set aside for it.
4. **The kernel's OOM killer stays underneath** as the last resort, for the case where the guard acts too late or not at all. The session's processes get a lower `oom_score_adj` than apps: a system drop-in lowers `user@.service`'s value, and the launcher raises each app's (raising is allowed to a user; lowering is not; ASSUMED from kernel rules). When the kernel ends an app, the shell says so after the fact: the scope's result is `oom-kill`, and the user manager's journal tells the kernel's kill from oomd's (CHECKED in a VM by T085, recorded on branch base/memory, not yet on main).

**Why not systemd-oomd.** oomd's only action is to choose a cgroup and "send `SIGKILL` to all processes in it"; it has no pause and no hook before a kill, and its dry-run mode only logs (CHECKED `systemd-oomd.service(8)`, read 2026-12-18). `ManagedOOMSwap=` and `ManagedOOMMemoryPressure=` take only `auto` or `kill` (CHECKED `systemd.resource-control(5)`, read 2026-12-18). So oomd cannot be the normal path under D173. What becomes of the oomd settings T085 has built on branch base/memory (`ManagedOOMSwap=kill` and `ManagedOOMMemoryPressure=kill` at 30% for 10 s on `app.slice`) is coordinator question C9.

**What detects the pressure.** Proposed: a small user service of ours in `session.slice`, the memory guard, watching the same two signals oomd uses, at limits set to act before oomd's or the kernel's would:

- Pressure stall information (PSI) triggers on `app.slice`'s `memory.pressure`, on each environment's slice, and on `/proc/pressure/memory`. A trigger is a line `some|full <stall µs> <window µs>` written to the file, then `poll()` waits for `POLLPRI`; windows from 500 ms to 10 s; an unprivileged process may create one only with a window that is a multiple of 2 s; per-cgroup files work the same as the system-wide ones (CHECKED kernel `accounting/psi`, read 2026-12-18). That the user's delegated `memory.pressure` files can be opened for writing by the user's own service: ASSUMED.
- Memory and swap in use, read at each trigger and on a slow timer, the counterpart of oomd's swap rule. Starting values from T085's measurements (oomd's swap rule at 90% of memory and swap ended a runaway app 18 to 42 s in; a pressure rule of 30% for 10 s on `app.slice` told thrashing from healthy overcommit, with a thin margin; T085 log): the guard must act earlier than both, to be tuned by measurement.

A user service, not a system one, because the apps, the freezer controls it uses and the dialog all belong to the user's session. With two people signed in, which user's apps are paused under pressure that is global is open (C12).

**How apps are paused.** The cgroup freezer: writing `1` to `cgroup.freeze` freezes a cgroup and all its descendants, and `cgroup.events` reports `frozen 1` (CHECKED kernel `admin-guide/cgroup-v2`, read 2026-12-18). Proposed through the user manager rather than the file, so the manager knows the state: `systemctl --user freeze` uses the cgroup freezer, needs the unified hierarchy, exists since systemd 246, and the manager thaws a unit before running a job on it, such as a stop (CHECKED `systemctl(1)`, read 2026-12-18). Whether the manager accepts freeze on a slice, or the guard must freeze each app scope: ASSUMED either works, check. What is paused: every app scope in `app.slice`, apps with only a status icon and our own system apps included. Not paused: `session.slice` (the desktop, the portals, PipeWire, the guard), system services. Environments: open, below.

What pausing does: a paused app stops allocating and stops pulling its pages back in, so the pressure that comes from apps stops. It frees no memory by itself; its pages become cold, and reclaim can move them to zram, which leaves room for the desktop (ASSUMED; measure with T085's workload). A paused app can still be ended: "Processes in the frozen cgroup can be killed by a fatal signal" (CHECKED cgroup-v2). Consequences to state plainly: sound or a call in progress in an app stops while the dialog is up; the compositor must go on drawing a paused app's last frame without waiting on it (kit, T109, which already requires that the compositor never block on an app).

**Memory set aside for the desktop and the dialog.** `MemoryMin=` on `session.slice` and on every ancestor (`user@UID.service`, `user-UID.slice`): within it, a cgroup's memory "won't be reclaimed under any conditions"; `memory.low` is weaker and may still be reclaimed (CHECKED cgroup-v2); "for a protection to be effective, it is generally required to set a corresponding allocation on all ancestors" (CHECKED `systemd.resource-control(5)`). Size: the desktop's working set with the dialog drawn, measured once there is a desktop (T085 left it unset on branch base/memory for that reason). The reserve keeps the desktop's own pages; the dialog's new allocations still need free memory, which comes from reclaiming paused apps into zram. If zram is also full, only the kernel's OOM killer is left. So the guard's limit on swap in use is the lever that matters: it must act while zram still has room (ASSUMED; measure).

**What the dialog needs from the base system.** An interface of the guard on the user bus, read by the shell (the dialog is kit's to build, with T109 or a task of its own):

- An event "memory is short, apps are paused", with the list: each subject (`Identify`), its memory (the scope's `memory.current` plus `memory.swap.current`, ASSUMED file names), and whether it has a window or a status icon (section 3.1's view).
- `End(subject)`: stop the subject's scopes through the user manager (thawed first by the manager, CHECKED above), or `cgroup.kill`; then wait until the memory is returned.
- `Resume()`: thaw the rest once pressure has fallen below a lower limit than the one that paused them (proposed, so that the machine does not pause again at once). If pressure comes back, the guard pauses again and the dialog asks again.
- The guard logs each pause, each choice and each end, with the subject's name.

**Things with no window (agents, development environments).** The owner's answer does not single them out (D173); it is open, new for the owner (N1, section 7). Note that spec 05 line 161 says today "systemd-oomd kills agent environments before any session", written before D173.

**When the user does not answer.** Open, new for the owner (N2, section 7): the dialog may be up while no one is at the computer, or the screen locked.

### 2.2.1 What is built (T085, on `main` since 2026-12-18)

Element `rouge/memory.bst`, every number a named setting with its source in the file. Under D173 the oomd settings below are the protection for now, until the memory guard and the dialog of 2.2 exist, and the backstop behind the guard afterwards (C9); they are not the intended normal path.

- `session.slice` (user drop-in `session.slice.d/50-rouge.conf`): `CPUWeight=1000`. No `ManagedOOM*` setting on it or on any ancestor, so systemd-oomd can never choose it. `MemoryLow`/`MemoryMin` left off: the value must be the desktop's measured working set; the stand-in kept answering without it (2.2.2). `IOWeight` left off (no `io` delegation, C6).
- `app.slice` (`app.slice.d/50-rouge.conf`): `CPUWeight=100`, `ManagedOOMSwap=kill`, `ManagedOOMMemoryPressure=kill` at 30% for 10 s (2.2.2), `TasksMax=25%` of the system's tasks, so the session keeps room under the user's 33%.
- Each app's scope (`app-.scope.d/50-rouge.conf`, which applies to every `app-*.scope`): `TasksMax=4096` (chosen, not measured).
- `background.slice`: upstream as it is (`CPUWeight=30`); not watched by oomd.
- Not built: `OOMScoreAdjust` per app (whether a scope takes it was not checked), the protection chain on `user.slice`, `user-UID.slice` and `user@.service`, environments' slices (envd, spec 05).

**For the desktop side:** install the compositor, the shell, and the desktop's own helpers as **user services with `Slice=session.slice`** (a user unit's default slice is `app.slice`, which oomd may end); launch every app in its **own scope `app-<launcher>-<app id>-<n>.scope` in `app.slice`** (Flatpak already does), never in `session.slice`; put deferred work in `background.slice`.

**How a shell learns that an app was ended for memory (CHECKED in the VM):** the scope's `Result` becomes `oom-kill` (also after a kernel OOM kill, so the result alone does not say who); systemd-oomd's journal says `Marked <cgroup> for killing due to ...` with the reason (memory pressure, or memory and swap above 90%); the user's manager logs for the unit `app-….scope: systemd-oomd killed N process(es) in this unit.` After a kernel OOM kill the manager logs a different line and the kernel logs `Out of memory: Killed process`. So a shell watching the user manager over D-Bus sees the unit fail with `oom-kill`, and reads the manager's journal entry for that unit (`USER_UNIT=`) to tell oomd from the kernel.

### 2.2.2 Measured (T085, 2026-12-18)

All in a 4 GiB, 4-processor aarch64 VM under HVF on an Apple Silicon Mac, from the TEST image of main (run 50163240781), with the settings applied by hand as the element applies them. Workload (`rouge-test-memload`): apps as scopes in a signed-in user's `app.slice`, each filling memory at 150 MiB/s with a chosen mix per page (30% the system's own libraries and programs, 25% text, 20% zero pages, 10% sparse small integers, 15% random bytes), then reading the same 20% of its pages every second plus 1% at random. A stand-in for the desktop in `session.slice` holds 200 MiB and reads all of it every 50 ms, recording how late each wake finishes. Stall from `/proc/pressure/memory` and from `app.slice`'s own `memory.pressure`. One run per setting: differences of a few seconds are within noise.

| Setting (zram size, swappiness, page-cluster) | Three apps of 1.7 GiB (1.3 times memory), 150 s | Stand-in worst | Apps' reads of their working set |
| --- | --- | --- | --- |
| 50%, 100, 0 | swap full; oomd's swap rule ends one app at 18 s | 48 ms | - |
| 100%, 100, 0 | all run; 16 s of full stall | 90 ms | 35-64 ms |
| 150%, 100, 0 | all run; 11 s | 96 ms | 41-79 ms |
| 100%, 60, 0 | all run; 20 s | 150 ms | 35-108 ms |
| 100%, 100, 3 | all run; 17 s | 28 ms | 38-80 ms |
| 100%, 60, 3 | swap full at 27 s (pages read ahead stay counted as swap); one app ended | 24 ms | - |

- **Compression:** 2.4:1 for this mix (2.0 to 2.2 when every page is touched); zstd level 1 gave 2.1:1 against 2.2:1 and the same stall. zstd is the only zram compressor our kernel builds. The ratio is a property of the chosen mix, not a measurement of real apps.
- **A runaway app** (two of 900 MiB, one filling without end): with no swap (today's image) the kernel's OOM killer ends it at 22 s and the stand-in's worst delay is 211 ms; with zram at 50%, 100% and 150% systemd-oomd's swap rule ends it at 27, 35 and 42 s (it had reached 2.3, 3.3 and 4.4 GiB), the stand-in's worst 17 to 35 ms, and the kernel's OOM killer never runs. In the test (M1) the hog's two processes were ended together at 26 s, the two other apps and the stand-in kept running.
- **Thrashing** (three apps reading a new random 20% every second: no working set): 100%/100/0 gives full stall 76% of the worst 10 s and apps' one-second passes take 1 to 4 s; the stand-in's worst 234 ms. `app.slice`'s own full pressure peaked at 32-37% (it counts only when all its tasks stall), against 14-21% with working sets that fit. So oomd's default (60%) and Fedora's user default (50% for 20 s) never act; **30% for 10 s** ended one app 47 s into the thrashing, and never acted in the runs with working sets that fit. The margin (21% against 32%) is thin: to be checked on hardware.
- **Processor:** eight busy loops in an app's scope on four processors; the stand-in (16 MiB) worst delay 8 ms with `session.slice` at `CPUWeight=1000`, 9 ms at 100. A light task wakes promptly either way under EEVDF; the weight matters for a busy compositor, which only the desktop can measure.
- **Fork bomb** in an app's scope: stops at 4096 tasks; the session still starts processes; the stand-in's worst 23 ms.
- **The branch's own aarch64 build** (base run 50203498523, booted unmodified under HVF): the zram device and settings as above; M1's steps: the hog's scope (two processes) ended by oomd's swap rule at 42 s, the other two apps and the stand-in kept running (worst 94 ms); fork bomb held at 4096, stand-in worst 121 ms. A PAM session with no terminal or display is classed `background` by logind; the test asks for class `user`, as a sign-in screen's session is.
- **Chosen:** zram 100% of memory (at most 16 GiB), zstd, priority 100, zswap off, swappiness 100, page-cluster 0; oomd on `app.slice` at 30%/10 s plus its swap rule (90%), as the protection until the memory guard exists and the backstop behind it later (2.2, C9). Sources: the kernel's `admin-guide/sysctl/vm` (read 2026-12-18: "values beyond 100 can be considered" for zram; "zero disables swap readahead"); zram-generator's example file (read 2026-12-18: default size min(ram / 2, 4096 MiB)); `oomd.conf(5)` and `systemd.resource-control(5)`, systemd 263 pages (read 2026-12-18); CachyOS's settings (section 1.5 of [24](24-performance.md)).
- **What a VM cannot tell:** the compression of real apps' memory (browsers, games, media) and so how much a given size holds; compression speed on the real processors (HVF on Apple Silicon is fast; an x86 laptop under load is not the same); how memory pressure feels with a compositor drawing frames (the stand-in only reads memory); effects of memory bandwidth, NUMA, huge pages and GPU drivers' memory (Nvidia's driver pins memory oomd cannot see); machines larger than 4 GiB, where the 16 GiB cap and the 30% limit were not exercised; and power: compressing costs processor time on battery (D119). The lab desktop is the next check.

### 2.3 What the base system cannot guarantee

- **GPU time.** There is no cross-driver GPU scheduler priority the base system can set. The compositor can ask for a high-priority context (`EGL_IMG_context_priority`, `VK_EXT_global_priority`), honoured by some Mesa drivers and with limits on preemption; Nvidia's support is unknown (all ASSUMED). A shader that hogs the GPU can make the compositor miss frames on some hardware. A GPU hang is recovered by the driver's reset, which usually ends the offending context; the compositor must survive losing its own context (kit's part). Measure per driver on the lab machine (Nvidia) and in VMs (C7).
- **A kernel hang, a firmware stall, a wedged display engine.** Out of reach; the crash-log setup restarts after a kernel stop (CHECKED `system.bst:72`, D157).
- **Root.** A process running as root can defeat any of this. Our image's root processes are our own services.
- **Two things in the image work against D86 today:** gamemode lets any app ask for changes to its own priority (CHECKED enabled; what its default configuration allows: ASSUMED renice off, ioprio on). And seatd runs beside logind (CHECKED), so two services could hand out the screen and input; one must be chosen (C1).

### 2.4 Q201: the ways an app could take over, and what holds (base system's share)

| Attack | Holds against it |
| --- | --- |
| Spins all cores | `cpu.weight` session 1000 vs apps 100; rtkit for the compositor's thread |
| Leaks memory / fork bomb | The memory guard pauses apps and the user chooses (2.2); `memory.min` on the session; the kernel's OOM killer underneath; `TasksMax` on app scopes (proposed: a `app.slice` drop-in) |
| Floods the disk | `io.cost` or BFQ weights (to set up, C6) |
| Hogs the GPU | Partly: context priority where the driver has it (2.3) |
| Grabs the keyboard, mouse or touchpad below the compositor (`EVIOCGRAB` on `/dev/input`) | No user process can open them, whatever its sandbox permissions: they carry no `uaccess` rule (section 5) |
| Grabs a game controller it was allowed | Possible: the compositor then gets nothing from that controller until the app ends (section 5) |
| Injects input (`/dev/uinput`) | Not reachable by a user process today (no `uaccess` rule); whether an app may be allowed it is N3. Injected input cannot stop the real keyboard reaching the compositor (section 5) |
| Takes a USB keyboard from its driver through raw USB | Not if the USB permission never covers input-class devices (section 5; ASSUMED) |
| Raises its own priority | gamemode (review, C5); rtkit's per-user limits (ASSUMED) |
| Stops the desktop from answering | The watchdog ends and restarts it after a deadline (section 5); the desktop is built not to stall (T109) |
| Wayland floods, frozen client, grabs | Compositor's part (kit, T109) |

---

## 3. D85: running in the background, and starting at sign-in

### 3.1 What the system can check

**Refined by the owner (2026-12-17, recorded in [D85](../decisions/D085-no-app-runs-in-the-background-unseen.md)):** "The 'nothing runs unseen' rule doesn't apply to our own system apps, especially the Files app, as its such a core part of the DE." So our own system apps are left out of the background list and need no indicator, though the table in section 1.1 gives them app scopes like any other app. Proposed by the OS coordinator, not decided: "our own system apps" are the programs that ship inside the verified OS image, and nothing a user installs can be one; the list is then a fact of the image (their app ids, written by the build), not something an app can claim. Whether every first-party app in the image is exempt or only a named few (the owner named the Files app) is open under Q200. The other four guarantees still hold for them.

**Decided (D173, O5):** "Yes, but only if it shows a status icon." An app may keep running with no window only while it shows a status icon. An app with neither a window nor a status icon, after the grace period, is ended: proposed, a stop of its scope through the user manager (the app is asked to quit, then killed after a few seconds). Our own system apps are exempt as above.

"Running in the background" = **a subject with live processes and no mapped window**, after a grace period (the portal frontend waits one extra pass, 5 s, before acting; CHECKED `background.c` at 1.22.1, fetched 2026-12-17). Subjects are the ones of section 1: an app (all instances), an environment (agents and dev environments), and nothing else (the desktop's own services are not "apps"). The status-icon rule is for apps; environments are shown under the agent manager.

Sources:

- **Processes:** the user manager's units under `app.slice` (D-Bus `org.freedesktop.systemd1` on the user bus, `UnitNew`/`UnitRemoved`), named through `Identify`. This catches every way an app can start, D-Bus activation included, since `flatpak run` always makes its scope (ASSUMED; test it).
- **Environments:** envd's `List()` (spec 05 section 5).
- **Windows:** the compositor's own window table, keyed by app id. For Flatpak apps the compositor knows the id from the Wayland security context Flatpak attaches (ASSUMED that Flatpak 1.18 sets `wp_security_context_v1` when offered; check).
- **Status icons:** the items registered with our status-icon watcher on the user bus, run by the shell in `session.slice`; each item's bus connection gives a PID, named through `Identify`, never by the name the app gives itself. That Flatpak apps reach the watcher when their manifest asks to talk to it (`org.kde.StatusNotifierWatcher`): ASSUMED, check.

The **source of truth the shell's indicator reads** is a small session service (or a module of the shell) that joins those four; the shell draws it, and the same service ends an app that has neither a window nor a status icon. The portal frontend already computes a narrower version for Flatpak only (it lists instances, asks our backend's `GetAppState` which apps have windows, publishes `BackgroundApps`, and SIGKILLs an app whose background permission is "no"; CHECKED `background.c` 1.22.1). We write that backend (spec 03 line 28), so its answers come from the same compositor table. The portal's kill applies only to the permission "no"; the status-icon rule is ours to enforce, in the session service.

Open, with Q200 (D173): whose icon counts, the app's own item in the menu bar or the system's indicator of background apps; and whether showing one needs a permission. Also open: an app started by D-Bus activation to answer one call, with no window and no icon, is ended after the grace period like any other; whether that is too short for such work is to be seen in the tests (step 6).

### 3.2 What starts at sign-in, and who may make it happen

**Decided (D173, O4):** "Yes. API for that, system dialog, default no."

Ways something could start at sign-in, and what holds:

| Way | Today | Proposed |
| --- | --- | --- |
| Background portal `RequestBackground(autostart=true)` | Writes `$XDG_CONFIG_HOME/autostart/<id>.desktop` with `X-XDP-Autostart=<id>` (CHECKED `background.c` 1.22.1), i.e. `~/config/xdg/config/autostart/` (CHECKED spec 03 line 158) | The only way (the "API" of D173). Our Background backend shows the system's dialog at that moment, with "no" as the default |
| systemd's XDG autostart generator | Runs those files only if the session starts `xdg-desktop-autostart.target` (CHECKED systemd.io) | Do **not** start that target. A session step reads the autostart folder, shows the list, and starts only entries carrying `X-XDP-Autostart` that match an installed app the user said yes to; anything else is shown as "not started: unknown" |
| User systemd units in `~/config/xdg/config/systemd/user` | A standard user unit path (ASSUMED) | Apps cannot write there (`~/config` is not in the sandbox, CHECKED spec 03 section 5); agents cannot either (vision). A sign-in check lists any unit found there in the same list |
| envd restarting environments that were running | Yes, by design (CHECKED spec 05 line 172) | Shown in the same list, under the agent manager |
| D-Bus activation by another app | Possible for exported names | Not "at sign-in", but it starts an app unseen: caught by 3.1 as background |

Who allows it: the user, per app, at the moment the app asks, in the system's dialog; "no" is the default. The answer is kept in the portal permission store (spec 03 section 5), and Settings lists every app allowed to start at sign-in, where the user can change it (D173's reading). It is not one of the lines of the first-launch dialog (D143).

---

## 4. D87: the camera and the microphone

### 4.1 The paths to a camera and a microphone

- **Camera, the usual path:** the Camera portal, which hands back a PipeWire connection where "the camera nodes are available" (CHECKED portal docs fetched 2026-12-17). PipeWire reaches the device through libcamera or V4L2 (CHECKED libcamera enabled).
- **Microphone, the usual path:** there is no microphone portal (CHECKED: none in the portal docs; spec 03 line 85 "a microphone portal is planned"). Apps reach it through the PulseAudio socket (served by pipewire-pulse) or the PipeWire socket. Both end in the PipeWire graph.
- **Bluetooth headsets** go through PipeWire's BlueZ plugin (CHECKED `pipewire-daemon.bst:12-13`).
- **Directly (D173, O1):** an app that asked for device access and was allowed it may open `/dev/video*`, `/dev/snd/*` or a raw USB camera itself, without passing PipeWire. Section 4.3 says what that permission gives.

### 4.2 The indicator's source of truth: two required sources

The capture monitor is a small user service in `session.slice` that joins two sources and publishes, on the user bus, the list `{subject, device kind: camera|microphone, since}`. The shell's indicator (T110) reads only this. Since D173 both sources are required: the graph alone no longer sees every use.

**Source 1, the PipeWire graph** (or a WirePlumber Lua script: WirePlumber is built with Lua, CHECKED `wireplumber.bst:25`):

- "In use" = a stream node (`Stream/Input/Audio` or `Stream/Input/Video`) that is running and linked to a capture source (`Audio/Source`, `Video/Source`); monitors of outputs are not the microphone (ASSUMED media classes; check against 1.6.11).
- The client is named by the PID PipeWire's server records from the socket's peer credentials (`pipewire.sec.pid`; ASSUMED property name, not on the module-access page fetched today), then `Identify`. Never by the client's self-declared `application.name`. PipeWire marks direct Flatpak clients with `pipewire.sec.flatpak` and `pipewire.access.portal.app_id` (CHECKED docs.pipewire.org module-access, fetched 2026-12-17). For clients through pipewire-pulse, that the PID is recorded per client: ASSUMED, to check first (C3).

**Source 2, the device watch.** A root service, because fanotify needs privilege (ASSUMED `CAP_SYS_ADMIN`, from the man page, not read today). What it watches:

- Video devices: `/dev/video*`. Any process of the signed-in user can open them: video4linux nodes carry the `uaccess` tag (CHECKED systemd's `rules.d/70-uaccess.rules.in`, main branch, read 2026-12-18; not re-read at 261.5).
- ALSA capture devices: `/dev/snd/pcmC*D*c` (sound nodes carry `uaccess`, CHECKED same file).
- Raw USB devices of the video and audio classes under `/dev/bus/usb`, for apps allowed raw USB (Flatpak's `--device=usb` or its USB portal, CHECKED Flatpak docs, read 2026-12-18).

With which facility: fanotify marks on each node for open and close events, which carry the PID of the process that acted; nodes that appear later (a camera plugged in) are marked when udev announces them. fanotify is built (CHECKED); that marks on device nodes in devtmpfs deliver these events is ASSUMED, to prove first. If they do not, the same events come from a BPF LSM program on file open (the `bpf` LSM is active on the lab desktop, status line). For ALSA, each capture substream's status file in `/proc/asound/card*/pcm*c/sub*/status` gives `state:` and `owner_pid` (CHECKED kernel `sound/core/pcm.c`, master, read 2026-12-18). On each event, the fd walk of section 1.2 (by `st_rdev`) confirms who holds the node now, which covers a descriptor inherited by a child or passed to another process.

What it can attribute (the rule of section 1.1): the holder's cgroup names the subject. An app scope gives the app. An environment's slice gives the environment, not which program inside it. `system.slice` gives the system service by name. Another user's slice gives "another person on this computer". The session's own PipeWire is left to source 1, which names its client.

What it cannot say, and what is ASSUMED:

- For ALSA, "in use" is `state: RUNNING`, so a node opened only to read its capabilities is not shown. For video nodes the kernel offers no general event when streaming starts (ASSUMED), so a video node is shown from open to close: an app that only lists cameras may make the indicator show briefly. To measure; the shell may smooth it.
- A raw USB camera opened through libusb is shown from open to close; whether it streams cannot be seen (ASSUMED).
- A raw Bluetooth socket (`--allow=bluetooth`) can open a headset's audio link with no device node (ASSUMED): if the user allows Bluetooth to an app, the indicator cannot see that link (4.4).

### 4.3 What the sandbox gives and denies: what was asked for and allowed (D173, O1)

**Decided:** "App will be able to open devices based on the permissions they've requested and that were allowed to them in the initial popup on first open and/or on device-specific request later on, like we discussed before." So an app gets a device only when its manifest asks for it (or it asks later, D143's single second request) and the user did not block it. Everything else is denied.

- **Mechanism:** the store writes each app's overrides from `~/apps/<id>/app.toml` (spec 03 section 4.2). A device the user blocked becomes a negation in that app's override. That a device negation in an override cancels the manifest's own request, as it does for filesystems: ASSUMED, test like spec 03's proof step 3.
- **Flatpak's device switches are coarse:** `dri`, `kvm`, `shm`, `input` ("Input devices as exposed in `/dev/input`. This includes game controllers", since 1.15.6), `usb` (raw USB, since 1.15.11; with `--usb=` filters and a USB portal that asks the user per device) and `all` ("All devices, including all of the above except `shm`", which is how apps reach webcams) (CHECKED Flatpak sandbox-permissions docs, read 2026-12-18). There is no switch for the camera alone or the sound devices alone. So a first-launch dialog that offers "camera" and "microphone" as separate lines cannot honour them for an app that asks `--device=all` without work of ours: coordinator question C11, with Q141.
- **The microphone alone must be blockable** (D143, CHECKED spec 03 line 182): on the usual path, a WirePlumber rule per app on capture nodes, on the same graph the monitor reads. For an app allowed devices directly, also no `/dev/snd` capture nodes in its sandbox (part of C11).
- **Input devices:** `--device=input` exposes `/dev/input`, but which nodes an app can open is decided by the device's permissions, not the sandbox: only game controllers (and 3D mice through hidraw) carry `uaccess` (CHECKED `70-uaccess.rules.in`); keyboards, mice and touchpads do not. Section 5 draws the consequence. `/dev/uinput` has no `uaccess` rule either (CHECKED same file), so no app can create a virtual input device unless we add a rule: new question N3.
- **Bluetooth:** `--allow=bluetooth` is one more permission the user allows or blocks; the gap above follows from allowing it.
- **What now works that the earlier proposal broke:** apps that read the camera only through V4L2 (some video-call apps), games that read controllers through evdev, and Steam, as far as its controller support needs only `/dev/input` (its other needs, `uinput` and hidraw rules: N3; ASSUMED from common practice, not read).

### 4.4 What remains outside

- An environment given a capture device by envd: envd never passes one by default; if the user grants it, the device watch names the environment.
- A root process: out of reach in principle; ours only, and none of ours capture.
- A raw Bluetooth audio link opened by an app allowed Bluetooth (4.2).
- **Screen recording and location get the same indicator (decided, D173, O8).** Screen capture: the compositor makes every captured frame, so it is its own source of truth (kit). Location goes through geoclue, of which only the library is in the image (CHECKED portal deps): the service must be added before location exists at all; the indicator's source would be geoclue's list of clients or the Location portal's sessions (ASSUMED, not read). Both are published in the same list as the camera and microphone.

---

## 5. D84: what the base system adds beyond the compositor

The compositor handles the reserved action first (kit, T107). The base system covers two cases: the compositor itself has stopped, and an app holds input devices itself.

1. **The watchdog: a stalled desktop is ended and restarted automatically (D173, O2).** The owner: "It is paramount that we build the desktop in a way that this doesn't happen. But yes if it DOES happen we should automatically kill it and restart it after a deadline." No key is held; this is a last resort, and the means of keeping D84 is a desktop that does not stall (T107, T109).
   - **Mechanism, proposed:** the compositor is a user service of `Type=notify` with `WatchdogSec=<deadline>`, and sends `WATCHDOG=1` only when its input thread and its frame loop have both turned over since the last ping (kit's contract, T107 and T109). When a ping is missed, systemd places the service "in a failed state", ends it with `SIGABRT` (or the signal in `WatchdogSignal=`), and `Restart=on-failure` (or `on-watchdog`) starts it again; the deadline reaches the process as `WATCHDOG_USEC`; `NotifyAccess=` is set to `main` implicitly (CHECKED `systemd.service(5)`, read 2026-12-18). The page says nothing either way about user units: that the watchdog works the same in the user manager is ASSUMED, to check first with a stand-in in a VM (step 7). The shell, a client of the compositor, is bound to it and restarts with it (proposed). A restart loop needs a limit (`StartLimitBurst=`) and a last state; proposed, the session ends to the sign-in screen (C10).
   - **The deadline (open, D173):** how long, and how a stall is told from a slow moment. It must be longer than the longest legitimate pause of the input thread (a display mode change, a GPU reset, waking from sleep) and short enough that the user does not reach for the power button. Proposed: measure the input thread's longest pause over the desktop's test suites and real use, then set the deadline well above it. Whether the compositor may change it at run time (`WATCHDOG_USEC=` through `sd_notify`) is ASSUMED, `sd_notify(3)` not read.
   - **Do apps survive the restart?** Assume not. A Wayland client loses its connection when the compositor exits, and most toolkits then end the app (ASSUMED as general behaviour). KDE has worked on letting Qt apps reconnect to a restarted compositor: bug reports show Qt apps logging "Attempting wayland reconnect" after kwin_wayland crashed, and some clients still failing ([KDE bug 429087](https://bugs.kde.org/show_bug.cgi?id=429087), [KDE bug 503070](https://bugs.kde.org/show_bug.cgi?id=503070), read 2026-12-18); no general guarantee is documented. Our framework's apps could be built to reconnect (kit's choice); apps on other toolkits will close. That cost is why the owner's first sentence matters most.
   - **The escape listener of the earlier proposal** (a root service reading the keyboard that restarted the compositor while the reserved action was held) is no longer needed for the restart. Whether to keep a long press that restarts before the deadline is C10.
2. **An app that holds input devices itself (D173, O1).** What the base system can do, and what it cannot:
   - **Keyboards, mice, touchpads, touch screens:** no user process can open them, whatever its sandbox permissions, because they carry no `uaccess` rule (CHECKED `70-uaccess.rules.in`); their nodes are owned by root and the `input` group (ASSUMED from udev's default rules, not read). The compositor gets its descriptors from logind, which opens them itself (ASSUMED, logind's `TakeDevice`). So an app cannot grab them, and the reserved action on the keyboard, the touchpad and the touch screen stays the compositor's. This holds only while no user is in the `input` group: the account service must never add one (ASSUMED, check spec 26).
   - **Game controllers:** they carry `uaccess` (CHECKED), so an app allowed `input` can open one and take an exclusive grab. Once a grab is set, other readers of that device get no events (CHECKED `drivers/input/evdev.c`, `evdev_events`, read 2026-12-18), and `EVIOCREVOKE` acts only on the caller's own descriptor (CHECKED same file), so nothing short of ending the app lifts another process's grab. If the way back is given a controller button (Q99), an app can block that button on that controller; the keyboard's and touchpad's action still works. A BPF LSM rule that refuses `EVIOCGRAB` to apps might close this (ASSUMED possible, C8), at the cost of games that grab on purpose.
   - **Devices that report both as a controller and as a keyboard** (some controllers with a keyboard interface): if udev marks such a node as a joystick, it gets `uaccess` and its keys could be grabbed. ASSUMED to exist; check udev's input classification.
   - **Virtual input (`/dev/uinput`):** no app can reach it today (no `uaccess` rule, CHECKED). If an app is allowed it (N3), it can inject events, including the reserved action (harmless to D84) and keys typed into other apps (a security matter beyond D84), but it cannot stop the real keyboard's events from reaching the compositor.
   - **hidraw:** only 3D mice carry `uaccess` (CHECKED). An app reading a keyboard's hidraw node could see keystrokes but not stop them (ASSUMED); no rule gives it one.
   - **Raw USB:** an app with write access to a USB keyboard's node could detach the kernel's driver and take the keyboard away (ASSUMED from usbfs). Proposed: the USB permission's filter never covers input-class devices, and the USB portal never offers them (C11).
3. **Not a secure attention key.** Linux's SysRq-K kills everything on the current console, which is the compositor and so the session; most laptops have no SysRq key; it is a recovery tool, not "back to the desktop". Leave the SysRq setting as it is (value not checked).
4. **Honestly out of reach:** a kernel hang, a wedged GPU display engine, a firmware stall, a root process. After a kernel stop the machine restarts in 10 s (D157).

Virtual machines and remote desktops cannot pass the reserved action through (CHECKED D84 record).

---

## 6. Tests that try to break each guarantee

| Guarantee | In every build, in a VM, without a desktop | Only with the compositor (kit, or the lab) |
| --- | --- | --- |
| D88 | A test Flatpak from the signed repository made inside the test (as T091's tests do, CHECKED T091 log 23:49Z) opens a file, binds a port, takes flock/POSIX/OFD locks and holds a mount busy; `who-holds`, called as a system service and as a stand-in session process, must name the app for each; also a system service holder, a second user's holder, a holder that exits mid-query (`gone`), a rootless Podman container's published port. A sandboxed app cannot reach the socket, and a process in an app scope that is not a system app is refused | The file manager's eject; the framework's error dialog shown by the system with the holder named, the app told nothing (T111) |
| D85 | A windowless test Flatpak with no status icon is ended after the grace period; one with a status icon is kept and listed; an app started by D-Bus activation is listed; `RequestBackground(autostart)` with the dialog answered "no" (and with no answer) writes nothing that starts at sign-in, and with "yes" appears in the sign-in list; a planted autostart file without `X-XDP-Autostart` and a planted user unit are shown as unknown and not started | Indicator shows; closing the last window of an app with a status icon moves it to the indicator (T108) |
| D86 | Layout check (weights, `memory.min` on the session and its ancestors); a memory hog app in a small VM with zram: the guard pauses `app.slice` before oomd or the kernel would act, publishes the list with each app's memory, a stand-in `session.slice` service keeps its wake-up latency under a bound while paused, `End` of the hog returns its memory, `Resume` thaws the rest; the behaviour with no answer and for environments as N1 and N2 decide; with the guard stopped, the kernel's OOM killer still ends the hog and not the stand-in; a CPU hog on every core with the same latency bound; a fork bomb stops at `TasksMax` | Frame times under hostile apps (T109); the dialog drawn while apps are paused; GPU hog per driver on the lab |
| D87 | PipeWire with a virtual source (`snd-aloop`/`snd-dummy`, CHECKED as modules) and a test app recording through the pulse socket and through PipeWire: the monitor names it. A test Flatpak allowed devices opens the ALSA capture node directly and a video node (a virtual video device module: whether one is built is not checked): the device watch names the app; one that only opens a capture node without starting it is not shown. An app whose device access the user blocked sees no `/dev/video*`, `/dev/snd` or `/dev/input` inside | Indicator within a frame or two, over a full-screen app (T110) |
| D84 | A stand-in "compositor" unit with `WatchdogSec=` is frozen (`SIGSTOP`): the user manager ends and restarts it after the deadline, with no key; not restarted while it pings; a restart loop stops at the limit (C10). A test Flatpak allowed `input` opens a controller made with `uhid` but not a keyboard or mouse made with `uhid`, and cannot open `/dev/uinput` | The action over full screen, locked pointer, grab and a frozen app (T107); a frozen real compositor in QEMU; a game holding a grabbed controller |

All rows in the first column fit the existing QEMU test suites (D14) and need no lab time.

---

## 7. Questions

### For the owner: answered on 2026-12-18 (D173)

The questions as they were put, with their options, are in the record ([D173](../decisions/D173-how-the-guarantees-are-kept-eight-choices.md)). The answers, in the owner's words, and where this design carries each:

- **O1, devices (D84, D86, D87).** "App will be able to open devices based on the permissions they've requested and that were allowed to them in the initial popup on first open and/or on device-specific request later on, like we discussed before." Sections 4.3 (what the sandbox gives), 4.2 (the device watch, now required) and 5 item 2 (input devices an app holds).
- **O2, a stalled desktop (D84).** "It is paramount that we build the desktop in a way that this doesn't happen. But yes if it DOES happen we should automatically kill it and restart it after a deadline." Section 5 item 1.
- **O3, out of memory (D86).** "We pause apps and open a dialog to ask the user what to kill, like on macOS." Section 2.2.
- **O4, starting at sign-in (D85).** "Yes. API for that, system dialog, default no." Section 3.2.
- **O5, running with no window (D85).** "Yes, but only if it shows a status icon." Section 3.1; whose icon is open with Q200.
- **O6, who holds a thing (D88).** "Not more than linux allows today. What I had in mind was more that the system should know so that it can provide this info in system errors/dialogs." Section 1.2.
- **O7, plain names for system parts (D88).** "Yes." Section 1.2.
- **O8, the indicator for screen recording and location (D87).** "Yes." Section 4.4.

### New, for the owner (raised by the answers; not answered here)

- **N1, out of memory, things with no window (D86).** Agents and development environments, which the answer to O3 does not single out. Options: (a) paused with the apps and listed in the same dialog; (b) left running within their own memory limits (spec 05), so an environment that runs out is handled inside it and never counts toward the dialog; (c) paused, and ended first without asking.
- **N2, out of memory, no answer (D86).** The dialog is up and no one answers (the user is away, the screen is locked). Options: (a) apps stay paused until the user answers, with the kernel's OOM killer underneath; (b) after a deadline, the app using the most memory is ended and the user told; (c) after a deadline, apps are thawed and the kernel decides.
- **N3, virtual input devices (D84, D143).** Whether an app allowed input devices may also create virtual ones (`/dev/uinput`; Steam's controller support uses it, ASSUMED) and read controllers through hidraw. Options: (a) part of the input permission; (b) a separate line in the first-launch dialog; (c) never.

### For the coordinator

- **C1:** seatd and logind both enabled: pick logind as the only seat and device owner (device ACLs for the active session follow logind; CHECKED spec 04 line 97 relies on logind ACLs).
- **C2:** Varlink or D-Bus for `rouge-who` (recommend Varlink, as userdb).
- **C3:** check first that pipewire-pulse records each client's PID; if not, the microphone path needs a fix before T110.
- **C4:** whether environments (the terminal, agents) may ask `rouge-who` at all, and if so through envd with a reduced answer. Under D173 the service is for the system; nothing here decides it.
- **C5:** gamemode in the image: keep, configure, or drop.
- **C6:** I/O priority: BFQ or `io.cost`, chosen from a measurement.
- **C7:** GPU priority per driver: a measurement task on the lab machine (a few minutes per run).
- **C8:** whether to activate a BPF LSM rule refusing `EVIOCGRAB` (and `uinput`) to apps, and what games lose by it.
- **C9:** systemd-oomd under D173. T085 (branch base/memory) sets `ManagedOOMSwap=kill` and `ManagedOOMMemoryPressure=kill` at 30% for 10 s on `app.slice`, which ends an app without asking. Options: (a) remove oomd from `app.slice`, leaving the guard and the kernel; (b) keep it at limits later than the guard's, as a backstop for a guard that fails; (c) keep it only on environments' slices, if N1 chooses (b). The guard and oomd must never act on the same signal at the same limit. **Coordinator, 2026-12-18: (b).** Until the guard and the dialog exist, T085's oomd settings are the only thing between a runaway app and a frozen machine, so they land as built. When the guard is built, oomd's limits on `app.slice` move later than the guard's and oomd stays as the backstop for a guard that fails; that change is part of the guard's task, with a measurement.
- **C10:** the restart loop's limit and last state (proposed: end the session to the sign-in screen); and whether to keep a long press of the reserved action that restarts the desktop before the deadline.
- **C11:** Flatpak's coarse device switches against the dialog's separate lines (with Q141): (a) show `all` as one line, "all devices"; (b) split it into camera, sound, input and USB with a Flatpak patch (we carry one already, D108) or our launch helper; and the USB permission's filter that never covers input-class devices.
- **C12:** with two people signed in, whose apps the guard pauses when the pressure is global.
- Q99, Q200 to Q203 renumbering stays as decided in T114.

---

## 8. Order of work

1. **Session layout** (no desktop needed): system drop-ins for `user-.slice` and `user@.service`, `session.slice`/`app.slice` drop-ins, `TasksMax`; with T085's zram; oomd's place settled first (C9). VM test D86's layout row. **The desktop needs this first:** the unit names and slices to install the compositor and shell as user services.
2. **`rouge-who`, `Identify` only:** cgroup to subject, names and icons from the user's Flatpak exports. **The desktop needs this second:** the `Subject` shape, to build T108 and T110 against a fake.
3. **`Holders`** for files, mounts, ports, locks, devices; the caller check of section 1.2; `who-holds` command; VM test D88 (needs T091's test repository).
4. **Memory guard:** PSI triggers, the freeze and the interface the dialog reads; the session's `memory.min` once the desktop's working set is measured; VM test D86's memory rows. Its contract goes to kit for the dialog. N1 and N2 are needed before the behaviour for environments and for no answer is built; the rest is not.
5. **Sandbox device policy** under O1: per-app overrides from `app.toml`, the device negation test, C11; the input-device checks of section 5 item 2 (no `uaccess` on keyboards, nobody in `input`); VM test D87's sandbox row and D84's device row.
6. **Capture monitor** on the PipeWire graph (after C3) **and the device watch** (fanotify or BPF, ALSA status, the fd walk); VM test D87. Publishes the list T110 reads.
7. **Running-apps view and autostart list:** user manager + envd + the compositor's window table + status icons; ending apps with neither; our Background backend with the sign-in dialog; the sign-in list instead of `xdg-desktop-autostart.target`. T108 reads it.
8. **Compositor watchdog contract:** the user unit's settings, the ping rule, the restart limit (C10); VM test D84's watchdog row, which first checks that the watchdog works in a user unit. T107 depends on the ping contract.
9. **Measurements:** I/O (C6), GPU per driver (C7), the guard's limits with T085, the watchdog's deadline once there is a desktop.

---

## 9. Not checked

- Flatpak's scope name and the `.flatpak-info` cross-check in Flatpak 1.18.6's and the portal's source: both CHECKED in the image instead (T113, W1); the sources not read.
- `pipewire.sec.pid` and pipewire-pulse's per-client PID; the media classes in 1.6.11; WirePlumber 0.5.19's default rules for Flatpak clients (the fetched page shows an example granting Flatpak clients "rx" only).
- That a device negation in Flatpak's global override cancels an app's `--device=all`.
- fanotify on device nodes; ALSA's `owner_pid` in the status file.
- oomd's victim ranking, `ManagedOOMPreference` on user cgroups. (How a kill is reported: CHECKED, section 2.2.1.)
- `OOMScoreAdjust` on scopes (`user@.service`'s delegated controllers: CHECKED, 2.1); the I/O scheduler on our NVMe machines.
- GPU context priority per driver; whether Flatpak sets the Wayland security context.
- The active LSM list and the SysRq setting on x86_64 (aarch64 VM, 2026-12-18: LSMs `lockdown,capability,landlock,bpf,ima`, `kernel.sysrq=16`). gamemode's configuration: CHECKED in the image, `/etc/gamemode.ini` from freedesktop-sdk: `renice=0` (off; it would also need the `gamemode` group), `ioprio=0` (clients get best-effort level 0), `softrealtime=off`, `desiredgov=performance`, `disable_splitlock=1`.
- Nothing was built or run; no web search used the project's details.

Added with D173 (2026-12-18):

- The systemd watchdog in a user unit; changing the deadline at run time (`sd_notify(3)` not read).
- Whether apps on any toolkit other than Qt can reconnect to a restarted compositor.
- The freeze of a slice unit through the user manager; the user's own service creating PSI triggers on delegated `memory.pressure` files; that paused apps' memory moves to zram fast enough for the dialog to draw; `memory.current` and `memory.swap.current` as the dialog's numbers.
- fanotify's privilege requirement and its events on devtmpfs nodes; a BPF LSM file-open program as the fallback; that no kernel event marks the start of video streaming.
- The default owner and mode of `/dev/input/event*`, `/dev/uinput` and `/dev/bus/usb` nodes in our image; that logind opens the compositor's input devices; that no user is ever in the `input` group; how udev classifies devices that are both a controller and a keyboard.
- Detaching a USB keyboard's driver through usbfs; reading keystrokes from hidraw.
- Raw Bluetooth sockets opening a headset's audio link with no device node.
- Flatpak apps reaching a status-icon watcher on the user bus; geoclue's client list or the Location portal's sessions as the location indicator's source.
- What Steam's controller support needs (`uinput`, hidraw rules).
- `SO_PEERPIDFD` in our kernel; that Flatpak does not expose `/run/rouge` to apps: both CHECKED (T113, W6 and W9).
- The `uaccess` rules were read on systemd's main branch, not at 261.5.
