# 32. The guarantees to the user: what the base system provides

Status: **a proposed design, not decided and not built** (2026-12-18, tasks T114 and T113). The five guarantees themselves are decided by the owner (D84 to D88, kept in [15-desktop-guarantees.md](15-desktop-guarantees.md)). Everything below is a proposal written by a delegated agent and read by the OS coordinator, who checked on the lab desktop that seatd and logind are both active, that systemd-oomd is active, that gamemode's user service is enabled, and that the image's security modules are `lockdown,capability,landlock,selinux,bpf,ima`. Claims marked ASSUMED are not checked. The questions in section 7 are open: the owner's are in the owner's inbox on task T114.


Design for tasks T114 and T113. Read-only design, 2026-12-17/18. Not a decision: what is proposed here is for the OS coordinator, and the questions in section 7 are for the owner or the coordinator.

Marks: **CHECKED** (with where), **ASSUMED** (not checked; to check in the step named). "Image" means `os/elements/rouge/system.bst` at commit 3dd7a63 with freedesktop-sdk 26.08.6 (junction ref `c5c56baf`, matched by the local checkout `build/fdsdk-src`, `git describe` = `freedesktop-sdk-26.08.6`). "Units report" means the CI report `enabled-units-rouge-x86_64.txt` from run 50008435163 (under the gitignored `build/perf-review/`).

The owner's words, quoted from the records: D84 "they can NEVER get stuck in an app"; D85 "A user can never be surprised of 'oh there were 10 apps starting at login and running in the background'"; D86 "A single app should never be able to crash or take over the DE. The DE itself always takes priority"; D87 "An app should never be able to silently listen without the user seeing it in some way"; D88 "We should never present dialogs like X port is already in use or Y file is in use and cant be deleted without also naming the responsible app." No reasons beyond these are given here for the owner's decisions.

---

## 0. What is in the image today, for these five

