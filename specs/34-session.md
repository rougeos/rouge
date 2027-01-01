# 34. A signed-in user's graphical session

**Status: proposed by the session agent (task T208, brick 1 of [os-plan.md](os-plan.md)), 2026-12-18; sections 1 to 3, 5 and 8 rewritten by task T1317, 2026-12-24, where the session's system unit runs the compositor itself (read and agreed by the OS and desktop coordinators; on `main` since 2026-12-25 UTC). Built in the TEST image and tested in every build (integrity tests G3 to G6). The contract the desktop builds on (section 3) was agreed with the desktop coordinator on 2026-12-18 (section 7); the rest is a proposal until the OS coordinator decides it.**

The desktop (compositor, shell, apps; kit, T074) needs a place to run on our image. This spec is that place: what exists after a user signs in, what runs as whom, under which names, and what the compositor is given. It is the contract the desktop builds on. It builds no sign-in screen, display manager, daemon or setting; section 6 says how a sign-in screen will fit.

## 1. In one page

| What | Name | Runs as | Where (cgroup) |
| --- | --- | --- | --- |
| The session | `rouge-session@USER.service` (system unit, instance = user name) | the user, after PAM | `user-UID.slice/session-ID.scope` |
| The logind session | opened by PAM service `rouge-signin` (spec 26 section 9) | | seat0, a virtual terminal of its own from 8 on (T1980), type `wayland`, class `user` |
| The user's services | `user@UID.service` (systemd's user manager, started by `pam_systemd`) | the user | `user-UID.slice/user@UID.service` |
| The compositor | the session unit's main process, and the session's logind leader | the user | `user-UID.slice/session-ID.scope`, its children with it |
| The session is up | `graphical-session.target` (systemd's user target) | | active only while the compositor is ready: down from the compositor's stop until it is ready again, restarts included (section 3) |
| Apps | started by the shell through the user manager | the user | `app.slice`, one scope per instance (spec 32 section 2) |

The order: the user signs in (`rouge-accounts signin`, or later the sign-in screen through PAM), which opens the encrypted folder; then `rouge-session@USER.service` starts; PAM opens the logind session and the unit runs the compositor in it; the compositor opens its seat through logind and listens; it puts `WAYLAND_DISPLAY` in the person's service manager's environment and reports ready; a root command of the unit gives the manager the session's other variables and starts the marker that brings `graphical-session.target` up, and with it whatever the desktop hangs off that target. "The session is up" means the compositor is ready, and nothing more.

No new privileged program: the only root parts are systemd, logind and PAM, as they come, and one system unit file. Nothing new listens on a socket.

## 2. The session unit

`rouge-session@.service` (TEST image today: `os/files/session/`, element `rouge/session.bst`; what only a test has is `os/files/test-session/`):

- `User=%i`, `PAMName=rouge-signin`. systemd runs PAM's `account` and `session` stacks, not `auth`: the password was already checked when the folder was opened. `rouge-signin`'s account stack asks the account service whether the account exists; its session stack sets the folder's variables (spec 04 section 9.3), the keyring and limits, and `pam_systemd` registers the session with logind.
- **The terminal** (T1980): each session has its own, chosen by the account service at the sign-in and written to `/run/rouge-session/USER.tty` as `XDG_VTNR=N`, which the unit reads (`EnvironmentFile=`; `XDG_VTNR=8` for a start by hand). PAM is told that number, so logind puts the session on seat0 and that terminal. There is no `TTYPath=`, and with `StandardInput=null` the compositor holds no terminal that could hang up on it. `ExecStartPre=+session-terminal` refuses a start on a number outside 8 to 62, on a terminal that another person's session holds or one with a text login. It then has `rouge-terminal@N.service` hold it, a process of root's that only sleeps and has `/dev/ttyN` as its controlling terminal (`StandardInput=tty-fail`), so that no program of a person's can, also while the file is the person's during the compositor's take-over. The holder stays after the session; it is started anew, which hangs the terminal up, only where the terminal's last session was another person's (`/run/rouge-terminal.N`). `session-up` fails a start where the login session's terminal is not the unit's own. No `TTYReset=`, `TTYVHangup=` or `TTYVTDisallocate=`: systemd applies them before every command of a unit, the ones after READY included. `Environment=XDG_SESSION_TYPE=wayland XDG_SESSION_CLASS=user XDG_SESSION_DESKTOP=rouge XDG_CURRENT_DESKTOP=Rouge` (read by `pam_systemd`; `XDG_CURRENT_DESKTOP` also picks the portals' backends), and the cursor theme for the compositor's children.
- The unit does not bring itself to the front: whoever starts it does, once it is ready (`rouge-session start`, TEST image), so that it can get ready behind the sign-in screen (T1306). A restart after a crash finds its terminal in front already.
- `ExecStart=` is the compositor. It runs as the user in the session's scope, and it is the session's leader: what the system gives a session's leader alone reaches it with no program in between.
- `Type=notify`, `NotifyAccess=main`: the unit is up when the compositor says `READY=1`.
- **Nothing of the person's service manager reaches the compositor's environment.** It has what the unit and PAM give. Any program of the person can change their manager's environment; none can change this unit's.
- `ExecStartPost=+session-up`, as root, after every `READY=1`: the session's terminal file (`/dev/ttyN`, which logind gave the person when the compositor took the session) goes back to `root:tty`; the person's manager gets `XDG_SESSION_ID`, `XDG_SEAT`, `XDG_VTNR`, `XDG_SESSION_TYPE`, `XDG_SESSION_CLASS`, `XDG_SESSION_DESKTOP` and `XDG_CURRENT_DESKTOP`; the session's scope gets `CPUWeight=1000` (below); the marker is started (section 3). It reaches the manager as the person (`setpriv`), not with `--machine`, which opens a PAM session of its own.
- `ExecStop=+session-down USER stop`, as root, at a stop, before the compositor is signalled: `graphical-session.target` stopped and waited for, so that the apps and the desktop's helpers end while their compositor is still there. It waits at most 8 s. After a crash it is not run; where the compositor ended by itself it does nothing.
- `ExecStopPost=+session-down`, as root, after every end of the compositor: the target stopped again if it is still up (a crash), the dead sockets removed, the variables taken out. Where the wait of `ExecStop=` ran out, the target is not waited for a second time.
- `Restart=on-failure`, `RestartSec=1`, `RestartMode=direct`: a restart is not an end of the unit. `OnSuccess=` and `OnFailure=` start `rouge-session-ended@USER.service`, only when the session has ended; it leaves a mark that `rouge-screen-ended.path` watches (section 2.1).
- `RestartPreventExitStatus=69`: with no seat, a compositor exits 69 and is not started again.
- `StartLimitBurst=3` within 180 s; `TimeoutStartSec=20` (a start that finds no graphics card waits up to 10 s for one, T1511) with `TimeoutStartFailureMode=kill`, so that three starts that hang, each with up to 10 s of `session-down`, take 93 s at most and reach the limit too; `TimeoutStopSec=10`. The 180 s are for a desktop that hangs later (T2442): its watch ends it up to 30 s after it stopped, so three that each hang within 25 s of their start reach the limit. With 120 s, three that hang 10 s after their start could go on without end. The price: three crashes within three minutes end at the sign-in screen.
- `CapabilityBoundingSet=`, empty: the compositor and what it starts hold no capability, as they held none in the person's manager, and a program there gains none from a set-user-id bit. `pam_systemd` gives a PAM session `CAP_WAKE_ALARM`, and an app in the person's manager may not look at a process that has more than it: Files refused the launcher's request to open (found by G7).
- `OOMScoreAdjust=200`, as a unit of the person's manager: the desktop is chosen no earlier than it was when memory runs out. `SyslogIdentifier=rouge-compositor`: its processes are in the session's scope, so its log is read with `journalctl -t rouge-compositor`, not with `-u`.
- **The permission to open at a sign-in:** `LoadCredential=permit:/run/rouge-session/USER.permit` with `SetCredential=permit:none`. The compositor reads the credential `permit`, `none` when there is none, and takes `CREDENTIALS_DIRECTORY` out of its children's environment. `session-up` and `session-down` remove root's file, so it arrives at one start and at no restart, and a start that fails before it is ready uses it up. At a sign-in from the sign-in screen the account service writes it, good for 25 s: past the 20 s a try waits for the unit and the 3 s for a frame (T1306). Where changes between people are switched on it writes none, and the desktop hears `open` instead (26, section 18.4). The TEST and development image has them on, and its sessions from the sign-in screen start as the product's do, locked but for the sign-in: a compositor that starts open takes no part in a change. Sessions from `rouge-session start`, and those of the tests' machines (`os/tools/vmtest.py`), start open.
- `AssertPathIsMountPoint=/home/%i`: the folder must be open.

