# 34. A signed-in user's graphical session

**Status: proposed by the session agent (task T208, brick 1 of [os-plan.md](os-plan.md)), 2026-12-18. Built in the TEST image and tested in every build (integrity tests G3 to G6). The contract the desktop builds on (section 3) was agreed with the desktop coordinator on 2026-12-18 (section 7); the rest is a proposal until the OS coordinator decides it.**

The desktop (compositor, shell, apps; kit, T074) needs a place to run on our image. This spec is that place: what exists after a user signs in, what runs as whom, under which names, and what the compositor is given. It is the contract the desktop builds on. It builds no sign-in screen, display manager, daemon or setting; section 6 says how a sign-in screen will fit.

## 1. In one page

| What | Name | Runs as | Where (cgroup) |
| --- | --- | --- | --- |
| The session | `rouge-session@USER.service` (system unit, instance = user name) | the user, after PAM | its leader in `user-UID.slice/session-ID.scope` |
| The logind session | opened by PAM service `rouge-signin` (spec 26 section 9) | | seat0, virtual terminal 8, type `wayland`, class `user` |
| The user's services | `user@UID.service` (systemd's user manager, started by `pam_systemd`) | the user | `user-UID.slice/user@UID.service` |
| The compositor | `rouge-compositor.service` (user unit) | the user | `user@UID.service/session.slice/rouge-compositor.service` |
| The session is up | `graphical-session.target` (systemd's user target) | | active only while the compositor is ready: down from the compositor's stop until it is ready again, restarts included (section 3) |
| Apps | started by the shell through the user manager | the user | `app.slice`, one scope per instance (spec 32 section 2) |

The order: the user signs in (`rouge-accounts signin`, or later the sign-in screen through PAM), which opens the encrypted folder; then `rouge-session@USER.service` starts; PAM opens the logind session; the leader hands the session's variables to the user manager and starts `rouge-compositor.service`; the compositor opens its seat through logind and listens; it puts `WAYLAND_DISPLAY` in the manager's environment and reports ready; `graphical-session.target` becomes active, and with it whatever the desktop hangs off that target. "The session is up" means the compositor is ready, and nothing more.

No new privileged program: the only root parts are systemd, logind and PAM, as they come, and one system unit file. Nothing new listens on a socket.

## 2. The session unit and its leader

`rouge-session@.service` (TEST image today: `os/files/test-session/`):

- `User=%i`, `PAMName=rouge-signin`. systemd runs PAM's `account` and `session` stacks, not `auth`: the password was already checked when the folder was opened. `rouge-signin`'s account stack asks the account service whether the account exists; its session stack sets the folder's variables (spec 04 section 9.3), the keyring and limits, and `pam_systemd` registers the session with logind.
- `TTYPath=/dev/tty8` with `StandardInput=tty-force`, so PAM passes the terminal and logind puts the session on seat0, virtual terminal 8. `Environment=XDG_SESSION_TYPE=wayland XDG_SESSION_CLASS=user XDG_SESSION_DESKTOP=rouge XDG_CURRENT_DESKTOP=Rouge` (read by `pam_systemd`; `XDG_CURRENT_DESKTOP` also picks the portals' backends).
- `ExecStartPre=+chvt 8`: the terminal on screen is the session's, so logind makes it the active session. `ExecStopPost=+chvt 1` afterwards.
- `AssertPathIsMountPoint=/home/%i`: the folder must be open.
- logind moves the leader into the session's scope (`session-ID.scope`); systemd still tracks it as the unit's main process. Shown in G3.

The leader (`leader`, a short shell script, as the user): waits for the user manager to answer, runs `systemctl --user import-environment XDG_SESSION_ID XDG_SEAT XDG_VTNR XDG_SESSION_TYPE XDG_SESSION_CLASS XDG_SESSION_DESKTOP XDG_CURRENT_DESKTOP`, then `systemctl --user start rouge-compositor.service`, and then reads the unit's state once a second until it is final: `inactive/dead` or `failed/failed` (or the manager no longer answers, at sign-out). A compositor that dies and is being restarted (`activating/auto-restart`) does not end the session. It does not use `systemctl start --wait`, which returns at the first death of a unit with `Restart=` (seen with systemd 259 in a user manager, T208): the session would end at the first crash. On SIGTERM it stops the compositor, takes the variables out of the manager's environment and exits.

If the compositor fails before it is ready on its first start, `systemctl --user start` fails; the leader then stops the unit (which cancels the restart that `Restart=on-failure` had scheduled), resets it, and exits 1, which ends the session (T237). Before this, the unit went on restarting the compositor in a logind session that no longer existed ("libseat: Failed to open session: No such device or address") until its start limit. The leader does it, and not a dependency, because a user unit cannot depend on the system unit or on the logind session; the leader is the one process that lives exactly as long as the session. A failure on a later restart needs nothing more: the unit restarts within its limit, then fails, and the leader ends the session (section 5). Past its start limit the unit is left `failed` for whoever looks; the next session's leader resets it.

The leader is the one place that prepares the user's manager before the compositor starts (variables today), and takes it back in the same place at the end.

Virtual terminal 8: above logind's automatic gettys (1 to 6) and the graphics test tool's 7 (`rouge-test-graphics`, which still starts anvil as root for the driver tests and is unchanged).

## 3. The compositor unit: the contract

One user unit, `rouge-compositor.service`. The TEST image installs it with anvil (`/usr/libexec/rouge-test/session/compositor`), and the session's leader runs ours (`/usr/libexec/rouge-compositor`, `rouge/compositor.bst`) in it by default, through a drop-in in the user's runtime units that replaces only the TEST lines (T301); `rouge-session start USER --compositor anvil` runs the unit as installed. The desktop's element ships its own unit of the same name (T074), and the image ships exactly one.

The unit, as the desktop's must be:

```ini
[Unit]
Upholds=graphical-session.target
Before=graphical-session.target
Wants=graphical-session-pre.target
After=graphical-session-pre.target
StartLimitBurst=3
StartLimitIntervalSec=60

[Service]
Slice=session.slice
Type=notify
NotifyAccess=main
ExecStart=...
ExecStopPost=-/usr/libexec/rouge-test/session/compositor-stopped   # path moves with the leader (section 7, question 1)
ExecStopPost=-/usr/bin/systemctl --user stop graphical-session.target
Restart=on-failure
RestartSec=1
```

and, shipped by the base system with the session (not by the desktop), a drop-in for the target, `graphical-session.target.d/50-rouge-compositor.conf`:

```ini
[Unit]
Requisite=rouge-compositor.service
After=rouge-compositor.service
```

Lines of the TEST unit (`os/files/test-session/rouge-compositor.service`, each marked `TEST` there) that the desktop's unit drops: `NotifyAccess=all` (the TEST wrapper, a shell, sends `READY=1` for anvil; the desktop's compositor sends it itself and says `main`), `EnvironmentFile=-/run/rouge-test-session/compositor.env` (anvil's options from `rouge-session`), the description naming anvil, and its `ExecStart=`. `TimeoutStartSec=60` and `TimeoutStopSec=10` are the TEST unit's values; the desktop may choose its own. No `SuccessExitStatus=`: a stop must end in exit 0 (item 5 below).

**`graphical-session.target` is active only while a compositor is ready** (T237; the desktop's coordinator found the fault, the form is our choice, measured with systemd 261.5). The fault: after the compositor was killed the target was active again 2 ms after its stop, while no compositor ran for 1.4 s. When a unit goes from its death to `auto-restart`, systemd counts it as activating and starts its `Wants=` (and `Upholds=`) at once. The form above: the compositor `Upholds=` the target (started once the compositor is ready, and again after each restart), `ExecStopPost=` stops the target and waits for it (not `--no-block`: it must be down before the restart), and the target's drop-in `Requisite=` refuses the early start while the compositor is not active (it may log one harmless "Dependency failed" line per restart). Measured: the target is down from the compositor's stop-post (a few tens of ms after its death, while the unit shows `deactivating`) until the compositor is ready again; `RestartSec=` is honoured; the third death in the first minute still ends the session. Other forms tried and dropped: `BindsTo=` on the target's side, alone or with `Upholds=`, made systemd restart the compositor at once, skipping `RestartSec=`; `BindsTo=` on the compositor's side (systemd 259, T208) kept the target active through a restart.

What is stopped with the target, and what brings it back: every unit `PartOf=graphical-session.target` (the desktop's helpers, at the end of this section) stops when the target stops, and every unit `WantedBy=` it starts again when the compositor's `Upholds=` starts the target, after the compositor is ready. A unit that is only `After=` the target is not stopped. The compositor's restart is never cancelled by the target, because nothing in the target's direction stops the compositor.

**When the kernel ends a process of the compositor's unit for lack of memory, the session goes on** (T704, T809). The desktop's parts (the menu bar, later the notifications, the dock and the launcher) are one program that the compositor starts inside its own unit. By default systemd ends a whole unit when the kernel kills one of its processes, and here that would be the session. So the unit says `OOMPolicy=continue`: the compositor starts the lost program again by itself and the windows stay. If the compositor is the one killed, its unit has ended and `Restart=` applies as for any crash.

What the compositor is given, in its environment (from the user manager): `XDG_RUNTIME_DIR` (`/run/user/UID`), `XDG_SESSION_ID`, `XDG_SEAT=seat0`, `XDG_VTNR=8`, `XDG_SESSION_TYPE=wayland`, `XDG_CURRENT_DESKTOP=Rouge`, the session bus address, and the folder's variables from `rouge-signin`.

What the compositor must do:

1. Open its seat through libseat's **logind** backend (`LIBSEAT_BACKEND=logind`; there is no seatd, T140). **The trap, and how it is closed:** the compositor runs in the user manager's cgroup, not in the session's scope, so logind cannot find its session from its process (`sd_pid_get_session` fails). libseat's logind backend reads `XDG_SESSION_ID` first, and the leader put it in the manager's environment; so the compositor takes control of exactly that session (logind allows it: same user). G3 checks that our compositor runs with that `XDG_SESSION_ID`, in `session.slice`, and holds the screen's DRM device and input devices, which a user cannot open without logind (G6 the same for anvil). libseat's own fall-back (the user's "display" session, `sd_uid_get_display`) would also find it, but is not relied on.
2. Make its socket in `XDG_RUNTIME_DIR`, then put `WAYLAND_DISPLAY` in the user manager's environment (`systemctl --user set-environment`, or the D-Bus call `SetEnvironment`, or `dbus-update-activation-environment --systemd`), then send `READY=1`. Every service ordered after `graphical-session.target`, and every app started through the manager, then finds the compositor without being told; G3 proves it for a client and for a Flatpak app.
3. `WAYLAND_DISPLAY` (and `DISPLAY` later) leaves the manager's environment when it stops, so that after a crash nothing is pointed at a dead socket: the unit's `compositor-stopped` does it, whatever the compositor did.
4. End when its seat goes away for good (the logind session removed). Not required of the TEST compositor (section 5 says what ends it).
5. **Exit 0 on SIGTERM** (T237), so that a stop asked for leaves the unit `inactive`, not `failed`; any other end is a failure, restarted within the limit. anvil dies by the signal (status 143); the TEST wrapper turns that into 0 only after a SIGTERM it was sent, so a signal from anyone else still counts as a crash.
6. **Remove its own socket and lock on a clean exit** (T237). After a kill it cannot: the unit's `compositor-stopped` (`ExecStopPost=`, as the user, after every stop) removes the socket the manager's `WAYLAND_DISPLAY` names and its `.lock`, unless the lock is held by a live process (a compositor still listening there is never touched), then unsets the variable. In the TEST image ours runs with its control socket, `NAME.control`, which is removed with them on the same condition. A compositor finds its socket name afresh at each start (`wayland-0`, `wayland-1`, ...), and may reuse a dead name.

Items 5 and 6 come from the desktop's coordinator's report (T237); the way the unit closes them (the wrapper's mapping, `compositor-stopped`) is our choice and is what the desktop's compositor can rely on even if it is killed. The desktop's coordinator confirmed both items as written on 2026-12-19, and that its own unit keeps the shape of the target's dependencies above (`Upholds=` and `Before=` on the unit, our drop-in on the target, the two `ExecStopPost` lines); its compositor was seen to keep both on the lab desktop.

A crash: the unit restarts the compositor (`Restart=on-failure`), in the same logind session, up to the start limit. `StartLimitBurst=3` within 60 s counts starts, the first included: in a session's first minute the third death ends the session; later, three restarts within a minute are allowed and the fourth death ends it. Past the limit the unit fails, the leader ends the session, and the user is back at sign-in. What survives a restart: the session, the sign-in, the open folder. **Nothing is promised to clients across a restart**: their connection to the dead compositor is gone, they exit, and restarting the ones that should come back (the shell's own, for example) is the desktop's. G5 shows it in the TEST image. A compositor that fails before it is ready on its first start ends the session once (section 2).

Expected messages, not faults:

- Under logind a compositor may log "Unable to become drm master, assuming unprivileged mode" (Smithay) and still drive the screen: logind, not the compositor, holds DRM master for the session and hands the device over through libseat (seen by the desktop's coordinator with anvil and with its own compositor, T237).
- At stop Smithay logs "Failed to restore previous state" (Invalid argument in the desktop's VM, Permission denied on the lab desktop): it tries to put back the display state it found at start. Harmless now; it matters for handing the picture over without a flash later ([35-early-picture.md](35-early-picture.md) section 3).

Reading a user's units as root: `systemctl -M USER@ --user cat UNIT` is refused on the image ("Cannot remotely cat units."). It is systemctl itself, not polkit: `cat` reads the unit files from the caller's own file system and works on the local transport only (`show`, `status` and `is-active` work over `-M`). Run it as the user instead (`setpriv --reuid=UID ... systemctl --user cat`), or read the paths `rouge-session status USER` prints (`FragmentPath`, `DropInPaths`). A note, not a line to fix.

The contract does not require a shell unit: whether the shell is a process of its own is undecided on the desktop's side. Reserved names: `rouge-shell.service` if it is one; the desktop's helpers take the prefix `rouge-`. Each is a user unit with `PartOf=graphical-session.target`, `After=graphical-session.target` and `WantedBy=graphical-session.target`, in `session.slice` (spec 32 section 2, where `compositor.service` and `shell.service` are placeholders for these names). Apps are transient scopes in `app.slice`, made through the user manager, one per instance (spec 32 section 2). An app of ours that runs without a window (D225) is instead the one unit `app-<id>.service` that the framework writes for it (spec 32, section 1.1), started on demand through the session bus. Files, which the owner said starts at sign-in with no window (D225, point 1), is wanted by `graphical-session.target` and, by a drop-in of the image, `After=` and `PartOf=` it like the desktop's helpers, in `app.slice` (T519; [os/docs/apps.md](../os/docs/apps.md)).

## 4. What else is in the session today

Recorded by G4 on every build. Base run 50405309648 (2026-12-18), in the user's manager while anvil ran:

- **Session bus:** `dbus.socket` and `dbus.service` (dbus-daemon; no dbus-broker), active.
- **PipeWire:** `pipewire.socket`, `pipewire.service`, `pipewire-pulse.socket` and `.service`, `wireplumber.service`: enabled and running; `pipewire-0` in the runtime folder.
- **Portals:** the frontend `xdg-desktop-portal` is in the image (D-Bus activated, not started by G4) and `xdg-document-portal` runs; **no backend**: `/usr/share/xdg-desktop-portal/portals/` does not exist and there is no `portals.conf`.
- **System values:** in the TEST/dev image, the framework's helper `kit-system` (`/usr/lib/rouge/kit/kit-system`, T571) is a child of the app that reads a value, not a unit of the session: it reads UPower on the system bus, and starts `pw-dump --monitor` and `wpctl` from `/usr/bin` for the sound output, as that app's user (G9).
- **Also there:** Xwayland (the program), the accessibility bus (`at-spi-dbus-bus`), `graphical-session-pre.target` and `graphical-session.target` active with the compositor.

What a desktop session still lacks, each a later task (none built here):

1. Portal backends and a `rouge-portals.conf` keyed on `XDG_CURRENT_DESKTOP=Rouge`: file chooser, screenshot and screen cast, settings (colour scheme), notifications, and the rest the desktop implements or picks (the desktop's choice; the OS ships the configuration's place).
2. rtkit (`rtkit-daemon` is not in the image): the compositor's real-time priority (spec 32 section 2) and PipeWire's.
3. A secrets service (`org.freedesktop.secrets`; no gnome-keyring): apps' stored passwords.
4. A polkit agent in the session (polkit is in the image; nothing answers its prompts in a graphical session).
5. Xwayland started by the compositor (`DISPLAY` in the manager, D118): the desktop's part, with the contract's rule to take `DISPLAY` out when it stops.
6. The session's VT and greeter questions of section 7.

## 5. How the session ends

- `rouge-session stop USER` (TEST image), which is `systemctl stop rouge-session@USER.service`: the leader stops the compositor (which exits 0: the unit is left `inactive`, result `success`, with no socket in the runtime folder), the PAM session closes, logind removes the session, the screen goes back to virtual terminal 1. Shown in G3.
- The compositor ends for good (it quits, or dies past its start limit): the leader sees the unit inactive or failed and exits, which ends the session. A death within the limit is a restart, not an end (section 3). Shown in G5, with no socket left after the start limit.
- The compositor fails before it is ready on its first start: the leader stops and resets the unit and exits 1 (section 2). Shown in G5.
- Sign-out (`rouge-accounts signout USER`): the account service ends every program of the user, the leader and the compositor with them, and stops the user manager (spec 26). Shown in G3: the folder is not busy, sign-out exits 0, no process of the user is left. Before its first signal it tells the compositor, if `$XDG_RUNTIME_DIR/rouge-compositor/session` is there: `com.rougeos.Session.Ending()`, answered within 1 s when the compositor's record and pictures are written (spec 26 section 6.6; LV3). The word is never taken back. At a restart or a shutdown the login service gives it, to a `delay` line the compositor holds; at the end of the session alone the compositor's own SIGTERM is it.
- How long the end may take: a user unit that ignores SIGTERM holds the stop of the user manager, and so a restart, for its stop timeout: 5 s for each program and 30 s for all of a person's programs together, whatever stops them (`50-rouge-user-stop.conf`, `50-rouge-user-manager-stop.conf`, and `50-rouge-session-stop.conf` for a program in the login session itself; T878). A unit that needs longer states its own limit, up to those 30 s. With a program that ignores the order to end, the folder is closed 6.3 s after the restart is asked for; with systemd's own limits it was 92.3 s (test `LV1`, x86_64). BlueZ's `mpris-proxy` does not always end when told to: seen when a session ended within a second of its start (on both architectures: 3 of 120 such stops in an aarch64 VM, 1 of 30 in an x86_64 run, none in 90 with half a second between the two; T213), and in a session a minute old, on a real computer (T1518). It keeps no state, so the image ends it with SIGKILL at once and counts that as a success (`50-rouge-mpris-proxy-stop.conf`). The services guest test starts and stops a user manager 30 times in every run and fails on a stop over 2 s, naming the unit that held it. A new unit in the session is held to the same.
- Not covered: the leader killed with SIGKILL leaves the compositor running without a seat until sign-out (item 3 of section 3 is what closes it).

### Work under way when the session ends (T859)

A copy of 200 photos should not be cut in half because its person signs out without a thought. So the desktop asks first. The base ends a session as it always does, and adds no service for this: the login service already keeps a list of work under way.

- **An app takes a line when work begins:** `Inhibit("shutdown", <its name>, <the work, in the person's language>, "block-weak")` on `org.freedesktop.login1`. The answer is a file descriptor; closing it takes the line away, and so does the end of the app, a crash included.
- **The desktop reads the list before a sign-out, a restart or a shutdown** (`ListInhibitors`): the kind, the text, the person and the process of each line. It takes the lines of the kind `shutdown` that belong to the person who is leaving, and shows one question: finish first, or end now.
- **Which app it is comes from the process, never from the name in the line.** An app of the image and an installed app each run in a unit named after the app; the name in the line is whatever its writer chose.
- **A line must never hold the person** at the screen, once they choose to end. This is not true yet. The login service ignores such a line only for its own account: with a line of another account, a restart or a shutdown asks for an administrator's password, and any ordinary program may take a full `block`, which holds its own person too. A rule in the image cannot repair it, because the login service does not say whose line is in the way, and the system's own must hold (firmware being written). So the desktop will not ask the login service: it makes one call to the base, which is being designed (T878).
- **The end itself is as above:** SIGTERM, then by force after 5 s, for every app; a unit that states a longer limit of its own has at most 30 s.
- **The text is public.** Any program of any account can read every line. It says what the work is and how many, never the name of a file, a folder, a disk or a person.
- **An app must still survive the end.** A power cut, an empty battery and a forced end ask nobody. The question saves the person's time; it does not make the work safe.

Tried on the image on 2026-12-23: a program in an app's own unit (`app-<id>.service`) adds such a line without a password. The list gives its text and its process, an account without any rights reads it too, and the line is gone when the unit stops. While it stands, the login service still answers that its own person can restart.

Open: a sandboxed app cannot reach the login service. It could ask through the desktop portal's `Inhibit`, whose backend is ours to write (T341); whether a sandboxed app may ask the person to wait is the owner's to rule on. The dialog and the framework's side are the desktop's (T858).

## 6. The sign-in screen (not built)

It is drawn by the desktop, runs before anyone is signed in, and hands over to the user's session. Three ways, with what each needs from the base system:

**A. A greeter session of its own, then a separate user session (lean).** A system user `rouge-greeter` gets the same shape as a user: `rouge-greeter.service` with `PAMName=rouge-greeter` (session stack only, class `greeter`), on virtual terminal 1, running the desktop's compositor in greeter mode. It takes the password and asks a small root helper, started per request by socket activation (`Accept=yes`, reachable by `rouge-greeter` only), to run PAM `rouge-signin`'s `auth` (opens the folder) and then `systemctl start rouge-session@USER.service`. The greeter's session ends; the user's session starts on terminal 8 and logind switches. Needs: a system user, two units, one small privileged helper reachable only by that user, and the same compositor binary able to run as a greeter. This is how GDM and greetd work, and it keeps the user's session exactly as section 1 has it, whoever started it.

**B. The user's compositor draws the sign-in screen and stays.** One compositor, started as the greeter, would have to change user after sign-in. A process cannot become another user, and logind ties the seat to one user's session, so this means a root compositor or passing the seat's devices between processes. Needs: privilege in the compositor. Not recommended.

**C. greetd as the daemon, with our greeter as its client.** greetd (not in freedesktop-sdk) runs PAM and starts the session command as the user; its greeter talks to it over a socket. Needs: a new element and a root daemon reachable by the greeter, and its session would start the leader of section 2 directly rather than our template unit. Less of our own code than A, more surface than A's per-request helper.

The lean is A: it adds nothing to a user's session, and its one privileged piece answers one user.

## 7. Open questions

For the OS coordinator:

1. Move `rouge-session@.service` and the leader from the TEST image to the product image when the desktop's element lands (T074), or keep them in the desktop's element?
2. The virtual terminal: fixed at 8 while there is one graphical session at a time. A sign-in screen (section 6) and fast user switching would need one per session; both are out of scope now.
3. The account service's `account` stack answers "the account exists"; should starting a session also require the folder to be open (today the unit asserts the mount)?
4. Who may start a session: today root only (`systemctl start`). A sign-in screen needs a path for its helper (section 6, A).

Agreed with the desktop coordinator, 2026-12-18:

5. The unit's name and skeleton: `rouge-compositor.service`, as in section 3, with `NotifyAccess=main` in the desktop's unit (it sends `READY=1` itself), and `WAYLAND_DISPLAY` (later `DISPLAY`) taken out of the manager's environment when it stops. (The target's dependencies changed on 2026-12-19, T237, after the desktop's coordinator's report: section 3. Not yet confirmed by them: items 5 and 6 of section 3, exit 0 on SIGTERM and the socket's removal.)
6. Readiness: `WAYLAND_DISPLAY` set in the manager before `READY=1`. "The session is up" means the compositor is ready and nothing more.
7. A crash: `Restart=on-failure` with `StartLimitBurst=3` and `StartLimitIntervalSec=60`; past the limit the session ends and the user is back at sign-in. The session, the sign-in and the open folder survive a restart; clients do not, and nothing is promised for them (section 3; G5).
8. The seat is found by `XDG_SESSION_ID` (section 3, item 1); the desktop's units hang off `graphical-session.target`; no shell unit is required; reserved names `rouge-shell.service` (the desktop's one program, D236) and the prefix `rouge-` for helpers; apps are transient scopes in `app.slice`, one per instance.

Agreed with the desktop's coordinator on 2026-12-19 (between the two coordinators, not an owner decision): `XDG_CURRENT_DESKTOP=Rouge` is the value the portal configuration is keyed on, so the file is `rouge-portals.conf` and the desktop's own backend registers for `Rouge`.

## 8. Tests

- **G3** (integrity, graphics group, every base run): the whole path in a VM with a virtio display: create, sign in, `rouge-session start` with no option (ours, through the leader's drop-in, choosing pixman itself on the card's software EGL device), the logind session's properties, our compositor's user, cgroup, session and devices, `graphical-session.target`, our client and a Flatpak app (`com.rougeos.test.Wayland`, only `sockets=wayland`, made by `os/tests/flatpak-repo.sh DIR wayland`) each drawing their colour on the screen as read through QEMU, then stop (the compositor's unit inactive with result success, no socket left) and sign-out, then sign-out alone with a session running.
- **G4**: records what else the session has (section 4).
- **G5**: a crash: ours killed is restarted in the same logind session (same leader, devices taken again), `graphical-session.target` goes down and up and a unit `PartOf=` it is restarted, our client draws again; the two units' states sampled in the VM across the kill, with the target never active while the compositor is not ready (it fails on the units before T237); one live socket after the restart, the one the manager names; a client connected at the kill exits; then, in a new session, the third death within a minute ends the session cleanly, leaves no socket, and sign-out still works; then ours, given a DRM device that does not exist, failing before ready on its first start ends the session once, its unit not restarting, the leader's exit not 0.
- **G6**: `--compositor anvil` runs the unit as installed (anvil, the tool choosing software rendering), a client draws, a kill is a restart, a stop is clean; `--software` without the option is refused; the next start without it is ours.
- `rouge-session start USER --compositor anvil` (TEST image) chooses anvil's rendering itself: software when the screen's card (the first with a connected connector) is virtio-gpu without virgl (the virtio device's feature bit 0, from sysfs), or a plain framebuffer or 2D card (simpledrm, efifb, bochs, qxl, cirrus, vkms, ast, mgag200); otherwise hardware (the lab desktop's Nvidia). It prints which and why; `--software` and `--hardware` override it. The desktop's compositor decides for itself; this is for anvil only.
- On the lab desktop (Nvidia): the commands in `os/files/test-session/rouge-session`'s header; extra environment for the compositor goes in `ROUGE_SESSION_ENV`, as `ROUGE_GFX_ANVIL_ENV` does for `rouge-test-graphics`.
