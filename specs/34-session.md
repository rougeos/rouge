# 34. A signed-in user's graphical session

**Status: proposed by the session agent (task T208, brick 1 of [os-plan.md](os-plan.md)), 2026-12-18. Built in the TEST image and tested in every build (integrity tests G3 to G5). The contract the desktop builds on (section 3) was agreed with the desktop coordinator on 2026-12-18 (section 7); the rest is a proposal until the OS coordinator decides it.**

The desktop (compositor, shell, apps; kit, T074) needs a place to run on our image. This spec is that place: what exists after a user signs in, what runs as whom, under which names, and what the compositor is given. It is the contract the desktop builds on. It builds no sign-in screen, display manager, daemon or setting; section 6 says how a sign-in screen will fit.

## 1. In one page

| What | Name | Runs as | Where (cgroup) |
| --- | --- | --- | --- |
| The session | `rouge-session@USER.service` (system unit, instance = user name) | the user, after PAM | its leader in `user-UID.slice/session-ID.scope` |
| The logind session | opened by PAM service `rouge-signin` (spec 26 section 9) | | seat0, virtual terminal 8, type `wayland`, class `user` |
| The user's services | `user@UID.service` (systemd's user manager, started by `pam_systemd`) | the user | `user-UID.slice/user@UID.service` |
| The compositor | `rouge-compositor.service` (user unit) | the user | `user@UID.service/session.slice/rouge-compositor.service` |
| The session is up | `graphical-session.target` (systemd's user target) | | active while the compositor is ready; down and up again across a restart of it |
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

Virtual terminal 8: above logind's automatic gettys (1 to 6) and the graphics test tool's 7 (`rouge-test-graphics`, which still starts anvil as root for the driver tests and is unchanged).

## 3. The compositor unit: the contract

One user unit, `rouge-compositor.service`. The TEST image fills it with anvil (`/usr/libexec/rouge-test/session/compositor`); the desktop's element ships its own unit of the same name (T074), and the image ships exactly one.

The unit, as the desktop's must be:

```ini
[Unit]
Wants=graphical-session.target
Before=graphical-session.target
Wants=graphical-session-pre.target
After=graphical-session-pre.target
StartLimitBurst=3
StartLimitIntervalSec=60

[Service]
Slice=session.slice
Type=notify
NotifyAccess=main  # the desktop's compositor sends READY=1 itself; the TEST unit, whose shell wrapper sends it, says all
ExecStart=...
ExecStopPost=-/usr/bin/systemctl --user unset-environment WAYLAND_DISPLAY   # and DISPLAY, once there is Xwayland
ExecStopPost=-/usr/bin/systemctl --user --no-block stop graphical-session.target
Restart=on-failure
RestartSec=1
```

Why `Wants=` and a stop in `ExecStopPost=` rather than `BindsTo=graphical-session.target`: measured in a user manager (systemd 259, T208), with `BindsTo=` the target stayed active through an automatic restart of the compositor (its `StopWhenUnneeded=` sees the unit activating again) and a helper `PartOf=` the target kept running against the dead compositor's successor; with `Wants=` and the stop in `ExecStopPost=` (which runs on every stop, restarts included), the target goes down and up with the compositor and the helper is restarted. A stop of the target never stops the compositor in this shape, so nothing cancels its restart.

What the compositor is given, in its environment (from the user manager): `XDG_RUNTIME_DIR` (`/run/user/UID`), `XDG_SESSION_ID`, `XDG_SEAT=seat0`, `XDG_VTNR=8`, `XDG_SESSION_TYPE=wayland`, `XDG_CURRENT_DESKTOP=Rouge`, the session bus address, and the folder's variables from `rouge-signin`.

What the compositor must do:

1. Open its seat through libseat's **logind** backend (`LIBSEAT_BACKEND=logind`; there is no seatd, T140). **The trap, and how it is closed:** the compositor runs in the user manager's cgroup, not in the session's scope, so logind cannot find its session from its process (`sd_pid_get_session` fails). libseat's logind backend reads `XDG_SESSION_ID` first, and the leader put it in the manager's environment; so the compositor takes control of exactly that session (logind allows it: same user). G3 checks that anvil runs with that `XDG_SESSION_ID`, in `session.slice`, and holds the screen's DRM device and input devices, which a user cannot open without logind. libseat's own fall-back (the user's "display" session, `sd_uid_get_display`) would also find it, but is not relied on.
2. Make its socket in `XDG_RUNTIME_DIR`, then put `WAYLAND_DISPLAY` in the user manager's environment (`systemctl --user set-environment`, or the D-Bus call `SetEnvironment`, or `dbus-update-activation-environment --systemd`), then send `READY=1`. Every service ordered after `graphical-session.target`, and every app started through the manager, then finds the compositor without being told; G3 proves it for a client and for a Flatpak app.
3. Take `WAYLAND_DISPLAY` (and `DISPLAY` later) out of the manager's environment when it stops (`ExecStopPost=` above), so that after a crash nothing is pointed at a dead socket.
4. End when its seat goes away for good (the logind session removed). Not required of the TEST compositor (section 5 says what ends it).

A crash: the unit restarts the compositor (`Restart=on-failure`), in the same logind session, up to the start limit. `StartLimitBurst=3` within 60 s counts starts, the first included: in a session's first minute the third death ends the session; later, three restarts within a minute are allowed and the fourth death ends it. Past the limit the unit fails, the leader ends the session, and the user is back at sign-in. What survives a restart: the session, the sign-in, the open folder. Clients do not, and the contract promises nothing for them. G5 shows it in the TEST image.