**The share of the processor.** The session's scope stands beside `user@UID.service`, where the apps are. Its weight is 1000 against the manager's 100, the ten to one that `session.slice` has against `app.slice` (spec 32).

**Logind, for the whole machine** (`logind.conf.d/50-rouge-session.conf`). `KillUserProcesses=yes`: what a session leaves ends with it, a crashed compositor's children first. `UserStopDelaySec=60`: the person's service manager, and every app under it, stays through a moment with no login session, which every restart of the compositor is; the default of 10 s is less than a slow restart can take. A sign-out ends the manager itself.

**Which terminal** (T1980). The account service takes the first from 8 to 62 that no live session unit's note names, no login session is on and no `getty@` or `autovt@` unit holds (a holder left on it does not count): 1 is the sign-in screen's, 2 to 7 are the text logins and the graphics test tool's 7 (`rouge-test-graphics`). A number is held only while something is on it, so nothing has to be given back. With none free, or one of these not known, the try ends as `failed` at `start`.

**Who changes what is in front** (T1980): root alone, which is the account service, and `rouge-screen` where it does not answer. A polkit rule (`10-rouge-front.rules`, every image) refuses `org.freedesktop.login1.chvt`, which every switch method of logind asks, for one's own session too; the terminal file of each session is root's, so the kernel refuses the console's own way. The text console's own switch keys are off, except on a development image. There the account `dev` at the screen may bring any terminal forward (`05-rouge-dev-front.rules`, put there when the account is made). The sign-in screen does not come over an open session; coming over a locked one waits for the lock screen's word for it (T1940).

**What goes with the session in front** (agreed with the desktop, T1939: [several-people.md](../desktop/compositor/docs/proposals/several-people.md), sections 4, 7 and 9; [D265](../decisions/D265-the-sound-of-a-desktop-behind-stops.md)). The words of a change from one person to another are in [26](26-account-service.md), section 18.4.

- **By itself, by the login service:** the screens, the keyboard, the pointer and touch. The speakers go over too: the sound server of the one behind lets go of them, and the other's has them 0.11 s after the change (T1940's trial, in a VM).
- **To be built (T1940):** the camera, the microphone and the speakers come back when a session is opened, not when its locked screen comes. A sound server that does not let go of them within 2 s is started again.
- **To be built (T1940):** from the second sign-in on, memory is kept free for the sign-in screen, one password check, one change and an administrator who signs somebody out. A sign-in that has no room is refused before the password.
- **To be built (T1308, T1622):** when memory runs out, apps of the people behind are paused before those of the person in front.
- **To be built (T2307):** an administrator signs out somebody whose desktop is behind.

### 2.1 What is on the screen when no session is (T1306, being built)