| Piece | In the image? | Where checked |
| --- | --- | --- |
| systemd 261.5 (logind, user manager, oomd) | Yes | CHECKED `system.bst:47`; version `build/fdsdk-src/elements/include/systemd.yml:10` (`v261.5`); BPF framework on for x86_64/aarch64 `_private/systemd-base.bst:65-66,108` |
| systemd-oomd | Enabled, watches nothing (on branch base/memory: a user's `app.slice` only, section 2.1) | CHECKED units report lines 8, 28, 47; T085 goal: "systemd-oomd runs but no group is set for it to watch" |
| zram, swap | None in use; zram built as a module (on branch base/memory: zram swap at start, section 2.2) | CHECKED T085 goal (lab, 2026-12-17); `fdsdk-config.sh:2413-2419` |
| PSI (pressure stall information) | Built | CHECKED `fdsdk-config.sh:2465` |
| PipeWire 1.6.11, pipewire-pulse | Yes, user sockets enabled | CHECKED `system.bst:64` (`vm/config/pipewire.bst`); version `_private/pipewire-base.bst:155`; units report lines 73-74, 78-79 |
| WirePlumber 0.5.19 | Yes, wanted by pipewire.service | CHECKED `pipewire-daemon.bst:25`; `wireplumber.bst:33`; units report lines 76-77 |
| libcamera in PipeWire | Enabled; the LD_PRELOAD shim `pipewire-v4l2` disabled | CHECKED `_private/pipewire-base.bst:53-54`. The V4L2 SPA plugin itself: ASSUMED on (not disabled in the options) |
| Portal frontend 1.22.1 (Camera, Background, ScreenCast...) | Yes; no backend of ours yet | CHECKED `system.bst:57`; version `_private/xdg-desktop-portal-base.bst:64` |
| Flatpak 1.18.6, bubblewrap 0.13.1, xdg-dbus-proxy | Yes (our patched Flatpak on branch base/flatpak, T091) | CHECKED `system.bst:25`; `bubblewrap.bst:23`; T091 log 2026-12-18T00:15Z |
| rtkit (real-time priority on request) | Enabled | CHECKED units report line 25 |
| seatd | Enabled, beside logind | CHECKED units report line 26; `system.bst:66` |
| gamemode daemon | Enabled as a user service | CHECKED `system.bst:28`; units report line 71 |
| sudo | In the image | CHECKED `system.bst:46` |
| util-linux 2.42 with `lsfd`, `lslocks` | Yes, by the element's rules (orphans included) | CHECKED `components/util-linux.bst` (include-orphans, excludes only libs and vm-tools), `_private/util-linux-base.bst:181`; not checked in a file listing |
| `ss` (iproute2, sock_diag) | Yes | CHECKED `system.bst:32` |
| `fuser`/`lsof` (psmisc, lsof) | No element in freedesktop-sdk | CHECKED `ls elements/components` (no psmisc, no lsof) |
| fanotify, BPF LSM, sched_ext | Built in the kernel config | CHECKED `fdsdk-config.sh:1642-1643, 2384-2385`. Whether `bpf` is in the active LSM list: ASSUMED not (not checked) |
| snd-aloop, snd-dummy, uhid (for tests) | Modules | CHECKED `fdsdk-config.sh:1037, 1056, 1334` |
| A desktop session (compositor, shell) | No | CHECKED task brief; spec 02 |

---

## 1. The central piece: "who is this?" and "who holds this?"

All five lean on one thing: turning a process into **a subject the user knows**. D85 needs it for the indicator, D86 to know what to slow or end, D87 to name who records, D88 to name who holds, D84 to know what is in front.

### 1.1 The rule: the cgroup names the subject

Every process the user can meet sits in a cgroup whose name says what it is. This is already true or cheap to make true:

| Process | Its cgroup | Subject | Status |
| --- | --- | --- | --- |
| A Flatpak app and its helpers | `.../user@UID.service/app.slice/app-flatpak-<appid>-<n>.scope` | app `<appid>` | CHECKED in spec 03 line 203 (Flatpak's scope name); not re-checked in Flatpak's source. Cross-check: `/proc/<pid>/root/.flatpak-info`, the same file the portal frontend reads to identify a caller (ASSUMED: upstream `xdp-app-info-flatpak.c`, not fetched) |
| Our own host apps (settings, file manager) | `app-<appid>-<random>.scope` or `app-<appid>@<random>.service` | app | CHECKED upstream naming, systemd.io "Desktop Environments", fetched 2026-12-17: "the app ID can be reliably parsed out of the app's cgroup" |
| Compositor, shell, portals, PipeWire, the user bus | `.../user@UID.service/session.slice/<unit>` | the desktop (or a named part of it) | Proposed; `session.slice` is "only processes essential to run the user's graphical session" (CHECKED systemd.io, same page) |
| An agent's or a developer's environment | envd's slice per environment under the user's slice | environment, named by envd | CHECKED spec 05 line 158 ("Each environment is a systemd slice ... under its user's slice"); the name is envd's to give |
| A system service | `system.slice/<unit>.service` | system service, named by its unit | Proposed |
| Another user's process | `user-<otheruid>.slice/...` | "another person on this computer" | Proposed |
| Kernel threads, `init.scope` | root cgroup / `init.scope` | the system itself | Proposed |

Why the cgroup and not the process name: a process cannot leave its cgroup without the service manager's help, and sandboxed apps cannot reach the service manager (Flatpak filters the session bus; CHECKED spec 03 line 55). Host-side user processes are all ours, because there is no host terminal (CHECKED vision pillar 6, `00-vision.md:16`). So the name is trustworthy enough. Flatpak Next plans the same thing upstream as a `systemd-appd` service (CHECKED spec 03 line 96, itself marking its status unverified); our interface should be easy to put on top of it later.

### 1.2 The interface: one small service, `rouge-who`

A system service, socket-activated, running as root with only `CAP_SYS_PTRACE` and `CAP_DAC_READ_SEARCH` (needed to read other users' and services' `/proc/<pid>/fd`). Varlink on `/run/rouge/who.socket`, like the account service's userdb socket (spec 26 section 9). A Rust client crate is the library everyone links; a small command `who-holds` wraps it. Two calls:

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
                         | "lock (shared|exclusive)" | "mounted" | "inhibits sleep|shutdown",
           pids: [...] }   # pids only for the caller's own processes
```

How each target is answered, all with what Linux has:

- **File or folder:** walk `/proc/*/fd`, `/proc/*/map_files`, `cwd` and `root`, match `(st_dev, st_ino)` (what `lsfd` does; CHECKED `lsfd` is in the image, above). A folder also matches any fd beneath it. Files opened through the document portal show the portal as holder; the service then looks the path up in the document store and searches for fds on `/run/user/<uid>/doc/<id>/...` to find the real app (ASSUMED feasible; few cases, since apps reach `~/user` directly, D26).
- **Mount point or disk (eject):** the same walk under the mount, plus mounts held in other mount namespaces (`/proc/*/mountinfo`). The account service already does this at sign-out and names the holders (CHECKED spec 26 line 194, "they are named in each sign-out's log line and reply, `holders`"): share that code.
- **Port:** `NETLINK_SOCK_DIAG` (`inet_diag`) gives the socket's inode and owner for a port (CHECKED `ss` uses it and is in the image), then the fd walk maps the inode to processes. Flatpak apps share the host's network namespace (CHECKED spec 03 line 84), so their sockets are visible. A rootless container's published port is held on the host by its `pasta` process (ASSUMED); its cgroup or envd maps it to the environment.
- **Device:** the fd walk by `st_rdev`. For sound and camera devices the holder is usually PipeWire; the service then asks the capture monitor (section 4.2) which client uses that device, so the answer is the app, not "PipeWire".
- **Lock:** `/proc/locks` gives PID and inode for POSIX and flock locks (what `lslocks` reads); OFD locks show PID -1 there, so the fd walk finds the holder (ASSUMED from the kernel's documented behaviour).
- **Sleep and shutdown blockers:** logind's inhibitor list carries a PID with a "who" string the caller wrote (ASSUMED from logind's D-Bus documentation, not fetched): the service names the subject from the PID, not from that string.

**Who may ask what** (from `SO_PEERCRED`, as spec 26 section 18.4 proposes for the account service):

- A user's host processes (the shell, the file manager, our tools): full answers about that user's own processes; system services by name; other users' processes only as "another person on this computer".
- A sandboxed app (the app framework's T111 path): name and icon only, and only for a target the app itself can see or was just refused. Exposure to apps is an owner question (O6).
- Environments (the terminal's "command line", agents): through envd, which proxies a reduced answer (coordinator question C4).
- System services (logs): full answers; they write the subject's `name` and `id` into their log line.

**When there is no app to name (Q203):** the service never returns just "busy". It returns one of:

| kind | What the message says (proposed wording, for the owner, O7) |
| --- | --- |
| `desktop` | "The desktop is using it" plus the part ("the sound service", "the file manager's preview") |
| `system` | "A system service is using it: Printing (cups)". Names come from a small table shipped in the image for every unit we ship (we ship all units: no package manager), falling back to the unit's `Description=` |
| `environment` | "The development environment 'web' is using it" / "Agent 'Refactor' is using it" (envd's name) |
| `other-user` | "Another person signed in on this computer is using it" |
| `kernel` | What the kernel uses it for: "the system is using this disk for swap", "it is mounted as ..." |
| `gone` | "It was in use a moment ago and is free now: try again" |
| `unknown` | "Could not find what is using it" plus `detail` (executable and PID), never empty |

**What it deliberately does not do:** no notification stream (the indicators read their own sources, sections 3 and 4, and call `Identify` to name); no killing or freezing (the shell and systemd do that); no history; no reading of application-level lock files (`.~lock.*#`, browser profile locks), which are the app's own business; no network-namespace walking beyond the host's and envd's answer; no caching of answers (each call walks `/proc` at that moment; cost to measure, ASSUMED tens of milliseconds on a desktop).

**What it cannot fix:** a third-party program's own message ("Address already in use" from a tool in a container, a GTK app's dialog). The desktop cannot rewrite those (CHECKED as the desktop coordinator's reading in D88). What we can do: every message our own code shows goes through `Holders`; our command-line tools add the line; our services log it.

Note on Linux semantics, for the Q203 list of cases: deleting or renaming an open file **succeeds** on Linux, so "file in use, can't delete" mostly does not arise. The real cases are: eject or unmount (`EBUSY`), a port (`EADDRINUSE`), an exclusive device (`EBUSY`), a file lock (`EAGAIN`), a document an app marks as open elsewhere, and sleep or shutdown held by an inhibitor. (ASSUMED from POSIX and kernel behaviour; uncontroversial.)

---

## 2. The session layout (D86, and the base for D85)

### 2.1 Layout

Proposed, all from systemd's standard slices (CHECKED upstream unit files fetched 2026-12-17: `session.slice` has `CPUWeight=100`, `background.slice` `CPUWeight=30`):

```
user.slice
 └ user-UID.slice                         MemoryLow= (protects the session's reserve)
    ├ user@UID.service  (user manager)     Delegate= + io; OOMScoreAdjust lower (system drop-in)
    │  ├ session.slice                     CPUWeight=1000, IOWeight=1000, MemoryMin=<measured>, not oomd-managed
    │  │   compositor.service, shell.service, portal frontend + our backends,
    │  │   pipewire, wireplumber, the user bus, capture-monitor, rouge-who client side
    │  ├ app.slice                         CPUWeight=100, ManagedOOMMemoryPressure=kill
    │  │   app-flatpak-<id>-<n>.scope      one per app instance; memory.oom.group=1
    │  └ background.slice                  CPUWeight=30 (our deferred jobs: indexing, thumbnails)
    └ envd's environments (agents, dev)    CPUWeight below app.slice, MemoryHigh/Max, TasksMax,
                                           ManagedOOMMemoryPressure=kill (spec 05 line 158)
```

- The compositor and shell are user services in `session.slice`, with `Restart=on-failure` and a watchdog (section 5). This is what the desktop side needs first (step 1 of section 10).
- The compositor asks rtkit for real-time priority on its input and display thread (rtkit CHECKED enabled; that mutter does this: ASSUMED). A user service cannot be given capabilities, so rtkit is the route.
- `memory.min` protects only if every ancestor also carries protection, so `user-UID.slice` and `user@UID.service` get it by system drop-ins (ASSUMED from the cgroup v2 documentation).
- The user manager delegates `pids memory cpu` by default, not `io` (ASSUMED from `user@.service` upstream; check). `IOWeight` in user units needs `io` added.
- **CHECKED in a VM (T085, 2026-12-18):** `user@.service` has `Delegate=pids memory cpu`, `TasksMax=infinity`, `OOMScoreAdjust=100`; `user-UID.slice` gets `TasksMax` 33% of the kernel's limit (10350 in a 4 GiB VM); cgroup2 is mounted with `memory_recursiveprot`; the user manager's standard slices exist (`session.slice` `CPUWeight=100`, `app.slice` 100, `background.slice` 30); no oomd drop-in ships in freedesktop-sdk; on aarch64 the active LSMs are `lockdown,capability,landlock,bpf,ima`.
- `IOWeight` only works with the BFQ scheduler or the `io.cost` controller; NVMe usually runs `none`, where weights do nothing (ASSUMED). So I/O priority needs either BFQ or `io.cost` set up: measure first (C6).

### 2.1.1 What is built (T085, branch base/memory, 2026-12-18; not on main)

Element `rouge/memory.bst`, every number a named setting with its source in the file:

- `session.slice` (user drop-in `session.slice.d/50-rouge.conf`): `CPUWeight=1000`. No `ManagedOOM*` setting on it or on any ancestor, so systemd-oomd can never choose it. `MemoryLow`/`MemoryMin` left off: the value must be the desktop's measured working set; the stand-in kept answering without it (2.2). `IOWeight` left off (no `io` delegation, C6).
- `app.slice` (`app.slice.d/50-rouge.conf`): `CPUWeight=100`, `ManagedOOMSwap=kill`, `ManagedOOMMemoryPressure=kill` at 30% for 10 s (2.2), `TasksMax=25%` of the system's tasks, so the session keeps room under the user's 33%.
- Each app's scope (`app-.scope.d/50-rouge.conf`, which applies to every `app-*.scope`): `TasksMax=4096` (chosen, not measured).
- `background.slice`: upstream as it is (`CPUWeight=30`); not watched by oomd.
- Not built: `OOMScoreAdjust` per app (whether a scope takes it was not checked), the protection chain on `user.slice`, `user-UID.slice` and `user@.service`, environments' slices (envd, spec 05).

**For the desktop side:** install the compositor, the shell, and the desktop's own helpers as **user services with `Slice=session.slice`** (a user unit's default slice is `app.slice`, which oomd may end); launch every app in its **own scope `app-<launcher>-<app id>-<n>.scope` in `app.slice`** (Flatpak already does), never in `session.slice`; put deferred work in `background.slice`.

**How a shell learns that an app was ended for memory (answers the ASSUMED point in 2.2, item 4; CHECKED in the VM):** the scope's `Result` becomes `oom-kill` (also after a kernel OOM kill, so the result alone does not say who); systemd-oomd's journal says `Marked <cgroup> for killing due to ...` with the reason (memory pressure, or memory and swap above 90%); the user's manager logs for the unit `app-….scope: systemd-oomd killed N process(es) in this unit.` After a kernel OOM kill the manager logs a different line and the kernel logs `Out of memory: Killed process`. So a shell watching the user manager over D-Bus sees the unit fail with `oom-kill`, and reads the manager's journal entry for that unit (`USER_UNIT=`) to tell oomd from the kernel.

### 2.2 Under memory pressure (ties to T085 and T086)

Order, proposed:

1. **zram absorbs** (T085: a zram device, `zswap` off, swappiness chosen from measurement). Disk swap behind it later (T086, D165). systemd-oomd's own manual: swap is "highly recommended"; without it "the system can livelock sooner" (CHECKED man page fetched 2026-12-17).
2. **systemd-oomd ends one whole app** when pressure in `app.slice` or an environment's slice stays above a limit. Only descendants of units set to `kill` are candidates (CHECKED same man page), so nothing in `session.slice` can ever be chosen. Within that, oomd picks by its own ranking (not stated on the page; ASSUMED "most reclaim"). To make agents and windowless apps go first, envd's slices get a lower limit than `app.slice`; whether `ManagedOOMPreference=avoid` works on user-owned cgroups (to protect the app in front) is ASSUMED not, to check.
3. **The kernel's OOM killer** is the last resort. The session's processes get a lower `oom_score_adj` than apps: a system drop-in lowers `user@.service`'s value, and the launcher raises each app's (raising is allowed to a user; lowering is not; ASSUMED from kernel rules).
4. **The user is told.** A kill by oomd ends the app's scope; the shell sees the unit end (user manager's D-Bus) and says "<App> was closed because the computer ran out of memory". How the shell knows it was oomd (unit result `oom-kill` or oomd's journal entry) is ASSUMED, to check. Whether to ask first is owner question O3.

### 2.2.1 Measured (T085, 2026-12-18)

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
- **Chosen:** zram 100% of memory (at most 16 GiB), zstd, priority 100, zswap off, swappiness 100, page-cluster 0; oomd on `app.slice` at 30%/10 s plus its swap rule (90%). Sources: the kernel's `admin-guide/sysctl/vm` (read 2026-12-18: "values beyond 100 can be considered" for zram; "zero disables swap readahead"); zram-generator's example file (read 2026-12-18: default size min(ram / 2, 4096 MiB)); `oomd.conf(5)` and `systemd.resource-control(5)`, systemd 263 pages (read 2026-12-18); CachyOS's settings (section 1.5 of [24](24-performance.md)).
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
| Leaks memory / fork bomb | `memory.min` on the session; oomd ends the app; `TasksMax` on app scopes (proposed: a `app.slice` drop-in) |
| Floods the disk | `io.cost` or BFQ weights (to set up, C6) |
| Hogs the GPU | Partly: context priority where the driver has it (2.3) |
| Grabs the keyboard below the compositor (`EVIOCGRAB` on `/dev/input`) or injects input (`/dev/uinput`) | Only if the app has `--device=all` or `--device=input`: denied by the sandbox policy (section 4.3, O1), and optionally by a BPF LSM rule (section 5) |
| Raises its own priority | gamemode (review, C5); rtkit's per-user limits (ASSUMED) |
| Wayland floods, frozen client, grabs | Compositor's part (kit, T109) |

---

## 3. D85: running in the background, and starting at sign-in

### 3.1 What the system can check

"Running in the background" = **a subject with live processes and no mapped window**, after a grace period (the portal frontend waits one extra pass, 5 s, before acting; CHECKED `background.c` at 1.22.1, fetched 2026-12-17). Subjects are the ones of section 1: an app (all instances), an environment (agents and dev environments), and nothing else (the desktop's own services are not "apps").

Sources:

- **Processes:** the user manager's units under `app.slice` (D-Bus `org.freedesktop.systemd1` on the user bus, `UnitNew`/`UnitRemoved`), named through `Identify`. This catches every way an app can start, D-Bus activation included, since `flatpak run` always makes its scope (ASSUMED; test it).
- **Environments:** envd's `List()` (spec 05 section 5).
- **Windows:** the compositor's own window table, keyed by app id. For Flatpak apps the compositor knows the id from the Wayland security context Flatpak attaches (ASSUMED that Flatpak 1.18 sets `wp_security_context_v1` when offered; check).

The **source of truth the shell's indicator reads** is a small session service (or a module of the shell) that joins those three; the shell draws it. The portal frontend already computes a narrower version for Flatpak only (it lists instances, asks our backend's `GetAppState` which apps have windows, publishes `BackgroundApps`, and SIGKILLs an app whose background permission is "no"; CHECKED `background.c` 1.22.1). We write that backend (spec 03 line 28), so its answers come from the same compositor table; the portal's kill decides policy, and our list decides what is shown.

### 3.2 What starts at sign-in, and who may make it happen

Ways something could start at sign-in, and what holds:

| Way | Today | Proposed |
| --- | --- | --- |
| Background portal `RequestBackground(autostart=true)` | Writes `$XDG_CONFIG_HOME/autostart/<id>.desktop` with `X-XDP-Autostart=<id>` (CHECKED `background.c` 1.22.1), i.e. `~/config/xdg/config/autostart/` (CHECKED spec 03 line 158) | The only way. Our Background backend asks the user at that moment (O4) |
| systemd's XDG autostart generator | Runs those files only if the session starts `xdg-desktop-autostart.target` (CHECKED systemd.io) | Do **not** start that target. A session step reads the autostart folder, shows the list, and starts only entries carrying `X-XDP-Autostart` that match an installed app; anything else is shown as "not started: unknown" |
| User systemd units in `~/config/xdg/config/systemd/user` | A standard user unit path (ASSUMED) | Apps cannot write there (`~/config` is not in the sandbox, CHECKED spec 03 section 5); agents cannot either (vision). A sign-in check lists any unit found there in the same list |
| envd restarting environments that were running | Yes, by design (CHECKED spec 05 line 172) | Shown in the same list, under the agent manager |
| D-Bus activation by another app | Possible for exported names | Not "at sign-in", but it starts an app unseen: caught by 3.1 as background |

Who allows it: the user, per app, through the Background portal's permission (stored in the portal permission store, spec 03 section 5). Owner question O4 is whether that may default to yes under the first-launch dialog (D143) or must be asked at the moment.

---

## 4. D87: the camera and the microphone

### 4.1 The path that makes use visible

- **Camera:** apps get it only through the Camera portal, which hands back a PipeWire connection where "the camera nodes are available" (CHECKED portal docs fetched 2026-12-17). PipeWire reaches the device through libcamera or V4L2 (CHECKED libcamera enabled). No app opens `/dev/video*`.
- **Microphone:** there is no microphone portal (CHECKED: none in the portal docs; spec 03 line 85 "a microphone portal is planned"). Apps reach it through the PulseAudio socket (served by pipewire-pulse) or the PipeWire socket. Both end in the PipeWire graph. No app opens `/dev/snd/pcm*c`.
- **Bluetooth headsets** go through PipeWire's BlueZ plugin (CHECKED `pipewire-daemon.bst:12-13`).

### 4.2 The indicator's source of truth: the capture monitor

A small user service in `session.slice`, watching the PipeWire registry (or a WirePlumber Lua script: WirePlumber is built with Lua, CHECKED `wireplumber.bst:25`):

- "In use" = a stream node (`Stream/Input/Audio` or `Stream/Input/Video`) that is running and linked to a capture source (`Audio/Source`, `Video/Source`); monitors of outputs are not the microphone (ASSUMED media classes; check against 1.6.11).
- The client is named by the PID PipeWire's server records from the socket's peer credentials (`pipewire.sec.pid`; ASSUMED property name, not on the module-access page fetched today), then `Identify`. Never by the client's self-declared `application.name`. PipeWire marks direct Flatpak clients with `pipewire.sec.flatpak` and `pipewire.access.portal.app_id` (CHECKED docs.pipewire.org module-access, fetched 2026-12-17). For clients through pipewire-pulse, that the PID is recorded per client: ASSUMED, to check first (C3).
- It publishes, on the user bus, the list `{subject, device kind: camera|microphone, since}`. The shell's indicator (T110) reads only this.

**Backstop, so the guarantee does not rest on every path going through PipeWire:** a root service marks every capture device node with fanotify (`/dev/video*`, `/dev/snd/pcmC*D*c`, and USB video-class devices under `/dev/bus/usb`) and reads ALSA's per-substream status (`/proc/asound/card*/pcm*c/sub*/status`, which carries the owner PID; ASSUMED from kernel source). Any opener other than the session's PipeWire is reported to the capture monitor with its subject, and the indicator shows it. fanotify is built (CHECKED); marking device inodes on devtmpfs is ASSUMED to work, to prove first.

### 4.3 What the sandbox must deny

- `--device=all` for every app (20% of Flathub apps ask for it, CHECKED spec 03 line 73): it gives `/dev/video*`, `/dev/snd`, `/dev/input`, `/dev/uinput` and raw USB. A global override cancels it, keeping `--device=dri` (whether a device negation in the global override cancels an app's own request, as it does for filesystems: ASSUMED, test like spec 03's proof step 3).
- `--device=input` and `--device=usb` the same, for D84 (grabs) and raw USB cameras.
- `--allow=bluetooth` (raw Bluetooth sockets could open a headset's audio link outside PipeWire; ASSUMED).
- What breaks: apps that read the camera only through V4L2 (some video-call apps), games that read controllers through evdev, Steam. That is owner question O1.
- The microphone alone must be blockable (D143, CHECKED spec 03 line 182): a WirePlumber rule per app on capture nodes does it, on the same graph the monitor reads.

### 4.4 What remains outside

- An environment given a capture device by envd: envd never passes one by default; if the user grants it, the backstop names the environment.
- A root process: out of reach in principle; ours only, and none of ours capture.
- Screen capture: the compositor makes every captured frame, so it is its own source of truth (kit); location goes through geoclue (only its library is in the image, CHECKED portal deps). Whether they get the same indicator is owner question O8.

---

## 5. D84: what the base system adds beyond the compositor

The compositor handles the reserved action first (kit, T107). The base system covers the case where the compositor itself is the problem:

1. **A compositor watchdog.** The compositor is a user service with `WatchdogSec=` and pings from its main loop; it reports its input thread's heartbeat separately. systemd restarts it if it stops pinging. Restarting a Wayland compositor ends the session's windows (apps lose their connection; ASSUMED no session-recovery support in our compositor). When to restart is owner question O2.
2. **An escape listener below the compositor.** A small root service reads the keyboards' evdev nodes without grabbing them. When the reserved action is held for a long press **and** the compositor's heartbeat is stale, it restarts the compositor (and the shell); otherwise it does nothing (the compositor handles the action). This works while the kernel and the input drivers run. It does not work if something grabs the keyboard exclusively (`EVIOCGRAB`): hence section 4.3's denial and, optionally, a BPF LSM rule allowing `EVIOCGRAB` and `/dev/uinput` only to the compositor and this service (BPF LSM built, CHECKED; whether it can be made active under our lockdown and LSM list: ASSUMED, C8).
3. **Not a secure attention key.** Linux's SysRq-K kills everything on the current console, which is the compositor and so the session; most laptops have no SysRq key; it is a recovery tool, not "back to the desktop". Leave the SysRq setting as it is (value not checked).
4. **Honestly out of reach:** a kernel hang, a wedged GPU display engine, a firmware stall, a root process. After a kernel stop the machine restarts in 10 s (D157).

Virtual machines and remote desktops cannot pass the reserved action through (CHECKED D84 record).

---

## 6. Tests that try to break each guarantee

| Guarantee | In every build, in a VM, without a desktop | Only with the compositor (kit, or the lab) |
| --- | --- | --- |
| D88 | A test Flatpak from the signed repository made inside the test (as T091's tests do, CHECKED T091 log 23:49Z) opens a file, binds a port, takes flock/POSIX/OFD locks and holds a mount busy; `who-holds` must name the app for each; also a system service holder, a second user's holder, a holder that exits mid-query (`gone`), a rootless Podman container's published port; a sandboxed caller gets name and icon only | The file manager's eject and the framework's dialog (T111) |
| D85 | A windowless test Flatpak is listed as background within the grace period; an app started by D-Bus activation is listed; `RequestBackground(autostart)` writes the file and it appears in the sign-in list; a planted autostart file without `X-XDP-Autostart` and a planted user unit are shown as unknown and not started | Indicator shows; closing the last window moves the app to the indicator (T108) |
| D86 | Layout check (weights, `memory.min`, oomd watching `app.slice`, `oomctl`); a memory hog app in a small VM with zram: oomd ends the hog's scope, a stand-in `session.slice` service survives and its wake-up latency stays under a bound; a CPU hog on every core with the same latency bound; a fork bomb stops at `TasksMax` | Frame times under hostile apps (T109); GPU hog per driver on the lab |
| D87 | PipeWire with a virtual source (`snd-aloop`/`snd-dummy`, CHECKED as modules) and a test app recording through the pulse socket and through PipeWire: monitor names it; a root test process opening the ALSA capture node directly: backstop names it; an app whose manifest asks `--device=all` sees no `/dev/video*`, `/dev/snd`, `/dev/input` inside | Indicator within a frame or two, over a full-screen app (T110) |
| D84 | A stand-in "compositor" unit is frozen (`SIGSTOP`); the long press injected through `uhid` (root test): the stand-in is restarted within the bound; not restarted when alive; a sandboxed app cannot open `/dev/input` or `/dev/uinput` | The action over full screen, locked pointer, grab and a frozen app (T107); a frozen real compositor in QEMU |

All rows in the first column fit the existing QEMU test suites (D14) and need no lab time.

---

## 7. Questions

### For the owner

- **O1 (D84, D86, D87): may an app open devices directly?** (a) Never: camera only through the portal, microphone only through the sound service, no raw input or USB; some video-call apps and games that read controllers directly break, Steam among them. (b) Off by default; a per-app switch in the first-launch dialog (D143), saying that the app can then reach the camera, the microphone and the keyboard without passing the system; the system still shows camera and microphone use (backstop) but cannot promise the way back to the desktop against that app. (c) As the app's manifest asks. **Recommendation: (a) now, (b) only if a needed app cannot work otherwise,** with controllers given a narrow path later.
- **O2 (D84): when the desktop itself stops answering, may the system restart it, closing the open apps' windows?** (a) Automatically after a stall of a few seconds. (b) Only when the user holds the reserved action. (c) Never; the user restarts the computer. **Recommendation: (b),** plus automatic restart after a crash.
- **O3 (D86): when memory runs out, what happens to the app chosen?** (a) It is ended at once and the user is told after. (b) It is paused and the user asked; ended if no answer in a few seconds. (c) Every app is paused and the user picks which to quit, as macOS's "out of application memory" window. **Recommendation: (a) for agents and apps with no window, (b) for an app with a window.**
- **O4 (D85): how does an app get to start at sign-in?** (a) It asks; the first-launch dialog's default yes covers it (D143). (b) It asks; the system asks the user at that moment, default no. (c) Only the user can add it, in Settings. **Recommendation: (b).**
- **O5 (D85): may an app keep running after its last window closes?** (a) Yes, any app, always shown in the indicator. (b) Only with the background permission; others are ended when their last window closes (the portal can already do this). **Recommendation: (b),** shown in the indicator either way.
- **O6 (D88): may an app learn which other app holds something?** (a) Yes, name and icon, for something it can see or was just refused. (b) No; only the system's own dialog names it. (c) Yes, with full detail. **Recommendation: (a).**
- **O7 (D88, Q203): when no app holds it, is a plain name for the system part acceptable** ("the printing service", "another person signed in", "the system is using this disk for swap"), with technical detail behind "more information"? (a) Yes. (b) Always the technical name. **Recommendation: (a).**
- **O8 (D87, Q202): do screen recording and location get the same indicator?** (a) Both. (b) Screen recording only. (c) Neither. **Recommendation: (a).**

### For the coordinator

- **C1:** seatd and logind both enabled: pick logind as the only seat and device owner (device ACLs for the active session follow logind; CHECKED spec 04 line 97 relies on logind ACLs).
- **C2:** Varlink or D-Bus for `rouge-who` (recommend Varlink, as userdb).
- **C3:** check first that pipewire-pulse records each client's PID; if not, the microphone path needs a fix before T110.
- **C4:** how environments (the terminal, agents) ask `who-holds`: through envd, reduced.
- **C5:** gamemode in the image: keep, configure, or drop.
- **C6:** I/O priority: BFQ or `io.cost`, chosen from a measurement.
- **C7:** GPU priority per driver: a measurement task on the lab machine (a few minutes per run).
- **C8:** whether to activate the BPF LSM for the grab and uinput rule.
- Q99, Q200 to Q203 renumbering stays as decided in T114.

---

## 8. Order of work

1. **Session layout** (no desktop needed): system drop-ins for `user-.slice` and `user@.service`, `session.slice`/`app.slice` drop-ins, oomd on `app.slice`, `TasksMax`; with T085's zram. VM test D86 rows. **The desktop needs this first:** the unit names and slices to install the compositor and shell as user services.
2. **`rouge-who`, `Identify` only:** cgroup to subject, names and icons from the user's Flatpak exports. **The desktop needs this second:** the `Subject` shape, to build T108 and T110 against a fake.
3. **`Holders`** for files, mounts, ports, locks, devices; `who-holds` command; VM test D88 (needs T091's test repository).
4. **Sandbox device policy** after O1: global override, test D87's sandbox row and D84's.
5. **Capture monitor** on the PipeWire graph (after C3), then the fanotify/ALSA backstop; VM test D87. Publishes the list T110 reads.
6. **Running-apps view and autostart list:** user manager + envd + the compositor's window table; our Background backend; the sign-in list instead of `xdg-desktop-autostart.target`. T108 reads it.
7. **Compositor watchdog contract and escape listener;** VM test D84. T107 depends on the heartbeat contract.
8. **Measurements:** I/O (C6), GPU per driver (C7), oomd limits with T085.

---

## 9. Not checked

- Flatpak's scope name and the `.flatpak-info` cross-check in Flatpak 1.18.6's and the portal's source (relied on spec 03).
- `pipewire.sec.pid` and pipewire-pulse's per-client PID; the media classes in 1.6.11; WirePlumber 0.5.19's default rules for Flatpak clients (the fetched page shows an example granting Flatpak clients "rx" only).
- That a device negation in Flatpak's global override cancels an app's `--device=all`.
- fanotify on device nodes; ALSA's `owner_pid` in the status file.
- oomd's victim ranking, `ManagedOOMPreference` on user cgroups. (How a kill is reported: CHECKED, section 2.1.1.)
- `OOMScoreAdjust` on scopes (`user@.service`'s delegated controllers: CHECKED, 2.1); the I/O scheduler on our NVMe machines.
- GPU context priority per driver; whether Flatpak sets the Wayland security context.
- The active LSM list and the SysRq setting on x86_64 (aarch64 VM, 2026-12-18: LSMs `lockdown,capability,landlock,bpf,ima`, `kernel.sysrq=16`). gamemode's configuration: CHECKED in the image, `/etc/gamemode.ini` from freedesktop-sdk: `renice=0` (off; it would also need the `gamemode` group), `ioprio=0` (clients get best-effort level 0), `softrealtime=off`, `desiredgov=performance`, `disable_splitlock=1`.
- Nothing was built or run; no web search used the project's details.
