---
id: T1315
title: Launches: an app opens when the program that asked has already ended (gio launch)
status: done
owner: t1315-gone-caller
area: kit
created: 2026-12-24
updated: 2026-12-24T10:03Z
---

## Goal

Seen on the test PC on 2026-12-24 by the OS coordinator: `gio launch` on the entry of Files does nothing, twice of two. The app writes: "a launch (Activate) was refused: the caller's process could not be read".

gio sends its call on the session bus and ends at once. When Files asks the bus who called, nobody is there any more. The same call from a program that waits for its answer opens the window. A script's open and xdg-open are often in the first case.

The owner counts a start from a terminal or from another app as a real one (T511), so this has to work.

The coordinator's leaning: leave the rule about unknown callers as it is, and stop inviting such calls. The entry on the image says `DBusActivatable=true`, which tells every standard launcher to call the bus itself. Without that line they run the entry's `Exec`, our own start, which stays until it has its answer. Our own launcher goes on calling the bus, by a sign of our own or by the service file that is there already.

The other way is to take a call to show a window or to open a file from a caller that has gone. It lets a sandboxed app past a rule by ending quickly, so it is the second choice, and it needs outside readers.

## Done when

- [x] gio launch and xdg-open, run from a script that ends at once, open the app's window: with the app running, and with it not running. Each ten times, on arm64 and x86_64.
- [x] A file, a folder and one of our links reach the app the same way, whole, with odd characters in the name.
- [x] The window comes forward when the press that led to it allows it, by the rules of T511.
- [x] A sandboxed app, and a caller nobody can identify, are refused as today. No rule about callers is looser than before, or the change was read by both outside readers.
- [x] Our own launcher and dock still call the app directly; their time from press to window is the same as before.

## Log

- 2026-12-24T07:33Z assigned: t1315-gone-caller
- 2026-12-24T07:34Z started
- 2026-12-24T07:34Z Branch kit/t1315-gone-caller made from 39eec92f5. Reading the launch rules and every reader of DBusActivatable before building.
- 2026-12-24T07:43Z Step 1 done (runs 51537439285, 51537875383): fault reproduced, gio launch 0/10 running and not running.
  - Exec path: 36 ms running / 117 ms not running to first frame, against 9 / 77 ms by the bus.
  - xdg-open on Rouge never uses the bus; links need %U.
  - Facts sent to kit-coordinator; going on to build: drop DBusActivatable, --uris %U for apps with links, a sign of our own for our launcher.
- 2026-12-24T08:00Z Held by the coordinator. The approved form takes DBusActivatable out of the entry, and then a caller that waits for the answer may be told success where Files refuses a folder outside Home. D504 promises that caller an error.
  - Today's entry and the new one are measured side by side for the callers that wait and those that leave. First candidate: an app that declares kit.opensWithin keeps the bus entry, every other app loses it.
- 2026-12-24T08:10Z Held for D504 (coordinator). Measured, run gh-51541329357:
  - New entry: a waiting caller loses Files' refusal (gio open exit 0, GLib callback success); today exit 2 / error. xdg-open exits 0 on both.
  - Keeping DBusActivatable for Files would leave gio launch of Files broken (0 windows today).
  - Proposed two entries; waiting for the coordinator's answer. Nothing merged.
- 2026-12-24T08:16Z Decided by the coordinator after the measurement: an app that declares kit.opensWithin keeps DBusActivatable, every other app loses it. The rule about callers does not change.
  - Files is the only such app on main, so its entry stays as it is, and D504's error stays with it.
  - gio launch of Files by a program that ends at once stays a known limit, written in app-lifetime.md. xdg-open and gio open open it.
  - Not built: a second, hidden entry for folders, with a bus name of its own. It would give both, at a few hundred lines. To be looked at again if somebody meets the limit.
  - Before it lands: why one start in ten showed no window on x86_64, and why the check stopped there.
- 2026-12-24T08:18Z Held for D504 lifted: the coordinator chose (a) (#9715). Built: an app with kit.opensWithin keeps DBusActivatable beside X-Rouge-OnBus; merged main. The first verification's two failures were the check's own: the tenth running round was the 11th call of one caller within a second, and launchers.py read a not-UTF-8 runs file as UTF-8. Final run to follow.
- 2026-12-24T09:17Z Head 03fd18cfc on kit/t1315-gone-caller (main merged) passed on arm64 (gh-51551155796) and x86_64 (gh-51551174236): kit-core 582/0, npm 1944 passed and 0 failed, launchers 10 of 10 in all four window checks.
  - Cause of the 9 of 10: the check's 11th call within a second from one caller, refused TooFast by the rate rule; reproduced on both with the old timing.
  - Known limit: gio launch of Files' entry from a program that ends at once is still refused (D504).
- 2026-12-24T09:20Z Read and taken into the tenth build (kit/joint-j0). Added there: the launchers' check leaves itself unjudged in an OrbStack machine, whose xdg-open opens on the Mac.
- 2026-12-24T09:42Z The tenth build's first run (51554349968) failed five checks of launchers: xdg-open with a file or a folder, status 3.
  - The cause is the checks' container, not the change: xdg-open asks the program `file` for a file's kind, and the plain container has none. The hosted jobs of this task ran in the container with the compilers, which brings it in.
  - `file` is now one of the container's packages, and the whole run is made again on the tree that lands.
- 2026-12-24T10:03Z checked: gio launch and xdg-open, run from a script that ends at once, open the app's window: with the app running, and with it not running. Each ten times, on arm64 and x86_64.
- 2026-12-24T10:03Z checked: A file, a folder and one of our links reach the app the same way, whole, with odd characters in the name.
- 2026-12-24T10:03Z checked: The window comes forward when the press that led to it allows it, by the rules of T511.
- 2026-12-24T10:03Z checked: A sandboxed app, and a caller nobody can identify, are refused as today. No rule about callers is looser than before, or the change was read by both outside readers.
- 2026-12-24T10:03Z checked: Our own launcher and dock still call the app directly; their time from press to window is the same as before.
- 2026-12-24T10:03Z done

## Result

On main in 09daf98aa: an app of ours opens from gio launch, xdg-open and other launchers, also when the program that asked ends at once, running or not, ten times of ten on both processor types; kit run 51558020255 (arm64 and macOS) and desktop run 51554354837 (both processors), read job by job.
The rule on who may ask is as it was. Our own launcher calls the app directly as before.
One known limit, chosen: gio launch of Files by a program that ends at once is still refused, since Files gives a caller the error it promised (D504). xdg-open and gio open open it.