One script, `rouge-screen`, holds the rules, as these units: at the announcement of a graphics card (a udev rule; once a start), 10 s after the start (a timer), after sessions have ended (`rouge-screen-ended.service`, for the marks a path unit watches, so that no end is lost among others), and at a sign-out or right after a sign-in (`rouge-screen@USER.service`). One runs at a time, and looks once more right before each switch. It comes over nobody: not where a session unit holds the terminal in front (running, starting, waiting for its restart or stopping), and not over a login session in front that is not the leaving person's, a text login included; sessions behind, on their own terminals, are no reason against it, so the sign-in screen comes when the session in front ends while others stay, and the end of one behind changes nothing. Where who is in front cannot be asked for 30 s, the text login comes, where it is kept. A sign-in screen left behind a session in front is stopped, but while a sign-in is under way. It starts `rouge-greeter.service` (the sign-in screen, terminal 1) and brings it forward; where none is wanted, the text login of terminal 1, which otherwise does not start; where it is not in front after 20 s, or it ends 8 times within 5 minutes, that text login where it is kept, and elsewhere the sign-in screen is tried again, after 5 s and then every 30 s at most. A computer without a display stays in "starting" until one is there. Where the start still owes a screen 25 s after the kernel's first line, terminal 1 says that the computer is still starting (T2452; os/docs/cannot-start.md). The sign-in screen's try acts only under the account's lock and only on a folder that is still open; after it has stopped the screen the rules run once more. With no card after 10 s it first loads `simpledrm`, which the kernel does not load by itself, so that a computer whose card has no driver gets a screen. A sign-out asks for the screen first, waiting 2 s at most, and only then ends the session, so that no bare terminal shows between two sessions; meanwhile it says that the person is leaving (`/run/rouge-session/USER.leaving`, gone with the sign-out), which is what lets the screen come over their own session and no later one. While a change between two people runs, that run leaves the screen to the change's end, which asks the rules again, and does not wait (26, section 18.4). The sign-in screen's user has a service manager that starts no sound, and its record is not measured. The TEST image has the sign-in screen by default too (T2326). There the credential `rouge.test.text-login` asks for the text login in its place, from the next start on (os/docs/dev-image.md).

The sign-in screen's compositor speaks to the account service on a socket of its own (`/run/rouge/greet`, that user's alone; `os/accounts/src/greet.rs` says the words), and only the process that leads the greeter's session is answered. An admitted connection is told `{"answer":"ready"}` before anything is read, as on the lock screen's socket (26, section 18.4), and the request follows that line; a refused one is closed without a word. The service opens the folder, starts the session behind the sign-in screen, brings it forward and stops the sign-in screen once the session has shown a frame, and undoes what the try did when it does not come to that. A sign-in that is given up (its connection closed) before the session is brought forward is taken back. A try under way is noted under `/run`: a service that finds the note at its start undoes the try.

What a person sees there first is the compositor's plain cover, with the chosen person's sign-in name and the field: it needs no other program, and all of a sign-in works on it. Over it comes the approved look (T2398), drawn by the program of the locked screen where the image has it. That program is the only piece of the shell that the compositor starts there. It runs as the screen's user under the unit's limits, is told the people, who is chosen and how much is typed, never what, and is gone with the screen at the sign-in.

After a wrong password the answer can have `password_set` ([26](26-account-service.md), section 18.5): how the password that counts now was set, for somebody who still types the one before. It is there only while that password counts, and only where it was not set with the one before. The lock's answer has it too.

An account made by an earlier version is not opened ([26](26-account-service.md), section 2, D577): the list of people says `old_layout` for it, and a sign-in answers at once with that reason, before any password is checked.

- `what` is `password_by_administrator`, `password_by_recovery_key` or `password_by_repair`. For a word that is not known here, the screen says that a new password was set.
- `time` is in seconds since 1970. The screen shows the date.
- `by` is who did it (`name`, `display_name`), for an administrator's alone.

Example: "Eve set a new password for this account on 28 December."


## 3. The compositor: the contract

The TEST image runs ours (`/usr/libexec/rouge-compositor`, `rouge/compositor.bst`); `rouge-session start USER --compositor anvil` runs Smithay's anvil through a drop-in of the session's unit, with a wrapper that does what this section asks.

**`graphical-session.target` is active only while a compositor is ready** (T237). The compositor's unit is the system's, and the target is the person's manager's, so a marker joins them: the user unit `rouge-graphical.target` (`BindsTo=` and `Before=graphical-session.target`, `Wants=` and `After=graphical-session-pre.target`), with a drop-in on the target (`Requisite=` and `After=rouge-graphical.target`), so that nothing else brings the target up. `session-up` starts the marker after `READY=1`; `session-down` stops the target, and the marker with it, after every end of the compositor and before a restart. The rule guards against accidents: a person's program can start the marker, as it can stop units.

