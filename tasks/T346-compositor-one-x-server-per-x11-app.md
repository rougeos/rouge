---
id: T346
title: Compositor: one X server per X11 app
status: done
owner: t656-app-package
area: kit
created: 2026-12-21
updated: 2026-12-26T20:49Z
---

## Goal

The owner, 2026-12-21, answering the app permissions task (T277, recorded as D196 by the OS coordinator), on X11 apps: "One per app."

So each X11 app gets an X server of its own by the first release (D190): an X11 app can then not read another X11 app's windows, keys or clipboard through the X protocol.

The compositor's side is the desktop's: one Xwayland per client app, started when the app starts and ended with it, each app's windows kept apart from the others', with the clipboard and drags passed between them only by the compositor, as between Wayland clients.

The X server's element on the image is the OS coordinator's, built against where this is placed.

## Choice

Older apps installed as apps (Krita, VLC and others) run sandboxed. May the first release open them although a file or a picture cannot be dragged out of them yet?

Your answer settles downloaded programs: they do not run. This is the other half, about the older apps a person installs from the store.

Copy and paste works with every app, and dragging a file into them will work too. Only dragging something out of them does nothing at first. You would save it and open it from Files. It can come in a later version.

I recommend yes: few people would miss it, and waiting for it would hold back all of these apps.

1. Yes, dragging out comes later
2. No, these apps wait until it works

Lean: 1

## Answer

- 2026-12-26T11:31Z option 1: Yes, dragging out comes later

## Done when

- [x] A design note: how an X11 app is recognized and given its own X server (who starts it, its display and its authority file, its lifetime), what it costs in memory and start time per app (measured), and what crosses between apps (clipboard, drags) and how
- [x] Two X11 apps run under our compositor on two X servers; a check shows that the first cannot list, read or send keys to the second's windows, and that copy and paste between them works through the compositor
- [x] Both outside readings before it merges (any local app reaches it), findings fixed test-first
- [x] The OS coordinator has the element's needs (version, options) and where it sits in the session

## Log

- 2026-12-22T04:58Z assigned: unassigned
- 2026-12-23T13:27Z Coordinator (os): the Flatpak coordinator waits for this task to test a large video editor that needs X11, already packaged. As relayed by that agent, the owner prefers the system's own XWayland, one per app, to a private copy inside the package.
  - I tell it when this is on the lab PC.
- 2026-12-23T14:50Z started
- 2026-12-23T14:50Z The design note is being written, on its own branch; no code tonight.
- 2026-12-23T14:52Z assigned: t656-app-package
- 2026-12-23T15:01Z The reading is done and the measuring is queued for the shared slot of the build machines.
  - The two ways compared: the library's X11 window manager inside our compositor, or a small one of its own beside each app's server.
  - At hand and tried tonight: our compositor without a screen, the image's version of the X server (24.1.15) and xwayland-satellite 0.8.3, in a Linux machine without a graphics card.
  - Read so far: the released satellite carries no drag between X11 and Wayland apps; the library does, but only accepts a server it started itself.
  - Both the OS and the Flatpak coordinators have answered.
- 2026-12-23T15:25Z The design note is written and with the coordinator for reading, before it is written up here. No code, nothing landed.
- 2026-12-23T15:30Z checked: A design note: how an X11 app is recognized and given its own X server (who starts it, its display and its authority file, its lifetime), what it costs in memory and start time per app (measured), and what crosses between apps (clipboard, drags) and how
- 2026-12-23T15:30Z The design is read by both coordinators, and the satellite is chosen: a small window manager beside each app's X server, nothing of X11 in the compositor.
  - The note: desktop/compositor/docs/proposals/x11-apps.md on kit/t346-x11-note, 3793c5fe2.
  - Measured without a graphics card: about 13 MB for each further app, 72 ms to a server's first answer. To measure on the image with one.
  - Seen: two apps on two servers do not list each other's windows; copy and paste works, also with a Wayland app.
  - Seen: drags between an X11 app and any other app do nothing yet. That is Kit's next part, and waits for the license answer.
  - Next: the OS side's part (the element, the units, the Flatpak patch), after T527's first stage. One question for the owner is with the coordinator.
