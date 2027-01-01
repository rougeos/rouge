# 32. The guarantees to the user: what the base system provides

Status: **a proposed design, not built except where a section says so; the eight questions it put to the owner are answered ([D173](../decisions/D173-how-the-guarantees-are-kept-eight-choices.md), section 7), and sections 1 to 6 and 8 were brought in line with those answers on 2026-12-18** (tasks T114 and T113). The five guarantees themselves are decided by the owner (D84 to D88, kept in [15-desktop-guarantees.md](15-desktop-guarantees.md)). Everything below is a proposal written by delegated agents and read by the OS coordinator, who checked on the lab desktop that seatd and logind are both active, that systemd-oomd is active, that gamemode's user service is enabled, and that the image's security modules are `lockdown,capability,landlock,selinux,bpf,ima`. Claims marked ASSUMED are not checked. What is still open is in section 7: the coordinator's questions, and new questions for the owner that the answers raised.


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
| `ss` (iproute2, sock_diag) | Yes | CHECKED `system.bst:32` |
| `fuser`/`lsof` (psmisc, lsof) | No element in freedesktop-sdk | CHECKED `ls elements/components` (no psmisc, no lsof) |
| fanotify, BPF LSM, sched_ext | Built in the kernel config | CHECKED `fdsdk-config.sh:1642-1643, 2384-2385`. `bpf` is in the active LSM list on the lab desktop (the coordinator's check, status line above) |
| snd-aloop, snd-dummy, uhid (for tests) | Modules | CHECKED `fdsdk-config.sh:1037, 1056, 1334` |
| A desktop session (compositor, shell) | No | CHECKED task brief; spec 02 |

---

## 1. The central piece: "who is this?" and "who holds this?"

All five lean on one thing: turning a process into **a subject the user knows**. D85 needs it for the indicator, D86 to know what to pause and list, D87 to name who records, D88 to name who holds, D84 to know what is in front.

**Decided since (D183, the owner, 2026-12-21):** a service trusts an app's identity only to restrict, never to grant. Tested on our image, a program a person runs outside a sandbox can place itself in the session's group or in a group named after any app, so for a service it is the person and nothing more precise; only "inside a sandbox or not" is certain. Wherever this section lets a named part of the desktop ask for more than the person's other unsandboxed programs, read it as waiting for a launcher the OS controls. The owner's condition, that no unauthorized program may run outside a sandbox, became a decision on 2026-12-23: only the system's own programs do ([D413](../decisions/D413-nothing-runs-outside-the-sandbox-but-our-own.md)). It is not enforced yet; how is Q170 (task T276).

### 1.1 The rule: the cgroup names the subject

Every process the user can meet sits in a cgroup whose name says what it is. This is already true or cheap to make true:

| Process | Its cgroup | Subject | Status |
| --- | --- | --- | --- |
| A Flatpak app and its helpers | `.../user@UID.service/app.slice/app-flatpak-<appid>-<n>.scope` | app `<appid>` | CHECKED in spec 03 line 203 (Flatpak's scope name); not re-checked in Flatpak's source. Cross-check: `/proc/<pid>/root/.flatpak-info`, the same file the portal frontend reads to identify a caller (ASSUMED: upstream `xdp-app-info-flatpak.c`, not fetched) |
| Our own host apps (settings, file manager) | `app-<appid>-<random>.scope` or `app-<appid>@<random>.service` | app | CHECKED upstream naming, systemd.io "Desktop Environments", fetched 2026-12-17: "the app ID can be reliably parsed out of the app's cgroup" |
| Our own apps that are one process, reached on the session bus (D225) | `app-<appid>.service`, with no instance; the id escaped as systemd escapes a unit name (a `-` in an id is written `\x2d`) | app | Agreed with the desktop on 2026-12-22 (T518); systemd.io "Desktop Environments" allows the form with no instance for an app that runs once. Never a launcher's name before the id: `app-flatpak-` is how a sandboxed app is told apart (`os/peer`), and no app id starts with `flatpak`. CHECKED on the image with a stand-in (T512): started by the session bus, it runs in `app.slice` under that name. |
| The compositor and the shell's parts | `user-UID.slice/session-ID.scope` (spec 34, T1317) | the desktop | Built |
| Portals, PipeWire, the user bus | `.../user@UID.service/session.slice/<unit>` | the desktop (or a named part of it) | Proposed; `session.slice` is "only processes essential to run the user's graphical session" (CHECKED systemd.io, same page) |
| An agent's or a developer's environment | envd's slice per environment under the user's slice | environment, named by envd | CHECKED spec 05 line 158 ("Each environment is a systemd slice ... under its user's slice"); the name is envd's to give |
| A system service | `system.slice/<unit>.service` | system service, named by its unit | Proposed |
| Another user's process | `user-<otheruid>.slice/...` | "another person on this computer" | Proposed |
| Kernel threads, `init.scope` | root cgroup / `init.scope` | the system itself | Proposed |

Why the cgroup and not the process name: a process cannot leave its cgroup without the service manager's help, and sandboxed apps cannot reach the service manager (Flatpak filters the session bus; CHECKED spec 03 line 55). Host-side user processes are all ours, because there is no host terminal (CHECKED vision pillar 6, `00-vision.md:16`). So the name is trustworthy enough. Flatpak Next plans the same thing upstream as a `systemd-appd` service (CHECKED spec 03 line 96, itself marking its status unverified); our interface should be easy to put on top of it later.

**Where the rule lives:** in one crate, `rouge-peer` (`os/peer/`, [os/docs/service.md](../os/docs/service.md), "Who is calling"). A service of ours asks it who is calling and keeps no copy. The two small programs in Python, which cannot link it (the stick's installer and `rouge-cable-write`), take one named user by the socket's user ID alone.

### 1.2 What is built: a library the desktop calls, `rouge-who`

This section described a system service, running as root, that any part of the system would ask "who is this?" and "who holds this?" over a socket. **That service is given up.** The owner, 2026-12-18: "I don't think I said we needed a whole dedicated service for that. This was more of a guiding principles for OS dialogs (like deleting a file in the files app). Do we need a whole background service for that?" The service was the coordinator's design, not the owner's request. It was built and tested for files, mounts, ports and locks, then parked without being merged (branch `base/who`; task T113's log).

What there is instead is the crate `rouge-who` ([os/who](../os/who/README.md)): a library with no right of its own, no unit, socket or permission. The desktop's helper runs it **as the person**, once for each question of its dialog (`kit-system holders FOLDER...`), and the answer goes to no app (D173, O6: the owner, "Not more than linux allows today. What I had in mind was more that the system should know so that it can provide this info in system errors/dialogs.").

**What it answers: who of this person holds what is beneath some folders,** which is where a disk's volumes are open.

- Each holder is an app (its id, by the rule of 1.1), a program by the name it gives itself, or not known; with whether it writes, and the units it was seen in.
- It looks once at every `/proc/PID` the person can read: descriptors, working folder, root, mappings, and a mount of its own of the disk. A file that an app has through the document portal counts for the app. Nothing is asked of the disk's file system, so a disk that does not answer cannot hang the look.
- The answer says when it is not whole (time, the desktop gives it 1 s; too many processes or descriptors; the document portal silent; something unreadable). **An empty answer means "nothing of yours was seen", never "free".**
- It does not see another person's processes or the system's. Who else holds a disk comes from the disk service, which keeps each person's opening (`held_by`).
- A development environment that holds something itself shows as a program or not at all (T2353). An app that was given a file and has nothing open is not answered.

There is no `Identify` call: where a later section names it, it is still to be built. What exists of it is the rule from a unit's name to an app, `rouge_who::app_of`, which the desktop's helper shares.

### 1.3 What is not built, and what is said when no app can be named

**A single file, a port, a lock and a device have no answer.** The library's form leaves room for them; none is written until a dialog needs it. Each would be the same look, as the person, at the person's own processes (proposed, not tried in this form):

| Asked about | How it would be found | What it would not see |
| --- | --- | --- |
| A file | The descriptors and mappings that are of that file, not of a folder | Other people's and the system's processes |
| A port | The socket's number and its owner's user id from `/proc/net`, then the descriptor that is that socket | The holder's name when it is not the person's: only "another person" or "the system", from the user id |
| A lock | `/proc/locks`, and the lock lines of each descriptor's `fdinfo` for the locks that name no process there | The same |
| A device | The descriptors that are of that device | A microphone or camera held through PipeWire shows the sound server, not the app: that answer comes from PipeWire (section 4) |

No part of the system therefore names the holder of a port, a lock, a device or a single file today. A program's own message ("Address already in use") stays as it is: the desktop cannot rewrite it (D88).

**The words built today,** in the dialog for a disk that could not be ejected (`desktop/apps/shell-questions`). The names are of apps first; each sentence begins "“<disk>” can't be ejected yet.":

| What was seen | What is said |
| --- | --- |
| Several holders | "It is in use by:", with the list |
| Another person only | "<name> is using it." |
| A program that is no app | "A program that calls itself “<name>” is using it." |
| A development environment | "A development environment is using it." |
| Nothing that can be named | "Something is using it, and it can't be told what. Close what may be using it, then try again." |

Where something is named but the answer may not be whole, the dialog adds "There may be more than what is shown here."

**Short of the decisions.** D173 (O7) accepted plain names for system parts, with the technical detail behind "more information": neither is built, as nothing looks at the system's processes. The last row above names no app, which D88 does not foresee; it is the case Q203 keeps open.

**Still proposed for an app's own message** (T111): an app that is refused is not told who holds the thing. The framework's error dialog would hand what was refused to the desktop, which draws the message and gives the app back only the person's choice.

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
    │  ├ rougeinstall.slice                CPUWeight=100, MemoryHigh=20%, MemoryMax=40% (apps being downloaded and installed), never paused or offered
    │  └ background.slice                  CPUWeight=30 (our deferred jobs: indexing, thumbnails)
    └ envd's environments (agents, dev)    CPUWeight below app.slice, MemoryHigh/Max, TasksMax
                                           (spec 05 line 158); under memory pressure: open (2.2)
```

- The compositor, with the shell's parts as its children, is run by the session's system unit in the login session's scope, not in `session.slice` (spec 34 section 2; T1317). The scope's `CPUWeight=1000` keeps against the person's service manager the ten to one that `session.slice` has against apps; a `memory.min` or `memory.low` for it has to be set on the scope at each start, with its ancestors. The person's other desktop services (portals, PipeWire, the bus) stay in `session.slice`. A watchdog is still to come (section 5).
- The compositor asks the kernel for a least speed for the thread that draws, half the fastest core's, so that a processor with slow and fast cores runs it on a fast one (T1513). It asks at its start, for that thread alone, with no privilege and no service; a kernel without `CONFIG_UCLAMP_TASK` refuses, and it goes on without. It has no real-time priority and asks for none. That would hold against apps that keep every core busy, and can be allowed by one line in the session's system unit (`LimitRTPRIO=`, T1317): still to be measured. rtkit is not needed for it.
- `memory.min` protects only if every ancestor also carries protection, so `user-UID.slice` and `user@UID.service` get it by system drop-ins (ASSUMED from the cgroup v2 documentation).
- The user manager delegates `pids memory cpu` by default, not `io` (ASSUMED from `user@.service` upstream; check). `IOWeight` in user units needs `io` added.
- **CHECKED in a VM (T085, 2026-12-18):** `user@.service` has `Delegate=pids memory cpu`, `TasksMax=infinity`, `OOMScoreAdjust=100`; `user-UID.slice` gets `TasksMax` 33% of the kernel's limit (10350 in a 4 GiB VM); cgroup2 is mounted with `memory_recursiveprot`; the user manager's standard slices exist (`session.slice` `CPUWeight=100`, `app.slice` 100, `background.slice` 30); no oomd drop-in ships in freedesktop-sdk; on aarch64 the active LSMs are `lockdown,capability,landlock,bpf,ima`.
- `IOWeight` only works with the BFQ scheduler or the `io.cost` controller; NVMe usually runs `none`, where weights do nothing (ASSUMED). So I/O priority needs either BFQ or `io.cost` set up: measure first (C6).

### 2.2 When memory runs out (D173, O3; ties to T085 and T086)

**Settled by a trial on 2026-12-24 (T1308).** A 4 GiB virtual machine, with programs made for it, not real apps. Where the proposal below says otherwise, this holds.

- **A system service, `rouge-memory`**, not one service a person: memory is one for the whole machine, also with two people signed in.
- **It looks at room**, not at free memory: what is available, plus what the free part of zram beyond a tenth would still give at zram's own ratio. Beside idle apps available memory was 44 to 180 MiB and the machine was well; available memory alone says nothing.
- **It pauses** when room is under 1 GiB, or when everything stood still for more than a quarter of 20 s and room is under 2 GiB. The numbers for 8, 16 and 32 GB are still to be measured.
- **It pauses each app's own unit,** the file first and then through the person's manager; never a slice, because the manager then no longer answers. An app that starts meanwhile is paused too. Then the paused apps' memory is moved to zram until there is room for the dialog.
- **Agents and environments** are paused and listed with the apps (D197).
- **A password is still checked:** in 0.9 to 1.2 s after a pause. The account service refuses a check only when room is under 576 MiB (T1305).
- **Another person's apps** are one line with a size in the dialog, and cannot be ended from it. A locked screen offers nothing to end.
- **Apps are paused only where somebody can be asked** (T1622). Pausing is installed beside the desktop (`rouge/memory-pausing.bst`), for now in the TEST and development images. An image without it only writes down when it would pause.
  - A person's apps are paused only while a desktop of theirs is connected and can ask, also while it is locked or behind another person's. The sign-in screen is no such desktop.
  - When that desktop goes, their apps go on after 10 s. With nobody who could be asked, the guard only watches.
  - **On a computer with under 3072 MiB of memory the guard only watches,** and systemd-oomd's limits are those of an image without pausing (T1542). The numbers above are fixed sizes, which such a computer never gets back to.
  - At a shutdown the guard stops, and lets the apps go on, before a person's manager or session is told to stop.
- **Services of ours that a person's manager runs stand in `session.slice`.** What is in `app.slice` counts as an app: it would be paused, and offered to the person to end. The two halves of an app's installation are the exception: they stand in `rougeinstall.slice`, with a limit of their own (T2605).
- **systemd-oomd is the step behind the guard** where pausing is on: it acts later (swap 97 %, `app.slice` 60 % for 30 s), and the session keeps 700 MB. Elsewhere it is unchanged.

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
- Each app's scope (`app-.scope.d/50-rouge.conf`, which applies to every `app-*.scope`): `TasksMax=20%` of the system's tasks (task T2808): about 6,300 on a 4 GiB computer, 12,000 on 8 GB, 50,000 on 32 GB. A browser's pages share one such scope, about 27 tasks a page (measured 2026-12-30: the earlier 4096 was full at about 146 pages); 400 pages need about 10,800. All apps together keep 25% and a person 33%, so other apps and the session keep room while one app is at its limit.
- Each app that runs as a service (`app-.service.d/50-rouge.conf`, which applies to every `app-*.service`, instances and transient ones included): the same `TasksMax=20%`.
- Both are part of the desktop's target (`PartOf=graphical-session.target`, T2231): when the desktop ends, every app is asked to end first, while it still has a display. Test G3.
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

### 2.2.3 Proposed, not decided: the trigger where swap is on the disk (T2841)

D571 puts swap in encrypted files on the main partition, made as they are needed. No image has them yet. This section is a proposal for the guard's trigger on such a computer; it is tried in the service only where the guard watches (`os/memory-guard/src/disk.rs`), and nothing is paused by it. A computer without swap files keeps the rule of 2.2.

**Only the trigger changes.** What follows it stays as decided (D173, D197): all apps are paused and the person chooses; nothing is ended without an answer. In the dialog's list the app that grew most in the last 10 s would stand first, with how much it grew. That needs a new field, `grew` (bytes over the last 10 s), in each unit the guard's socket lists: proposed, not built.

**Room alone.** Room = available memory + the anonymous memory swap can still take before `systemd-oomd`'s line (free swap above what its `SwapUsedLimit=` leaves unused, plus what the swap service can still add) − what the zswap pool may still grow. Short when room < max(1 GiB, 8 s × the rate at which free swap is falling, taken over the last 10 s). Over when it is 1 GiB above that for 5 s. While it only watches, its log line names the room, the rate and the floor, so that days of use tell how often it would have paused.

**`systemd-oomd` stays as it is.** It ends a program when the swap in use reaches its limit: 97 % on images that pause, 90 % as shipped on images without pausing and on small computers. The guard reads the limit the image has. The room is counted to that line rather than to a full swap, and the limit is not moved while the question is up: it is the last resort underneath, moving it would take that away at the moment memory is shortest, and a guard that died would leave it moved. What is pushed out after a pause must stop above the line (to be built with the pausing).

**From the swap service, one figure:** what it can still add, in bytes, in `/run/rouge-swap/growable`, written at each change and every 10 s; missing or older than 30 s it is nothing. It is the less of what the files still allowed would hold and what the space manager can give above a floor of free disk. The floor is 10 GB (10,000,000,000 bytes) free for the person (D583), counted over the open folders and the partition together ([26](26-account-service.md) section 10).

**Measured** (one PC with 24 threads and a fast disk, memory held to 8 GiB, a 16 GiB swap file behind zswap with a pool of 635 MiB, unencrypted, test data; one run each):

| Load | System full stall, worst 20 s | Session's | Longest frame of a stand-in in the session | This rule |
| --- | --- | --- | --- | --- |
| An ordinary day: 239 apps and pages opened | 22 % | 1 % | 49 ms | never short, 0.4 GiB clear at the closest |
| One program at 150 MiB/s, its swap capped by the trial | 22 to 29 % | 1 % | 144 ms | never short |
| The same at 500 MiB/s | 35 to 37 % | 2 to 4 % | 267 ms | short at 26 s, though the cap then stopped it with 2.7 GiB of room left |
| 500 MiB/s, frozen by the trial at 30.6 s | 40 % | 6 % | 132 ms | short 3.6 s before the freeze |
| 500 MiB/s, nothing acting | 43 % | 5 % | 140 ms | short 7.3 s before `systemd-oomd` ended it |

- **Stall does not separate** an ordinary day from a program filling the memory on that computer, neither the system's nor the session's, so the rule looks at none.
- **The rule of 2.2 is far too early there:** without zram it counts available memory alone, and would have paused at 48 open on the ordinary day and 3 to 10 s into a program's fill.
- **Freezing** the one program's group took 1 ms. In the run with nothing acting, about 7 s were left between the trigger and `systemd-oomd`.

**Why 8 s and 10 s.** The recordings were replayed with 3, 4, 6, 8 and 10 s of the fill, the rate taken over 2, 5 and 10 s, together with a synthetic burst, recorded from no computer: 3 GiB taken in 6 s, then nothing, with 4, 6 and 8 GiB of room. The setting leaves the most time with the ordinary day never short and the burst with 6 GiB clear of the line. 10 s of the fill would leave 2 s more, but that burst ends exactly on its line, and pausing everything wrongly on a healthy machine is worse for a person than 2 s less for the guard. On the ordinary day the fastest fall of free swap was 358 MiB/s over 2 s, 210 over 5 s and 130 over 10 s. What it costs:

- A program filling at a rate calls memory short with 8 s of that rate still left, about 3.5 GiB at 500 MiB/s, also when it was about to stop.
- The synthetic burst pauses with 4 GiB of room. With 6 GiB it ends 0.6 GiB clear of the line.
- It can come down if pausing all apps turns out to take much less than the time it leaves (test MG1).

**Open:**

- A computer without swap files keeps today's rule (2.2).
- An image without pausing runs `systemd-oomd` at 90 %, so the same swap holds less room there.

**Not known:** how long freezing all apps takes (units are frozen largest first, so a small fast grower may be late); whether the push-out leaves the dialog its memory with swap nearly full; a program faster than 500 MiB/s, or swap being encrypted, or a slower computer; what happens while the swap service is still making a file (`systemd-oomd` sees only the swap that is there). Each is for test MG1 on an image with swap files.

### 2.3 What the base system cannot guarantee

- **GPU time.** There is no cross-driver GPU scheduler priority the base system can set. The compositor can ask for a high-priority context (`EGL_IMG_context_priority`, `VK_EXT_global_priority`), honoured by some Mesa drivers and with limits on preemption; Nvidia's support is unknown (all ASSUMED). A shader that hogs the GPU can make the compositor miss frames on some hardware. A GPU hang is recovered by the driver's reset, which usually ends the offending context; the compositor must survive losing its own context (kit's part). Measure per driver on the lab machine (Nvidia) and in VMs (C7).
- **A kernel hang, a firmware stall, a wedged display engine.** Out of reach; the crash-log setup restarts after a kernel stop (CHECKED `system.bst:72`, D157).
- **Root.** A process running as root can defeat any of this. Our image's root processes are our own services.
- **Two things in the image work against D86 today:** gamemode lets any app ask for changes to its own priority (CHECKED enabled; what its default configuration allows: ASSUMED renice off, ioprio on). And seatd runs beside logind (CHECKED), so two services could hand out the screen and input; one must be chosen (C1).

### 2.4 Q201: the ways an app could take over, and what holds (base system's share)

| Attack | Holds against it |
| --- | --- |
| Spins all cores | `cpu.weight` session 1000 vs apps 100; a real-time priority for the compositor's thread is open (2.1, T1513) |
| Leaks memory / fork bomb | The memory guard pauses apps and the user chooses (2.2); `memory.min` on the session; the kernel's OOM killer underneath; `TasksMax` on app scopes (proposed: a `app.slice` drop-in) |
| Floods the disk | `io.cost` or BFQ weights (to set up, C6) |
| Hogs the GPU | Partly: context priority where the driver has it (2.3) |
| Grabs the keyboard, mouse or touchpad below the compositor (`EVIOCGRAB` on `/dev/input`) | No user process can open them, whatever its sandbox permissions: they carry no `uaccess` rule (section 5) |
| Grabs a game controller it was allowed | Possible: the compositor then gets nothing from that controller until the app ends (section 5) |
| Injects input (`/dev/uinput`) | Not reachable by a user process (no `uaccess` rule: the controllers' package had one until T838, now left out by `rouge/game-controllers.bst`; TESTED in the TEST image, G7); whether an app may be allowed it is N3. Injected input cannot stop the real keyboard reaching the compositor (section 5) |
| Takes a USB keyboard from its driver through raw USB | Not if the USB permission never covers input-class devices (section 5; ASSUMED) |
| Raises its own priority | gamemode (review, C5); rtkit's per-user limits (ASSUMED) |
| Stops the desktop from answering | The watchdog ends and restarts it after a deadline (section 5); the desktop is built not to stall (T109) |
| Wayland floods, frozen client, grabs | The desktop's share, below |

#### The desktop's share (T109)

What an app can do to the compositor and the shell's programs, and what holds. Each is tried with a program that does it on purpose. The names are the steps of `desktop/compositor/test/headless-check.py`, unless another file is named.

| Attack | Holds against it | Check |
| --- | --- | --- |
| Writes to the desktop without a pause | Each app has its turn: one read of a client, then the next one. Once 4 ms are over, the next read waits until input, drawing and the heartbeat had theirs | `turns`, with 1, 4 and 40 programs |
| Makes windows, surfaces or objects without end, or shows very large pictures | A limit for each, for all of an app's processes and connections together. Past it that app is ended, and the log says why | `shares` |
| Many apps, each within its limits, are too much together | Where the compositor's own memory passes 8 GiB, or half of the computer's where that is less, the app that made it grow is ended, never a program of the desktop's | `shares` |
| Sends long lists of what to draw again or what is opaque | Bounded for a surface and for an app; the picture stays the same | `crowds`, `shares` |
| Never reads what it is sent | Kept for a while, then disconnected | `behind`, `asked_unread` |
| Opens connections, or holds descriptors, without end | A share for each process and app, and a reserve that no app gets | `connections`, `buffers_held` |
| Does not answer any more | Its windows are marked, and can still be moved from anywhere in them | `stuck` |
| Stands still because the memory guard paused it | Its windows stay, and what waits for it is bounded | `paused` |
| Holds the keyboard or the pointer | Only an open menu can, after the person's own press, and it ends with a press elsewhere. No other way is offered | `protocol`, `popup_grabs`, `popup_keyboard` |
| Stays in fullscreen | The person can always take it out, without the app | `modes` |
| Comes to the front by itself | Not without a token from the person's own press | `activation` |
| Lies over everything, or reads the screen | What does that is offered to the desktop's own programs alone | `sandboxed`, `shell` |
| Sends numbers that make no sense, or builds trees without end | Numbers are cut as they come in; 32 parents at most | `shares`, `surface_parents`, `popup_parents` |
| Makes a drawing fail | The next frame is drawn all the same | `faults` |
| The journal stands still | Nobody waits for it: lines are left out, and the log says how many | `turns` |
| Floods the portal, or puts a pipe where it reads a file | Other callers are answered; nothing waits for what is behind a name | `desktop/portal/test/check.py` (`flooded`), `cargo test` there |
| The portal is ended while an app keeps the screen on | It is started again and goes on with that | `desktop/portal/test/awake.py` (`goes_on`) |

The limits, and what real apps were counted with, are in the compositor's README, "What an app may have".

---

## 3. D85: running in the background, and starting at sign-in

### 3.1 What the system can check

**Refined by the owner (2026-12-17, recorded in [D85](../decisions/D085-no-app-runs-in-the-background-unseen.md)):** "The 'nothing runs unseen' rule doesn't apply to our own system apps, especially the Files app, as its such a core part of the DE." So our own system apps are left out of the background list and need no indicator, though the table in section 1.1 gives them app scopes like any other app. Proposed by the OS coordinator, not decided: "our own system apps" are the programs that ship inside the verified OS image, and nothing a user installs can be one; the list is then a fact of the image (their app ids, written by the build), not something an app can claim. Built so (D225 point 2, T519): the image holds the list as a file of its own, `/usr/lib/rouge/system-apps.list`, one app id a line, and the build refuses a list that does not match the apps in the image that declare they run without a window; it names Files alone today. Whether every first-party app in the image is exempt or only a named few (the owner named the Files app) is open under Q200. The other four guarantees still hold for them.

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
| envd restarting environments that were running | Yes, by design (CHECKED spec 05 line 172) | Shown in the same list, under the agent manager |

**Closed in the image (T2157; test G33).** At a sign-in none of these is read from a person's folders: container unit files (the image's and `/etc`'s only); temporary-file rules (the runtime folder's excepted); D-Bus service files in the data folder; the sound servers' settings. Flatpak's exported D-Bus services are read, after the image's, so an export cannot take the place of an image service. A person cannot turn lingering on for themselves; an administrator or the system can. Accounts that linger already stay so.

**Listed.** Units in the runtime folder, which are how the session works, with anything else the service manager has loaded from outside the image; autostart entries; the apps whose windows come back (D242); and whether the account lingers. G33 holds the manager's unit folders and the generators to a written list.

A sandboxed app can write none of the person's start places (F16). One that another app starts over D-Bus is not started "at sign-in", but unseen: 3.1 shows it as running in the background.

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
   - **The deadline (set 2026-12-28 by the desktop's coordinator, under D173, T2425):** 30 seconds without a turn of the compositor's loop while somebody is there, and 5 minutes with nobody there, so that a resting machine is not woken for it.
     - The compositor sets it at run time (`WATCHDOG_USEC=`), tried with a stand-in under systemd 259.
     - It was set after measuring, as proposed here before: the longest pause of the loop was 1.9 s, with the memory used up and swapping, and 0.8 s with 40 busy programs a core and the session's weights. This is from hosted machines that draw in software.
     - Not measured yet: a real sleep, and a graphics chip that is started anew. How it works is in [spec 34](34-session.md) and in the compositor's README.
   - **Do apps survive the restart?** Assume not. A Wayland client loses its connection when the compositor exits, and most toolkits then end the app (ASSUMED as general behaviour). KDE has worked on letting Qt apps reconnect to a restarted compositor: bug reports show Qt apps logging "Attempting wayland reconnect" after kwin_wayland crashed, and some clients still failing ([KDE bug 429087](https://bugs.kde.org/show_bug.cgi?id=429087), [KDE bug 503070](https://bugs.kde.org/show_bug.cgi?id=503070), read 2026-12-18); no general guarantee is documented. Our framework's apps could be built to reconnect (kit's choice); apps on other toolkits will close. That cost is why the owner's first sentence matters most.
   - **The escape listener of the earlier proposal** (a root service reading the keyboard that restarted the compositor while the reserved action was held) is no longer needed for the restart. Whether to keep a long press that restarts before the deadline is C10.
2. **An app that holds input devices itself (D173, O1).** What the base system can do, and what it cannot:
   - **Keyboards, mice, touchpads, touch screens:** no user process can open them, whatever its sandbox permissions, because they carry no `uaccess` rule (CHECKED `70-uaccess.rules.in`); their nodes are owned by root and the `input` group (ASSUMED from udev's default rules, not read). The compositor gets its descriptors from logind, which opens them itself (ASSUMED, logind's `TakeDevice`). So an app cannot grab them, and the reserved action on the keyboard, the touchpad and the touch screen stays the compositor's. This holds only while no user is in the `input` group: the account service must never add one (ASSUMED, check spec 26).
   - **Game controllers:** they carry `uaccess` (CHECKED), so an app allowed `input` can open one and take an exclusive grab. Once a grab is set, other readers of that device get no events (CHECKED `drivers/input/evdev.c`, `evdev_events`, read 2026-12-18), and `EVIOCREVOKE` acts only on the caller's own descriptor (CHECKED same file), so nothing short of ending the app lifts another process's grab. If the way back is given a controller button (Q99), an app can block that button on that controller; the keyboard's and touchpad's action still works. A BPF LSM rule that refuses `EVIOCGRAB` to apps might close this (ASSUMED possible, C8), at the cost of games that grab on purpose.
   - **Devices that report both as a controller and as a keyboard** (some controllers with a keyboard interface): if udev marks such a node as a joystick, it gets `uaccess` and its keys could be grabbed. ASSUMED to exist; check udev's input classification.
   - **Virtual input (`/dev/uinput`):** no app can reach it, and no program of the person's (T838, TESTED: an earlier check here missed that the controllers' package gave it to whoever is signed in). If an app is allowed it (N3), it can inject events, including the reserved action (harmless to D84) and keys typed into other apps (a security matter beyond D84), but it cannot stop the real keyboard's events from reaching the compositor.
   - **hidraw:** only 3D mice carry `uaccess` (CHECKED). An app reading a keyboard's hidraw node could see keystrokes but not stop them (ASSUMED); no rule gives it one.
   - **Raw USB:** an app with write access to a USB keyboard's node could detach the kernel's driver and take the keyboard away (ASSUMED from usbfs). Proposed: the USB permission's filter never covers input-class devices, and the USB portal never offers them (C11).
3. **Not a secure attention key.** Linux's SysRq-K kills everything on the current console, which is the compositor and so the session; most laptops have no SysRq key; it is a recovery tool, not "back to the desktop". Leave the SysRq setting as it is (value not checked).
4. **Honestly out of reach:** a kernel hang, a wedged GPU display engine, a firmware stall, a root process. After a kernel stop the machine restarts in 10 s (D157).

Virtual machines and remote desktops cannot pass the reserved action through (CHECKED D84 record).

---

## 6. Tests that try to break each guarantee

| Guarantee | In every build, in a VM, without a desktop | Only with the compositor (kit, or the lab) |
| --- | --- | --- |
| D88 | The library's own tests (`os/who`): each kind of holder by a real process, apps in their units, a file through the document portal, a disk that does not answer | The disk dialog on a desktop: the holder named, and no app told (T111) |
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

- **N1, out of memory, things with no window (D86): answered (D197, the owner, 2026-12-21: "Yes").** Agents and development environments are paused with the apps and listed in the same dialog, by name; nothing is ended without asking. The options not taken: left running within their own memory limits (spec 05); paused, and ended first without asking.
- **N2, out of memory, no answer (D86): answered (D197, "Yes").** Apps stay paused until the person answers, with the kernel's OOM killer underneath. The options not taken: the app using the most memory ended after a deadline; apps thawed after a deadline. What follows: the dialog must be answerable at the lock screen (the desktop's), and a machine left alone under pressure waits.
- **N3, virtual input devices (D84, D143): decided on 2026-12-22 ([D199](../decisions/D199-virtual-input-devices-stay-with-their-app.md)): an app allowed input devices may create virtual ones, they stay with the app that made them, and the first-launch dialog has no line for it. Not built. The record holds the owner's further question (why not an overlay only the app sees) and its answer, and what the first form costs (a controller turned into key presses no longer reaches a game). The history of the question:** Whether an app allowed input devices may also create virtual ones (`/dev/uinput`) and read controllers through hidraw. The lean put was a separate line in the first-launch dialog. The owner asked back (2026-12-21): "I'm not sure that's really needed. Steam will be in a flatpak, so games will run inside the same sandbox and will have access to the virtual devices inside the sandbox without steam needing to create outside the sandbox, right?"
  - What is so today: a virtual input device is not inside a sandbox. It is made in the kernel, for the whole machine, through one device file (`/dev/uinput`), and every program that can read input devices sees it, the compositor first: a virtual keyboard made by an app types into every other app. Flatpak has no narrower grant: at our version its input permission exposes `/dev/input` only, and its source says "raw and virtual input currently require --device=all" (CHECKED `common/flatpak-run.c`, 1.18.6). Steam's package on Flathub asks for all devices (CHECKED its metadata, read for the audit of T277).
  - What would make the owner's picture true, as the coordinator sees it, none of it built or tried: (a) our compositor never takes as a keyboard or a pointer a device that an app made, so a virtual device reaches only programs that read input devices themselves, which is what a game does with a controller; (b) an app's sandbox is shown its own virtual devices and the real devices approved for it (Q175), not all of `/dev/input`. With both, creating a virtual controller needs no line of its own.

### For the coordinator

- **C1:** seatd and logind both enabled: pick logind as the only seat and device owner (device ACLs for the active session follow logind; CHECKED spec 04 line 97 relies on logind ACLs).
- **C2:** Varlink or D-Bus for `rouge-who`: no longer asked, it is a library and not a service (section 1.2).
- **C3:** check first that pipewire-pulse records each client's PID; if not, the microphone path needs a fix before T110.
- **C4:** whether environments (the terminal, agents) may ask who holds a thing, and if so through envd with a reduced answer. There is no service to ask today (section 1.2); under D173 the answer is for the system, and nothing here decides it.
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
2. **`Identify`** (cgroup to subject, names and icons): not built. It was part of the service that is given up (section 1.2); T108 and T110 need the `Subject` in some form.
3. **Who holds a thing:** built as a library for folders on a disk (section 1.2); a file, a port, a lock and a device wait for a dialog that needs them (section 1.3).
4. **Memory guard:** PSI triggers, the freeze and the interface the dialog reads; the session's `memory.min` once the desktop's working set is measured; VM test D86's memory rows. Its contract goes to kit for the dialog. N1 and N2 are needed before the behaviour for environments and for no answer is built; the rest is not.
5. **Sandbox device policy** under O1: per-app overrides from `app.toml`, the device negation test, C11; the input-device checks of section 5 item 2 (no `uaccess` on keyboards, nobody in `input`); VM test D87's sandbox row and D84's device row.
6. **Capture monitor** on the PipeWire graph (after C3) **and the device watch** (fanotify or BPF, ALSA status, the fd walk); VM test D87. Publishes the list T110 reads.
7. **Running-apps view and autostart list:** user manager + envd + the compositor's window table + status icons; ending apps with neither; our Background backend with the sign-in dialog; the sign-in list instead of `xdg-desktop-autostart.target`. T108 reads it.
8. **Compositor watchdog contract:** the user unit's settings, the ping rule, the restart limit (C10); VM test D84's watchdog row, which first checks that the watchdog works in a user unit. T107 depends on the ping contract.
9. **Measurements:** I/O (C6), GPU per driver (C7), the guard's limits with T085, the watchdog's deadline once there is a desktop.

---

## 9. Not checked

- Flatpak's scope name and the `.flatpak-info` cross-check in Flatpak 1.18.6's and the portal's source (relied on spec 03).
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
- `SO_PEERPIDFD` in our kernel; that Flatpak does not expose `/run/rouge` to apps.
- The `uaccess` rules were read on systemd's main branch, not at 261.5.