What is stopped with the target, and what brings it back: every unit `PartOf=graphical-session.target` (the desktop's helpers, at the end of this section) stops when the target stops, and every unit `WantedBy=` it starts again with the target, after the compositor is ready. A unit that is only `After=` the target is not stopped.

**When the kernel ends a process of the session's scope for lack of memory, the session goes on** (T704, T809): the scope's `OOMPolicy=` is `continue`. The desktop's parts (the menu bar, the launcher) are children of the compositor in that scope, and the compositor starts a lost one again. If the compositor is the one killed, `Restart=` applies as for any crash.

What the compositor is given, in its environment (from the unit and PAM): `HOME`, `USER`, `LOGNAME`, `XDG_RUNTIME_DIR` (`/run/user/UID`), `XDG_SESSION_ID`, `XDG_SEAT=seat0`, `XDG_VTNR`, `XDG_SESSION_TYPE=wayland`, `XDG_CURRENT_DESKTOP=Rouge`, the session bus address, `LANG`, and the folder's variables from `rouge-signin` (`XDG_STATE_HOME` among them). No `STATE_DIRECTORY`: the compositor makes its own folder there.

What the compositor must do:

1. Open its seat through libseat's **logind** backend (there is no seatd, T140). It is in the session's scope, so logind finds its session from its process too.
2. Make its socket in `XDG_RUNTIME_DIR`, then put `WAYLAND_DISPLAY` in the person's service manager's environment (`systemctl --user set-environment`, or the D-Bus call `SetEnvironment`), then send `READY=1`. Every service ordered after `graphical-session.target`, and every app started through the manager, then finds the compositor without being told; G3 proves it for a client and for a Flatpak app.
3. `WAYLAND_DISPLAY` (and `DISPLAY` later) leaves the manager's environment when it stops, so that after a crash nothing is pointed at a dead socket: `session-down` does it, whatever the compositor did.
4. End when its seat goes away for good (the logind session removed). Not required of the TEST compositor.
5. **Exit 0 on SIGTERM** (T237), so that a stop asked for leaves the unit `inactive`, not `failed`.
6. **Remove its own socket and lock on a clean exit** (T237). After a kill it cannot: `session-down` removes the socket the manager's `WAYLAND_DISPLAY` names and its `.lock` (and our control socket), unless the lock is held by a live process.
7. **Take a new login session in its stride.** A crash is followed by a new session with a new id (below). The manager's `XDG_SESSION_ID` follows it; a program that kept the old value from before must not rely on it.
8. **Tell the login service whether nobody is there** (T1552, [D430](../decisions/D430-when-an-unused-computer-sleeps.md)): the idle hint of its own session, in the sign-in screen's too. The base system puts the time without input in `/run/rouge/sleep/idle-after` (one line: whole seconds, or `never`) and replaces the file when it changes; two minutes after every session has said so, the login service puts the machine to sleep. What keeps the screen on holds it back. After a wake that nobody follows it is said at once.
   - A compositor that hangs could not take it back, and with somebody there its picture would stand still. So its unit is watched from `READY=1` to its end (T2425, D173): it sets `WATCHDOG_USEC=` at run time, to 30 s with somebody there and to 5 minutes with nobody, and says `WATCHDOG=1` at least each 10 s or each minute. A hung one is ended with SIGABRT and started anew by `Restart=on-failure` (tried with a stand-in under systemd 259, 2026-12-26). It counts as a crash (below), and the new session starts locked.
9. **Tell the login service whether the session is locked** (T2313): the `LockedHint` of its own session. The hint is the desktop's word, set after the lock is drawn on every screen and taken back before the first picture that shows the session. A session that starts locked says it as well; the sign-in screen says nothing. A login service that starts anew is told again. The account service reads it before it brings another person's session forward (T1940).

A crash: the unit restarts the compositor, in a **new** logind session (new id, new scope; the old scope and what was left in it end). The person's service manager, their apps' processes and services, the sign-in and the open folder stay. **Nothing is promised to clients across a restart**: their connection to the dead compositor is gone, they exit, and restarting the ones that should come back is the desktop's. `StartLimitBurst=3` within 180 s counts starts, the first included: in a session's first 180 seconds the third death ends the session; later, three restarts within 180 seconds are allowed and the fourth death ends it. A compositor that fails before it is ready is started three times, then the session ends.

A hang (T2442, G42): the picture stands still and nothing typed is taken, for 20 to 30 s with somebody there. Then the unit's watch ends the compositor with SIGABRT, and the rest is as after a crash: the new session starts locked, and the password opens it once the account service answers it. No core is written, as the compositor's memory is shut (T1516). **Not covered**: a compositor that the kernel holds in a graphics driver cannot be ended by any signal; what the unit does then is not known.

Expected messages, not faults:

- Under logind a compositor may log "Unable to become drm master, assuming unprivileged mode" (Smithay) and still drive the screen: logind, not the compositor, holds DRM master for the session and hands the device over through libseat.
- At stop Smithay logs "Failed to restore previous state": it tries to put back the display state it found at start. Harmless now; it matters for handing the picture over without a flash later ([35-early-picture.md](35-early-picture.md) section 3).

Reading a user's units as root: `systemctl -M USER@ --user cat UNIT` is refused on the image ("Cannot remotely cat units."): `cat` reads the unit files from the caller's own file system (`show`, `status` and `is-active` work over `-M`).

The contract does not require a shell unit. Reserved names: `rouge-shell.service` if the shell is one; the desktop's helpers take the prefix `rouge-`. Each is a user unit with `PartOf=graphical-session.target`, `After=graphical-session.target` and `WantedBy=graphical-session.target`, in `session.slice` (spec 32 section 2). Apps are transient scopes in `app.slice`, made through the user manager, one per instance (spec 32 section 2). An app of ours that runs without a window (D225) is instead the one unit `app-<id>.service` that the framework writes for it (spec 32, section 1.1), started on demand through the session bus. Files, which the owner said starts at sign-in with no window (D225, point 1), is wanted by `graphical-session.target` and, by a drop-in of the image, `After=` and `PartOf=` it like the desktop's helpers, in `app.slice` (T519; [os/docs/apps.md](../os/docs/apps.md)).

## 4. What else is in the session today

Recorded by G4 on every build. Base run 50405309648 (2026-12-18), in the user's manager while anvil ran:

- **Session bus:** `dbus.socket` and `dbus.service` (dbus-daemon; no dbus-broker), active.
- **PipeWire:** `pipewire.socket`, `pipewire.service`, `pipewire-pulse.socket` and `.service`, `wireplumber.service`: running in the session; `pipewire-0` in the runtime folder. The two sound servers start with `graphical-session.target` or by their sockets, not with the person's service manager: rtkit gives real-time priority only to a person who has a session at a seat, and PipeWire asks once (T1570; G3 checks it). One start of the servers asks rtkit 8 times, so its limits for one person are above upstream's (250 requests in 20 s, 40 processes, 100 threads; `os/files/presets/50-rouge-rtkit-limits.conf`, T1717; G3 restarts the servers again and again). rtkit also runs without its limits on itself (`--no-limit-resources`, the others set by the drop-in): under its own `RLIMIT_RTTIME` the kernel kills it after some thousands of requests, and a request then waiting is lost without an error. WirePlumber asks rtkit itself and not the desktop's portal, as the two sound servers do: a line on its unit names a PipeWire settings file that turns the portal off for both of its contexts (`os/files/sound`, T1810; G3 reads it in WirePlumber's log). WirePlumber keeps the connections that the portal makes for apps to what the front end set (T2057; `os/files/sound/50-rouge-portal.conf`, G32).
- **Portals:** the frontend `xdg-desktop-portal` is in the image (D-Bus activated, not started by G4) and `xdg-document-portal` runs; **no backend**: `/usr/share/xdg-desktop-portal/portals/` does not exist and there is no `portals.conf`.
- **System values:** in the TEST/dev image, the framework's helper `kit-system` (`/usr/lib/rouge/kit/kit-system`, T571) is a child of the app that reads a value, not a unit of the session: it reads UPower on the system bus, and starts `pw-dump --monitor` and `wpctl` from `/usr/bin` for the sound output, as that app's user (G9).
- **Also there:** Xwayland (the program), the accessibility bus (`at-spi-dbus-bus`), `graphical-session-pre.target` and `graphical-session.target` active with the compositor.