- 2026-12-23T15:32Z asked: May the first release open older apps with two limits: nothing can be dragged out of them, and they open only when installed as apps? Some apps still draw their windows the older Linux way (X11). Krita, Audacity, FreeCAD and VLC are among them, as their public packages are made today. On Rouge each of them runs walled off from the others, as you decided. **What works.** They open, look and behave like other windows, and copy and paste works with every app. Dragging a file from Files into one of them is still to be built; I would not release these apps without it. **Limit 1: dragging out.** Dragging a picture or a file out of one of these apps does nothing, also when the other app is an older one. You would save it and open it from Files. This can come in a later version. **Limit 2: downloaded programs.** Krita, Audacity and FreeCAD are also offered on their own sites as a file you download and start directly, outside our app system. A program started that way finds no older-style display, so if it needs one it does not open. The same program installed as an app does. I recommend yes: both limits touch few people, and waiting for the first one would hold back all of these apps. (1: Yes, with both limits; 2: Not without dragging out: these apps wait until it works; 3: Also open downloaded programs that need the older way)
- 2026-12-23T16:45Z OS coordinator: the base's half has its own task, T919: the program's element, the two units and the change to our Flatpak. It starts when T527's first stage is on main.
- 2026-12-24T02:24Z answered: We won't allow any executable to run that isn't sandboxed, so this doesn't apply.
- 2026-12-24T02:25Z The owner's answer (2026-12-24T02:24Z): "We won't allow any executable to run that isn't sandboxed, so this doesn't apply."
  - Read here: limit 2, downloaded programs, falls away. The design already gives such a program no X server, so nothing in it changes.
  - Not answered in words: limit 1, whether the first release may open these apps while nothing can be dragged out of them. It is not taken as a yes; the coordinator decides how to ask.
- 2026-12-24T02:35Z asked: Older apps installed as apps (Krita, VLC and others) run sandboxed. May the first release open them although a file or a picture cannot be dragged out of them yet? Your answer settles downloaded programs: they do not run. This is the other half, about the older apps a person installs from the store. Copy and paste works with every app, and dragging a file into them will work too. Only dragging something out of them does nothing at first. You would save it and open it from Files. It can come in a later version. I recommend yes: few people would miss it, and waiting for it would hold back all of these apps. (1: Yes, dragging out comes later; 2: No, these apps wait until it works)
- 2026-12-26T09:00Z The license question is answered (T888, D423, 2026-12-26): a patch to the X11 program we would ship, which is under the MPL 2.0, may be kept in this repository and pushed, with a notice in its folder in the same commit. Left before building: the owner's answer to the question here, and OS's T919.
- 2026-12-26T11:31Z answered: option 1 (Yes, dragging out comes later)
- 2026-12-26T11:31Z The owner's answer (2026-12-26T11:31Z), option 1: "Yes, dragging out comes later". Both answers this task waited for are now in, with the license's (D423).
  - The design note has them: kit/t346-x11-note, ed030dc46. It is not on main yet.
  - Read here: dragging a file into an X11 app belongs to the first release, as the question said it will work; dragging out of one comes in a later release.
  - Next for Kit: the drag into an X11 app, a patch to xwayland-satellite. It waits for the coordinator's word. OS's half is T919, after T527's first stage.
- 2026-12-26T11:46Z The coordinator's word: begin. First the project's own proposed change for drags (534) is read and tried under our compositor, before anything of ours is written.
- 2026-12-26T11:48Z Change 534 of the satellite's own project is read. It brings one direction, a drag from a Wayland app into an X11 app, always as a copy; it is one commit on the project's main (390df8948), not merged.
  - A hosted job builds it, as it is, to try it under our compositor.
- 2026-12-26T12:03Z First trial of change 534 under our compositor (gh-51944192723, arm64, no graphics card, scales 1 and 2).
  - Works: files and text from a Wayland app into a GTK 3 and a Qt 6 app on X11, each on its own server; 5000 files at once; Escape; a kind the app does not take; a source that never answers holds the app 2 s, then goes on.
  - Refused: a text of 20 MB. As before the change: nothing goes out of an X11 app, and the app is told that its drag is over.
  - Being looked at again: very quick drags, against a Wayland app as control, and scale 1.5, where the trial itself placed the windows wrongly.
- 2026-12-26T12:03Z Dragging a file into an X11 app needs T1627 when the file comes from one of our own apps, Files included: they cannot start a drag that leaves their window yet. From other Wayland apps it works with change 534.
- 2026-12-26T12:12Z The project's change 534 is enough for dragging into X11 apps in the first release; OS has been asked to take it as a patch.
  - Commit 390df8948c63, MPL-2.0, not merged by its project. Tried on its own base; it also applies to 0.8.3 as released, but that is not built or run.
  - Scales 1 and 1.5: 25 PASS, 0 FAIL each (hosted job gh-51944912162). Scale 2: 19 PASS, 1 FAIL in the first run (gh-51944192723), the FAIL being the quick-drag check, since corrected; scale 2 was not run again.
  - Stays: 20 MB of text is refused while the source is told of a copy; a source that never answers gives an empty drop after about 2 s; nothing goes out of an X11 app; always a copy, never a move.
  - Not tried: a graphics card, x86_64, a packaged X11 app and its right to open the path, toolkits other than GTK 3 and Qt 6.
- 2026-12-26T12:13Z OS takes change 534 as a patch in its xwayland-satellite element (T919), on the release it pins, and builds and runs it there first.
  - T919 also looks at whether a packaged X11 app may open the path it is given.
