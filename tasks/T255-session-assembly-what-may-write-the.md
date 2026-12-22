---
id: T255
title: Session assembly: what may write the places a user's session is built from
status: in-progress
owner: coordinator
area: os
created: 2026-12-19
updated: 2026-12-19T11:35Z
blocked: Stage one is done and reported; stage two (the test that a sandboxed app with the widest grant cannot change what the next session runs) starts when the services brick (T213) has merged, since both change the same test and element
---

## Goal

Security foundations, raised by the outside security reading of the desktop compositor's declarations reader (2026-12-19) and passed on by the desktop's coordinator.

The owner's rule: no app can take over the desktop (specs/15-desktop-guarantees.md).

A user's session is assembled by the user's systemd manager from places that by default include the user's own folder:
- unit files and drop-ins (a drop-in for rouge-compositor.service can replace the compositor or any unit of the session at the next sign-in),
- environment.d files (LD_PRELOAD reaches the compositor, NODE_OPTIONS every Node app of the desktop),
- and others of the kind (autostart entries, shell start files, D-Bus service files in the user's data folder).

So anything that can write there becomes the desktop at the next sign-in: an app granted 'the home folder', or any unsandboxed program of the person (T249).

To find out by trial on our image:
- exactly which places the session is assembled from under our folder layout (D25) and the session's variables (spec 34; T213 gives the user manager the XDG variables),
- which of them a sandboxed Flatpak app can write with each file grant our policy allows,
- and what it takes to close it: the session's units and environment read from the image only,
- or app grants that never include those places,
- or both.

Then a proposal

## Done when

- [x] A list, tried on our image, of every place a user's session is assembled from and who can write each
- [ ] A proposal with what each direction breaks, and the choice recorded as a decision
- [ ] The chosen closure built, with a test in which a sandboxed app that has the widest file grant cannot change what the next session runs

## Log

- 2026-12-19T09:53Z started
- 2026-12-19T09:54Z started
- 2026-12-19T09:54Z Coordinator: started with a measuring agent (stage one: the list by trial in a VM, and a proposal; nothing built). Told the desktop's coordinator
- 2026-12-19T10:02Z VM made from green main run 50464038359 (own folder, port 2297) and started
- 2026-12-19T10:07Z Main state measured: manager reads units, drop-ins, user.conf.d and environment.d from ~/.config and ~/.local, which the folder's read-only root cannot hold;
  - but dbus-daemon runs activation files from ~/config/xdg/data/dbus-1/services and ~/config/flatpak/exports/share/dbus-1/services, PipeWire runs context.exec from ~/config/xdg/config/pipewire, the autostart generator reads ~/config/xdg/config/autostart (target not started today).
  - Ten test Flatpak apps, one per grant (home, host, xdg-config/data/cache, ~/config, explicit paths, xdg-run): each got only ~/user under our override;
  - exported dbus/desktop files are rewritten to flatpak run, systemd and environment.d exports are dropped.
  - A user's own override (flatpak override --user) widens a grant to ~/config and the runtime's systemd folder.
- 2026-12-19T10:13Z PAM line state measured: with it the manager reads units, drop-ins, user.conf.d and environment.d from ~/config/xdg (compositor got marker variables, a target drop-in ran a unit).
  - Trials: a fixed SYSTEMD_UNIT_PATH drops generator and runtime units and still leaves user.conf.d;
  - the PAM line narrowed to XDG_STATE_HOME and XDG_CACHE_HOME closes all four and keeps StateDirectory/CacheDirectory, breaks ConfigurationDirectory.
  - No manifest grant lets a Flatpak app reach any session place; a user override can. Report written (stage one, nothing built or pushed); VM stopped.
  - Stage one finished, awaiting the coordinator.
- 2026-12-19T10:14Z Stage one is in (build/session-assembly/report.md, tried in a VM of main's image).
  - Against a sandboxed app the image already holds: ten test apps, one per file grant a manifest can ask for (home, host, the XDG folders, ~/config, explicit paths, the runtime folder), each ended with ~/user only, and none could write any place the session reads;
  - an app's exported files are rewritten to run inside its sandbox.
  - On main the user's manager reads no unit, drop-in or environment file from the person's folder (the paths cannot exist at its read-only root).
  - What does run code from the folder, writable by the person's own unsandboxed programs only: D-Bus activation files (one shadowed the image's portal), PipeWire's configuration, and the runtime unit folder.
  - Two things would open it: the services branch's PAM line as first written (it gave the manager the config and data variables, and a planted drop-in then reached the compositor), now being narrowed to the state and cache variables before that branch merges;
  - and a per-user Flatpak override, which is applied after our reset. Coordinator's choices: the narrowed line in T213;
  - not a fixed unit path (it broke generated and runtime units and left one place open);
  - the test 'a sandboxed app with the widest grant cannot change what the next session runs' goes into the accounts tests after T213 merges, as this task's stage two.
  - For the desktop's and the apps' design, as a rule to record: the store and Settings write only restrictions into per-user overrides, never a grant outside ~/user.
  - An unsandboxed program of the person is the person (T249), and nothing here is a wall against it
- 2026-12-19T10:14Z checked: A list, tried on our image, of every place a user's session is assembled from and who can write each
- 2026-12-19T11:35Z blocked: Stage one is done and reported;
  - stage two (the test that a sandboxed app with the widest grant cannot change what the next session runs) starts when the services brick (T213) has merged, since both change the same test and element