What a desktop session still lacks, each a later task (none built here):

1. Portal backends and a `rouge-portals.conf` keyed on `XDG_CURRENT_DESKTOP=Rouge`: file chooser, screenshot and screen cast, settings (colour scheme), notifications, and the rest the desktop implements or picks (the desktop's choice; the OS ships the configuration's place).
2. rtkit (`rtkit-daemon` is not in the image): PipeWire's real-time priority. The compositor needs none of it (spec 32 section 2).
3. A secrets service (`org.freedesktop.secrets`; no gnome-keyring): apps' stored passwords.
4. A polkit agent in the session (polkit is in the image; nothing answers its prompts in a graphical session).
5. Xwayland started by the compositor (`DISPLAY` in the manager, D118): the desktop's part, with the contract's rule to take `DISPLAY` out when it stops.
6. The session's VT and greeter questions of section 7.

## 5. How the session ends

- `rouge-session stop USER` (TEST image), which is `systemctl stop rouge-session@USER.service`: the compositor exits 0 on SIGTERM (the unit is left `inactive`, result `success`, with no socket in the runtime folder), `session-down` takes the target down, logind removes the session and what is left in its scope, and terminal 1 comes forward. Shown in G3.
- The compositor ends for good (it quits, or dies past its start limit): the unit is inactive or failed, the session is over, and terminal 1 comes forward. A death within the limit is a restart, not an end (section 3). Shown in G5, with no socket left after the start limit.
- The compositor fails before it is ready: three starts, then the unit is failed. Shown in G5.
- Sign-out (`rouge-accounts signout USER`): **the account service orders the stop of the session's unit before it ends the first program**, so that a compositor it has to kill is not started again. It does not wait for the unit: it ends every program of the user at once, the compositor among them, killed after 5 s like any other, and stops the user manager (spec 26). From the first step of a sign-out, PAM's account step refuses a new session of that person. Shown in G3, with a stopped compositor too. Before the stop and the first signal it tells the compositor, if `$XDG_RUNTIME_DIR/rouge-compositor/session` is there: `com.rougeos.Session.Ending()`, answered within 1 s when the compositor's record and pictures are written (spec 26 section 6.6; LV3). The word is never taken back. At a restart or a shutdown the login service gives it, to a `delay` line the compositor holds; at the end of the session alone the compositor's own SIGTERM is it.
- How long the end may take: a user unit that ignores SIGTERM holds the stop of the user manager, and so a restart, for its stop timeout: 5 s for each program and 30 s for all of a person's programs together, whatever stops them (`50-rouge-user-stop.conf`, `50-rouge-user-manager-stop.conf`, and `50-rouge-session-stop.conf` for a program in the login session itself; T878). A unit that needs longer states its own limit, up to those 30 s. With a program that ignores the order to end, the folder is closed 6.3 s after the restart is asked for; with systemd's own limits it was 92.3 s (test `LV1`, x86_64). BlueZ's `mpris-proxy` does not always end when told to: seen when a session ended within a second of its start (on both architectures: 3 of 120 such stops in an aarch64 VM, 1 of 30 in an x86_64 run, none in 90 with half a second between the two; T213), and in a session a minute old, on a real computer (T1518). It keeps no state, so the image ends it with SIGKILL at once and counts that as a success (`50-rouge-mpris-proxy-stop.conf`). The services guest test starts and stops a user manager 30 times in every run and fails on a stop over 2 s, naming the unit that held it. A new unit in the session is held to the same.

### Work under way when the session ends (T859)

A copy of 200 photos should not be cut in half because its person signs out without a thought. So the desktop asks first. The base ends a session as it always does, and adds no service for this: the login service already keeps a list of work under way.