- 2026-12-26T13:53Z blocked: Waits for OS's T919: the xwayland-satellite element with change 534, its socket and its service. The check of two X11 apps apart from each other, and the two outside readings, come on top of it.
- 2026-12-26T13:56Z unblocked
- 2026-12-26T13:56Z The coordinator's word: the check of two X11 apps apart from each other is written now, in a hosted job against the bridge started by hand. T919's service comes under it later, and the two outside readings after that.
- 2026-12-26T14:35Z The check of two X11 apps apart from each other is written: desktop/compositor/test/x11/apart.py, on kit/t346-x11-apart (af87c50dd).
  - Each app tries to list, picture and read the other's windows and to send them keys, and copies and pastes both ways. It speaks X11 itself, so it needs no toolkit and no new package.
  - Seen here, arm64, with the bridge started by hand and no graphics card: 39 PASS, 0 FAIL at scale 1 (three times), 1.5 and 2.
  - Each line was seen red: the 18 that say "cannot" with both apps on one server (three times), the two of copy and paste with a copy key that does nothing, since on one server pasting works anyway.
  - A hosted job runs the same against main's compositor.
  - Not covered: that an app reaches no server but its own. That is the sandbox's part, with T919.
- 2026-12-26T14:42Z The hosted run agrees, with main's compositor of today (gh-51962396355, arm64, no graphics card): two servers 39 PASS, 0 FAIL at scales 1, 1.5 and 2; one server, exactly the 18 "cannot" lines fail; no copy, exactly the two paste lines fail.
  - The check is ready to land: kit/t346-x11-apart, af87c50dd, two new files under desktop/compositor/test/x11. No workflow runs it yet: it needs Xwayland and the bridge's binary, which come with T919.
  - Not tried: x86_64 and a graphics card.
- 2026-12-26T14:42Z blocked: Waits for OS's T919: the bridge's element with change 534, its socket and its service. The check then runs on that service, and the two outside readings follow.
- 2026-12-26T16:56Z The check that two X11 apps, each on its own server, are apart is on main (c4e0ef911, desktop/compositor/test/x11). It waits for the server's element (T919).
- 2026-12-26T20:40Z unblocked
- 2026-12-26T20:40Z The base's server for each X11 app is on main (T919, 0fac40097). The check of copy and paste between two servers is run against it now, on both processor types.
- 2026-12-26T20:40Z OS's T919 is on main (0fac40097). The check now runs against that bridge, with the base's pin and patches, on both processor types.
- 2026-12-26T20:48Z -
- 2026-12-26T20:48Z What stands behind each "Done when" item.
  - 1, the design note: done.
  - 2, two apps on two servers: on the image, the base's tests X1 to X3 show that the service gives each app a server of its own, that neither lists the other's window, that a key press reaches the app in front only, and that a key made up on the server behind stays there.
  - 2, beyond that, off the image: this check adds pictures, five ways of reading keys, two ways of sending them, and copy and paste, all in both directions. No test covers copy and paste through the service on the image.
  - 3, the outside readings: Gemini read the security parts of T919 and its findings were repaired; Codex declined them, which the coordinator accepts.
  - 4, the element's needs and its place in the session: os/docs/x11-apps.md, the element and the two units, on main.
  - Not covered by any test: Flatpak's part (the base's test plays it; T919's third item), a real packaged X11 app, a graphics card with these checks, a drag into an X11 app on the image as a repeated test, and copying anything but short text between two X11 apps. What an app may read of the clipboard by itself is T781's.
- 2026-12-26T20:49Z The check passes against the bridge that the base ships (this belongs before the entry above, whose "-" was a slip): 0.8.3 with the base's three patches, started with its unit's options, on arm64 (gh-52006143581) and x86_64 (gh-52006149430), with main's compositor.
  - On each: two servers 39 PASS, 0 FAIL at scale 1 (twice), 1.5 and 2; one server, exactly the 18 "cannot" lines fail; no copy, exactly the two paste lines fail.
  - Fedora's Xwayland 24.1.15 and Rust, no graphics card, and the bridge started by the check: not the unit on the image with its sandbox.
  - In the desktop's workflow it would take about 65 s of the touchpad job on arm64, without delaying the verdict. Proposed to the coordinator, not added.
- 2026-12-26T20:49Z checked: Two X11 apps run under our compositor on two X servers; a check shows that the first cannot list, read or send keys to the second's windows, and that copy and paste between them works through the compositor
- 2026-12-26T20:49Z checked: Both outside readings before it merges (any local app reaches it), findings fixed test-first
- 2026-12-26T20:49Z checked: The OS coordinator has the element's needs (version, options) and where it sits in the session
- 2026-12-26T20:49Z done

## Result

Each X11 app gets an X server of its own: the base's service is on main (T919), and our check passes against its bridge on both processor types.
  - Two apps on two servers cannot list, read or type into each other's windows, and copy and paste between them works. With one shared server the same check fails, as it should.
  - Outside readings: Gemini read the security parts and its findings are repaired; Codex declined them, which is accepted.
  - Dragging out of an X11 app comes later, as the owner chose. A real packaged X11 app in its sandbox is T919's last part.
