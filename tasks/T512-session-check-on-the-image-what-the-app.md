---
id: T512
title: Session: check on the image what the app-lifetime design assumes of the session bus (T486)
status: done
owner: unassigned
area: os
created: 2026-12-22
updated: 2026-12-22T13:48Z
---

## Goal

The design for an app that outlives its last window (T486, kit/docs/proposals/app-lifetime.md on main) starts an app on demand through the session bus and rests on things only the image can show. Asked by the kit coordinator; none of it depends on the owner's pending answers.

To check on the image, each a yes or no with what was seen:

- the session bus starts a user unit for a name through a D-Bus service file with SystemdService=, in app.slice, with the session's environment;
- the bus gives a caller's process descriptor with its credentials, so that a reused process number cannot pass for another caller;
- a Flatpak app's filtered bus cannot call another app's name it was not given, and the host's runtime folder is not mounted in its sandbox;
- a start that arrives while the same unit is stopping is queued and not lost.

Later, once the owner has answered T486 (the kit coordinator will say): the desktop entry, service file and user unit shipped for each app that declares it runs without a window, generated from its declaration; the unit's name in spec 32's naming; the image's list of system app ids; an image test of activation.

## Done when

- [x] Each of the four points checked on the image and answered in this task, with what was seen
- [x] The kit coordinator told; anything that is a no named with what the design would have to change

## Log

- 2026-12-22T13:48Z started
- 2026-12-22T13:48Z Coordinator: the four points checked on the lab PC (x86_64, main's development image of 2d1085a0, the dev account signed in with the desktop session up; systemd 261.5, the session bus is dbus-daemon started with --systemd-activation). A stand-in app owned the name io.rouge.T512 through a D-Bus service file with SystemdService= and a user unit of Type=dbus in app.slice. All four are yes.
  - 1. Activation into a user unit: yes. With the unit inactive, a call to the name started it; the service's own control group read .../user@1000.service/app.slice/rouge-t512.service, and its environment held the session's values (WAYLAND_DISPLAY=wayland-1, XDG_CURRENT_DESKTOP=Rouge, XDG_SESSION_ID, XDG_DATA_HOME, the bus address). The service file's Exec was /bin/false, so the bus did not start it by itself.
  - 2. The caller's process descriptor: yes. GetConnectionCredentials on the session bus returns ProcessFD beside ProcessID, UnixUserID, UnixGroupIDs and LinuxSecurityLabel, as on the system bus.
  - 3. A Flatpak app's bus and runtime folder: yes. From inside the image tests' app, a call to the other program's name fails (ServiceUnknown, the proxy's refusal) and so does asking for its credentials; the only names it sees are the bus, the two portals and connection ids; it may own its own id and a name under it, and is refused any other name. Its runtime folder holds only app, bus, doc, flatpak-info, p11-kit and .flatpak: the compositor's socket is absent, and the 'bus' there is the proxy's filtered socket.
  - 4. A start behind a stop: yes. The stand-in lets go of its name on SIGTERM and takes 3 s to end. A call sent 0.5 s into the stop (unit 'deactivating') was held and answered by a NEW process 2.5 s later; nothing was lost or refused. A plain systemctl start during a stop also waits and ends active.
  - To know: a caller's identity for an app in a sandbox is the proxy's process, inside the app's own scope (os/docs/service.md), so tell callers apart by control group. The session bus has no policy file for names: any unsandboxed program of the person can own any name that is free, so an app's id can be taken first by another program of the same person.
  - Not checked: aarch64; a real app of ours in place of the stand-in.
  - Cleaned up: the unit, the service file, the test app and the scratch folder are removed; no failed units
- 2026-12-22T13:48Z checked: Each of the four points checked on the image and answered in this task, with what was seen
- 2026-12-22T13:48Z checked: The kit coordinator told; anything that is a no named with what the design would have to change
- 2026-12-22T13:48Z done