- **An app takes a line when work begins:** `Inhibit("shutdown", <its name>, <the work, in the person's language>, "block-weak")` on `org.freedesktop.login1`. The answer is a file descriptor; closing it takes the line away, and so does the end of the app, a crash included.
- **The desktop reads the list before a sign-out, a restart or a shutdown** (`ListInhibitors`): the kind, the text, the person and the process of each line. It takes the lines of the kind `shutdown` that belong to the person who is leaving, and shows one question: finish first, or end now.
- **Which app it is comes from the process, never from the name in the line.** An app of the image and an installed app each run in a unit named after the app; the name in the line is whatever its writer chose.
- **A line must never hold the person** at the screen, once they choose to end. The login service alone does not give this. It ignores such a line only for its own account: with a line of another account, a restart or a shutdown asks for an administrator's password, and any ordinary program may take a full `block`, which holds its own person too. A rule in the image cannot repair it, because the login service does not say whose line is in the way, and the system's own must hold (firmware being written). So the desktop does not ask the login service: it makes one call to a service of the base's, [rouge-leave](../os/services/leave/README.md) (T878), which passes the lines of people's programs and never the system's.
- **With another person signed in,** a restart or a shutdown asks for an administrator's password, or a fingerprint where the computer can check one ([D422](../decisions/D422-a-restart-with-someone-else-signed-in.md)). The question names who is signed in, not what they are doing.
- **The end itself is as above:** SIGTERM, then by force after 5 s, for every app; a unit that states a longer limit of its own has at most 30 s.
- **The text is public.** Any program of any account can read every line. It says what the work is and how many, never the name of a file, a folder, a disk or a person.
- **An app must still survive the end.** A power cut, an empty battery and a forced end ask nobody. The question saves the person's time; it does not make the work safe.

Tried on the image on 2026-12-23: a program in an app's own unit (`app-<id>.service`) adds such a line without a password. The list gives its text and its process, an account without any rights reads it too, and the line is gone when the unit stops. While it stands, the login service still answers that its own person can restart.

Open: a sandboxed app cannot reach the login service. It could ask through the desktop portal's `Inhibit`, whose backend is ours to write (T341); whether a sandboxed app may ask the person to wait is the owner's to rule on. The dialog and the framework's side are the desktop's (T858).

### Closing what cannot say it is unsaved (T933, T2200)

An app that is not ours cannot take a line that says it has something unsaved, and the end is SIGTERM. So the desktop asks its windows to close first, and the app asks its own question. The compositor does the asking, on one order of its feed, since it has the windows. Our own apps save their state and are not asked.

The order with the base's call:

- **`com.rougeos.Leave.Prepare(what: "signOut" | "restart" | "shutDown")`**, on a connection that stays open. It looks at all that the call looks at and does nothing: `ready`, or `Held`, `AdministratorNeeded`, `NotAllowed`, `Failed` (`unknown`, `refused`). A state we do not know means wait. The words are in [com.rougeos.Leave.varlink](../os/services/leave/com.rougeos.Leave.varlink).
- **For a restart or a shutdown with others signed in** the service has an administrator asked right there, before anything closes: a reply `asking` with `continues` comes first, then `ready` or any error, within 11 minutes. New among the errors are `Declined` (at `declined` the person said no themselves, and nothing is said) and `Failed` with `busy`. `AdministratorNeeded` stays for where nobody can be asked. The yes is for that connection, that call and the people who were signed in at the question. Somebody who signs in after it makes the call `AdministratorNeeded` again.
- **Every refusal of `Prepare` is shown before anything has closed,** so "Nothing has been closed" is true there.
- **Then** the question about unfinished work, if there is any; then the windows; then `Restart()` (the call that was named) on that same connection, with the answers we know.
- **The call looks at everything anew,** so `Held`, `AdministratorNeeded` and `Failed` can still come after the windows have closed: somebody signed in meanwhile, or a firmware update began. The person is told why, and never that nothing was closed. What has closed stays closed.
- **The connection can end without a word,** also when another program of the same person prepares a call. Before the call was sent, that is as Cancel. After it was sent and before `begun`, nobody knows: the desktop waits as for a first call without a reply, and never sends it again by itself.

The windows:

1. The desktop reads the list of unfinished work.
2. It orders "end begins" on the compositor's feed. Only the program declared for this may, once for each press.
3. The compositor writes its record as at the press, not as final. That end does not expire by itself while the order stands.
4. It asks each window whether it answers, then sends `xdg_toplevel` close to every mapped window of an app that is asked. This is not the person closing it: the record keeps the window.
5. **Who is not asked:** an app that has named its windows to the compositor (the restore protocol) keeps what it shows. Every other app is asked. Nothing is decided by a name or a unit: a program that claims this falsely is only ended without being asked, as every program is today.
6. **Closed** means unmapped or destroyed. An app that hides its window and runs on counts as closed.
7. **A dialog in the way** is not sent close, and neither is the window it holds: that would answer the app's question for the person. Both are brought forward, and the window is asked once the dialog goes. **A question inside the window** (T2630): one that still stands a second after it was asked, with no dialog, comes forward once, unless the person has gone elsewhere since.
8. A window that opens meanwhile is not asked. If its app was asked, it counts as remaining.
9. **A window that does not answer** is named like the others, never passed over in silence.

The bar is told what remains, the whole list at each change: each with its app or program, and whether it answers. After 1 s with something left it says "Restart is waiting for X", with Cancel and Restart Anyway. When nothing is left, or the person chose Anyway, the desktop calls `Restart()`.

Cancel, a refusal, the lock, or the end of the desktop's program: the order is "end taken back". The record runs on from what is open then, and what has closed stays closed.

**An end that waits for work** is ordered in two steps, since the press is long over when the work is done. `{"end":"later"}` takes the person's press at once and keeps it for that piece, and the `{"end":"begins"}` that comes when the work is done uses it. `{"end":"back"}`, the lock and the end of the piece's feed drop it. An order that is not taken is answered with `{"end":"refused"}`. The state line of the piece that may order an end says `"canEnd":true`, and the menu offers Restart, Shut Down and Sign Out only then.

The compositor has no time limit of its own. The service closes the connection after ten minutes, when sleep is counted, or when the person is no longer at the screen; with an administrator's yes also at a lock or a sleep. The closing then stops as with Cancel. After the ten minutes a notice says that the restart was not done, and which app it waited for.

## 6. The sign-in screen (not built)

It is drawn by the desktop, runs before anyone is signed in, and hands over to the user's session. Three ways, with what each needs from the base system:

**A. A greeter session of its own, then a separate user session (lean).** A system user `rouge-greeter` gets the same shape as a user: `rouge-greeter.service` with `PAMName=rouge-greeter` (session stack only, class `greeter`), on virtual terminal 1, running the desktop's compositor in greeter mode. It takes the password and asks a small root helper, started per request by socket activation (`Accept=yes`, reachable by `rouge-greeter` only), to run PAM `rouge-signin`'s `auth` (opens the folder) and then `systemctl start rouge-session@USER.service`. The greeter's session ends; the user's session starts on terminal 8 and logind switches. Needs: a system user, two units, one small privileged helper reachable only by that user, and the same compositor binary able to run as a greeter. This is how GDM and greetd work, and it keeps the user's session exactly as section 1 has it, whoever started it.

**B. The user's compositor draws the sign-in screen and stays.** One compositor, started as the greeter, would have to change user after sign-in. A process cannot become another user, and logind ties the seat to one user's session, so this means a root compositor or passing the seat's devices between processes. Needs: privilege in the compositor. Not recommended.

**C. greetd as the daemon, with our greeter as its client.** greetd (not in freedesktop-sdk) runs PAM and starts the session command as the user; its greeter talks to it over a socket. Needs: a new element and a root daemon reachable by the greeter, and its session would start the leader of section 2 directly rather than our template unit. Less of our own code than A, more surface than A's per-request helper.

The lean is A: it adds nothing to a user's session, and its one privileged piece answers one user.

**Restart and Shut Down there (T2455).** The sign-in screen's compositor asks `rouge-leave`, with the calls of a person's desktop, and is answered while its session is the one in front. With anybody signed in the answer says who, and nothing is begun (D422); a sign-out it cannot ask for ([os/services/leave/README.md](../os/services/leave/README.md)).

## 7. Open questions

For the OS coordinator:

1. Move `rouge-session@.service` and its hooks from the TEST image to the product image when the desktop's element lands (T074), or keep them in the desktop's element?
2. The virtual terminal: settled. Each session has one of its own (T1980, section 2), since several people are signed in at once from the first version on ([D252](../decisions/D252-a-second-person-signs-in-beside-the-first.md)).
3. The account service's `account` stack answers "the account exists"; should starting a session also require the folder to be open (today the unit asserts the mount)?
4. Who may start a session: today root only (`systemctl start`). A sign-in screen needs a path for its helper (section 6, A).

Agreed with the desktop coordinator, 2026-12-18:

5. The unit's name and skeleton: agreed as a user unit `rouge-compositor.service`; since T1317 (2026-12-24) the compositor is run by `rouge-session@USER.service` itself (section 2), which the desktop's coordinator agreed to. `NotifyAccess=main` (it sends `READY=1` itself), and `WAYLAND_DISPLAY` (later `DISPLAY`) taken out of the manager's environment when it stops.
6. Readiness: `WAYLAND_DISPLAY` set in the manager before `READY=1`. "The session is up" means the compositor is ready and nothing more.
7. A crash: `Restart=on-failure` with `StartLimitBurst=3` and `StartLimitIntervalSec=180`; past the limit the session ends and the user is back at sign-in. The sign-in and the open folder survive a restart (the login session is a new one, T1317); clients do not, and nothing is promised for them (section 3; G5).
8. The seat is found by `XDG_SESSION_ID` (section 3, item 1); the desktop's units hang off `graphical-session.target`; no shell unit is required; reserved names `rouge-shell.service` (the desktop's one program, D236) and the prefix `rouge-` for helpers; apps are transient scopes in `app.slice`, one per instance.

Agreed with the desktop's coordinator on 2026-12-19 (between the two coordinators, not an owner decision): `XDG_CURRENT_DESKTOP=Rouge` is the value the portal configuration is keyed on, so the file is `rouge-portals.conf` and the desktop's own backend registers for `Rouge`.

## 8. Tests