The contract does not require a shell unit: whether the shell is a process of its own is undecided on the desktop's side. Reserved names: `rouge-shell.service` if it is one; the desktop's helpers take the prefix `rouge-`. Each is a user unit with `PartOf=graphical-session.target`, `After=graphical-session.target` and `WantedBy=graphical-session.target`, in `session.slice` (spec 32 section 2, where `compositor.service` and `shell.service` are placeholders for these names). Apps are transient scopes in `app.slice`, made through the user manager, one per instance (spec 32 section 2).

## 4. What else is in the session today

Recorded by G4 on every build. Base run 50405309648 (2026-12-18), in the user's manager while anvil ran:

- **Session bus:** `dbus.socket` and `dbus.service` (dbus-daemon; no dbus-broker), active.
- **PipeWire:** `pipewire.socket`, `pipewire.service`, `pipewire-pulse.socket` and `.service`, `wireplumber.service`: enabled and running; `pipewire-0` in the runtime folder.
- **Portals:** the frontend `xdg-desktop-portal` is in the image (D-Bus activated, not started by G4) and `xdg-document-portal` runs; **no backend**: `/usr/share/xdg-desktop-portal/portals/` does not exist and there is no `portals.conf`.
- **Also there:** Xwayland (the program), the accessibility bus (`at-spi-dbus-bus`), `graphical-session-pre.target` and `graphical-session.target` active with the compositor.

What a desktop session still lacks, each a later task (none built here):

1. Portal backends and a `rouge-portals.conf` keyed on `XDG_CURRENT_DESKTOP=Rouge`: file chooser, screenshot and screen cast, settings (colour scheme), notifications, and the rest the desktop implements or picks (the desktop's choice; the OS ships the configuration's place).
2. rtkit (`rtkit-daemon` is not in the image): the compositor's real-time priority (spec 32 section 2) and PipeWire's.
3. A secrets service (`org.freedesktop.secrets`; no gnome-keyring): apps' stored passwords.
4. A polkit agent in the session (polkit is in the image; nothing answers its prompts in a graphical session).
5. Xwayland started by the compositor (`DISPLAY` in the manager, D118): the desktop's part, with the contract's rule to take `DISPLAY` out when it stops.
6. The session's VT and greeter questions of section 7.

## 5. How the session ends

- `rouge-session stop USER` (TEST image), which is `systemctl stop rouge-session@USER.service`: the leader stops the compositor, the PAM session closes, logind removes the session, the screen goes back to virtual terminal 1. Shown in G3.
- The compositor ends for good (it quits, or dies past its start limit): the leader sees the unit inactive or failed and exits, which ends the session. A death within the limit is a restart, not an end (section 3). Shown in G5.
- Sign-out (`rouge-accounts signout USER`): the account service ends every program of the user, the leader and the compositor with them, and stops the user manager (spec 26). Shown in G3: the folder is not busy, sign-out exits 0, no process of the user is left.
- Not covered: the leader killed with SIGKILL leaves the compositor running without a seat until sign-out (item 3 of section 3 is what closes it).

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

5. The unit's name and skeleton: `rouge-compositor.service`, as in section 3, with `NotifyAccess=main` in the desktop's unit (it sends `READY=1` itself), and `WAYLAND_DISPLAY` (later `DISPLAY`) taken out of the manager's environment when it stops.
6. Readiness: `WAYLAND_DISPLAY` set in the manager before `READY=1`. "The session is up" means the compositor is ready and nothing more.
7. A crash: `Restart=on-failure` with `StartLimitBurst=3` and `StartLimitIntervalSec=60`; past the limit the session ends and the user is back at sign-in. The session, the sign-in and the open folder survive a restart; clients do not, and nothing is promised for them (section 3; G5).
8. The seat is found by `XDG_SESSION_ID` (section 3, item 1); the desktop's units hang off `graphical-session.target`; no shell unit is required; reserved names `rouge-shell.service` (if the shell is its own process) and the prefix `rouge-` for helpers; apps are transient scopes in `app.slice`, one per instance.

Agreed with the desktop's coordinator on 2026-12-19 (between the two coordinators, not an owner decision): `XDG_CURRENT_DESKTOP=Rouge` is the value the portal configuration is keyed on, so the file is `rouge-portals.conf` and the desktop's own backend registers for `Rouge`.

## 8. Tests

- **G3** (integrity, graphics group, every base run): the whole path in a VM with a virtio display: create, sign in, `rouge-session start --software`, the logind session's properties, anvil's user, cgroup, session and devices, `graphical-session.target`, our client and a Flatpak app (`org.rouge.Test.Wayland`, only `sockets=wayland`, made by `os/tests/flatpak-repo.sh DIR wayland`) each drawing their colour on the screen as read through QEMU, then stop and sign-out, then sign-out alone with a session running.
- **G4**: records what else the session has (section 4).
- **G5**: a crash: anvil killed is restarted in the same logind session (same leader, devices taken again), `graphical-session.target` goes down and up and a unit `PartOf=` it is restarted, our client draws again; then, in a new session, the third death within a minute ends the session cleanly and sign-out still works.
- On the lab desktop (Nvidia): the commands in `os/files/test-session/rouge-session`'s header, with no `--software`; extra environment for the compositor goes in `ROUGE_SESSION_ENV`, as `ROUGE_GFX_ANVIL_ENV` does for `rouge-test-graphics`.