- **G3** (integrity, graphics group, every base run): the whole path in a VM with a virtio display: create, sign in, `rouge-session start` with no option (ours, choosing pixman itself on the card's software EGL device), the logind session's properties, the compositor's user, scope, weight, session and devices, `graphical-session.target`, our client and a Flatpak app (`org.rouge.Test.Wayland`, only `sockets=wayland`, made by `os/tests/flatpak-repo.sh DIR wayland`) each drawing their colour on the screen as read through QEMU, then stop and sign-out, then sign-out alone with a session running, then with its compositor stopped by SIGSTOP.
- **G4**: records what else the session has (section 4).
- **G32** (in G3's machine, after G24): what the portal's front end set for a connection that it made for an app stands (T2057, [flatpak-ceiling.md](../os/docs/flatpak-ceiling.md)), with `os/tests/portal-connection-guest.py`.
- **G5**: a crash: ours killed is restarted in a new logind session, `graphical-session.target` goes down and up and a unit `PartOf=` it is restarted while a service of the person that is not runs on, our client draws again; the states sampled in the VM across the kill, with the target never active while the compositor is not ready; one live socket after the restart; a client connected at the kill exits; terminal 1's unit does not run; a restart with 13 s without a login session keeps the person's manager; the permission arrives at the first start and not after a crash, and a start with no file works; the third death within 180 seconds ends the session cleanly; ours failing before ready is started three times and ends the session.
- **G42** (T2442): a hang, stood in for by SIGSTOP to our compositor in an unlocked session: ended by the unit's watch (`Result` is `watchdog`) with no core, started again and locked, opened with the password; two more, each 10 s after its start, end at the sign-in screen. The seconds of each step are in its evidence, and what the screen shows meanwhile is beside it.
- **G45** (T1940): two people, each with the image's own desktop, and the ways between them by the sign-in screen, with changes switched on. Only the hands are the test's.
  - One signs in with little memory, while the second is signed in with no desktop, as from afar: that is no reason to refuse them. The second then signs out.
  - The first locks and presses the button for somebody else: the sign-in screen comes. The second is refused there while there is less memory than a second desktop needs, then signs in, and their desktop opens.
  - Then a change each way: Return on the one who is signed in brings their own locked screen within 4 s. The other's password is refused there and their own opens it. After each the sign-in screen is stopped.
  - The machine's screen is read all the time: no window of either is seen from a lock until the next right password, and after it that person's own alone.
- **G31** (in G3's machine): game mode (section 10), with `os/tests/game-mode-guest.py`.
- **G6**: `--compositor anvil` runs anvil through the tool's drop-in, a client draws, a kill is a restart, a stop is clean; `--software` without the option is refused; the next start without it is ours.
- `rouge-session start USER --compositor anvil` (TEST image) chooses anvil's rendering itself: software when the screen's card (the first with a connected connector) is virtio-gpu without virgl (the virtio device's feature bit 0, from sysfs), or a plain framebuffer or 2D card (simpledrm, efifb, bochs, qxl, cirrus, vkms, ast, mgag200); otherwise hardware (the lab desktop's Nvidia). It prints which and why; `--software` and `--hardware` override it. The desktop's compositor decides for itself; this is for anvil only.
- On the lab desktop (Nvidia): the commands in `os/files/test-session/rouge-session`'s header; extra environment for the compositor goes in `ROUGE_SESSION_ENV`, as `ROUGE_GFX_ANVIL_ENV` does for `rouge-test-graphics`.

## 9. The drawing thread runs on time (T274, D419)

The compositor draws every frame on one thread. However busy the processors are, that thread should run within half a millisecond of waking, in 99 of 100 frames.

It takes two settings, which work only together, and on aarch64 a third:

1. **The kernel runs a woken thread at once** (`preempt=full`, `os/files/bootc/80-rouge-preempt.toml`). With the kernel's own default an ordinary thread that wakes waits for the next tick when every processor is busy: a millisecond on our PCs' kernel, four on the Mac's. On x86_64 since D419, on aarch64 since T1588.
2. **The drawing thread asks for a short time slice**, 300 µs. The kernel then lets it run before threads with a longer one. This is the desktop's part, one value in the call the compositor already makes at its start (`ask_for_speed`). In the image since 2026-12-25 (T1577).
3. **On aarch64, a thread's turn ends when it is over**, and not at the next tick, up to four milliseconds later (T1588). Linux does this on x86_64 by itself. On aarch64 it is there and switched off, with no option for it, so the kernel's recipe (`os/elements/kernel/linux.bst`) changes the default, for our own ARM kernel and for the Mac's.

**What it does not take.** No privilege and no real-time priority. The thread gets no larger share of a processor than any other, so a compositor that loops cannot hold a computer. A thread or a program it starts does not inherit the slice.

**Who else may ask.** Any thread may. In our own apps the two threads that draw and that run JavaScript ask for 500 µs (T1578). A short slice makes a thread run sooner, not more.

**What was measured** (test PC, three loads with every core busy, and the same with only two processors left): the target was missed before, missed with either setting alone, and held with both. No refresh was missed. Read again on 2026-12-26 with the image that ships both: held under each of the three loads. On the laptop two of them (every core computing, and many short programs) were read with the third setting off, on and off again: held with it, missed without it. Large writes are still to be read there.

**What it costs.** Programs that compute, that wake each other or that take fresh memory run as fast as before, and the computer at rest draws the same power. Starting very many tiny programs is 4 to 7 % slower.

**How it is checked.** The product image's own start says which preemption the kernel took (test P2), and so does the start of the ARM disk (`os/tests/dev-start.py`). Test G3 reads that these threads have their short turns and no other thread has. `lab/smooth.sh` reads the thread's waits on a real machine.

**The way not taken: real time.** The lowest real-time priority holds the target too, and was designed first. It needs a limit on the unit, a handler that gives the priority back, a watch on the thread's own share, and care that nothing inherits it, because a real-time thread that loops can stop a computer. It stays the fallback, should a machine turn up on which the two settings are not enough.

## 10. Game mode: the base's half (T1955)

**Decided (first version).** While a game is in front, its processes get the processor before anything else that can wait. The base gives one program and one unit of the person's manager; the desktop decides what a game is and when it is in front (T1961).

- **Start and stop.** `rouge-game@UNIT.service`, where UNIT is the game's app unit in `app.slice`, escaped (`systemd-escape --template=rouge-game@.service UNIT`). A name that is not an `app-*` scope or service, and an app that does not run, are refused. One runs at a time: a second ends the first.
- **What it does.** `CPUWeight=900` on the app's unit, `background.slice` set idle, and logind's idle lock, so that the computer does not go to sleep. All three as run-time settings: no file of the person's or of the image changes.
- **The screen.** The idle lock keeps the computer from sleeping only. That the screen neither dims nor locks in a game played with a pad alone is the desktop's part: while `rouge-game@UNIT` is active for the app in front, the compositor counts that app as keeping the screen on.
- **Giving back.** When the unit is stopped, when the game ends, when the unit or its program is killed (`rouge-game-reset@`), and when the desktop goes down (`PartOf=graphical-session.target`). The run-time setting is removed, so each unit has again what its own files say.
- **Updates.** `rouge-update --auto` waits while a game is in front, which it sees by the unit's control group alone: root reads nothing a person's program wrote. It counts itself since when it has waited, and after 24 hours prepares, game or not. An update a person asks for runs at once. A game that starts while an update is being prepared does not stop it.
- **Who can start it.** Any program of the person that is not sandboxed. It gets nothing it could not set itself.

**Measured, and not.** In a trial with 25 short windows on one test computer under load, frames were late without the weight and none were with it. Grouping by app alone, which is in force today, did not do this. `background.slice` set idle was **not** measured: the integrity test shows only that it is set and given back.

**Open.** A power mode for the time of a game: the trial showed nothing from it for work bound by the processor, and it waits for a measurement on a laptop. Memory and disk settings are not part of this.
