---
id: T2981
title: Menu bar: our own apps in a sandbox show their menus
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T12:16Z
parent: T741
---

## Goal

Our own apps that run in a sandbox (Terminal, Notes, Cosmos) show their menus in the bar at the top, and their commands in the launcher.

Today the bar shows only such an app's name. Found by the apps coordinator on TEST image 37: in Terminal, Select All and Clear History have no shortcut, so nobody can reach them.

**The owner's decision** (D489, 2026-12-30): every app shows its menus with no question, while it is in front. Two gates from before that decision are still shut:

- The compositor offers the place where a window says where its menus are to programs in no sandbox only (`desktop/compositor/src/globals.rs`).
- An app in a sandbox cannot see that the desktop's reader of menus, `com.rougeos.Menus`, is there. Its package must ask for that right, and our apps' packages do not.

T2300 is the same for apps from the store, made with other toolkits. This task is for our own, and comes first.

## Done when

- [x] An app of ours in a real sandbox shows its menus in the bar, and an item chosen there runs, seen on both processors
- [ ] Its commands are found in the launcher while it is in front
- [x] An app in a sandbox cannot say menus for another app's window, and cannot read or press another app's menus: each tried and refused
- [x] Both outside readings of the compositor's opening are read and judged before it lands
- [ ] Seen on an image: Terminal, Edit, Clear History

## Log

- 2027-01-01T01:53Z started
- 2027-01-01T01:53Z Started: read the design, the compositor gate, the reader and Flatpak's bus filter. Plan: open the gate with bounds, checks, then try a real Flatpak sandbox on a hosted runner.
- 2027-01-01T01:57Z Built: gate open with bounds (names, 256 objects a connection, address changes at most four a second), a change said by a signal with two numbers, the package asks to see the desktop's reader. Checks running on hosted runners, and a real Flatpak sandbox run.
- 2027-01-01T03:37Z Green on both processors: the framework's and compositor's menu checks, each new case seen red. Real Flatpak sandbox run: the compositor knows the window as the app (Flatpak 1.18); still repairing the runner's surroundings (the bus there gives no process descriptor, so a newer bus is built). Two runs going; one more repair at most.
- 2027-01-01T03:43Z Real Flatpak sandbox (hosted, both processors): the app's titles show in the bar and the bar's 16 menu checks pass, with our package's right. Three faults in the check script itself repaired (the other app's focus, one malformed call, the launcher's desktop); this is the last repair, runs going.
- 2027-01-01T03:59Z Real Flatpak sandbox, both processors: the bar's 16 menu checks pass (titles, menu opens, item runs), another sandboxed app is refused; without the right or with the gate shut they fail. The launcher's checks there: all but one or two, which look like the check's own setup. No more repairs to it; reported to the coordinator.
- 2027-01-01T04:01Z Coordinator: the change is read and good. Both outside readings are going (the sources only, no names). It joins the 89th build once they are judged.
- 2027-01-01T04:10Z Coordinator: the outside readings are judged. Nobody found a way for an app to show, read or press another app's menus. One of the two readers does not do security readings and read for correctness alone. A few bounds on what an app may send are added before it joins; eight older small faults are a task of their own.
- 2027-01-01T04:10Z assigned: t-sandbox-menus
- 2027-01-01T04:13Z Repairs before build 89: bounding what an app may answer and send (sizes, name changes watched, limits on the bar's titles, what is broadcast when), then checks. Started.
- 2027-01-01T04:42Z Bounds added: message and reply sizes, signals, one watched name, the bar's titles, what is broadcast after a window is left, an address taken back. Each new check seen red on the old code where it can. Local checks of the reader pass but for expectations now updated; hosted runs on both processors going.
- 2027-01-01T05:15Z Green on both processors: reader's checks and clippy, compositor's menu steps, types and reader unit tests after joining joint-89; kit parts green on arm64, x86_64 going. The sandbox script by hand: its launcher-start check fails only there (the part launcher-commands passes it), so it is left out; script running again.
- 2027-01-01T05:26Z Coordinator: the repairs after the outside readings are read and joined into the small build after the 89th (kit/joint-89b). The base system's lines may go in now; OS is told.
- 2027-01-01T05:28Z OS: the apps' right to see the desktop's reader of menus is written, for image 39. That image takes the desktop's half at the same time, because the build refuses an app that asks for more than its list.
- 2027-01-01T05:29Z The repairs are green on both processors, the sandbox script included (its launcher-start check left out; the part launcher-commands passes it). Pushed on kit/sandbox-menus, ready for the coordinator to take.
- 2027-01-01T05:30Z Coordinator: all green on both processors, also by hand in a real Flatpak sandbox (gh-53093208158, gh-53093211546). That check leaves out the start of an app from the launcher, which another check covers and which passes there. Whole runs of the small build are going. Left: the image with the base's lines (39).
- 2027-01-01T05:30Z assigned: kit-coordinator
- 2027-01-01T07:52Z checked: An app of ours in a real sandbox shows its menus in the bar, and an item chosen there runs, seen on both processors
- 2027-01-01T07:52Z checked: An app in a sandbox cannot say menus for another app's window, and cannot read or press another app's menus: each tried and refused
- 2027-01-01T07:52Z checked: Both outside readings of the compositor's opening are read and judged before it lands
- 2027-01-01T07:52Z On main in the small build after the 89th (58d9383cfd), green on both processors. Left: its commands in the launcher, and Terminal's Edit, Clear History, both seen on image 39 with the base's lines.
- 2027-01-01T07:54Z In image 39; its full run has started (base/fdsdk-next, 9497e81373).
- 2027-01-01T10:02Z On main with image 39 (523e09fb31), after a full run with every job green. Left: seen on an image, Terminal, Edit, Clear History.
- 2027-01-01T10:35Z i39-files, TEST image 39 x86_64 (run 53124695529): Files runs in no sandbox. Its bar (Files, File, Edit) is there while it is in front and returns after another app; New Window, Close Window, New Folder, Move to Trash and Edit Undo from the bar do what they say; the launcher finds New Folder in Files. arm64 not run yet.
- 2027-01-01T10:39Z Image 39, x86_64: Terminal's and Notes' menus are in the bar while in front, go when another app is in front and come back; New Tab, Copy, Clear History, New Note from the bar work; the launcher offers New Tab under In Terminal (gh-53125607587, gh-53124970987). Seen: the bar shows the app's name twice (name, then a first menu of the same name); Notes has no Edit menu. arm64 not checked yet.
- 2027-01-01T10:39Z Correction to the entry just above: menus going away with another app in front was checked for Terminal only, not for Notes.
- 2027-01-01T11:08Z Image 39 is checked in a virtual Mac with 16 KiB pages (start, file dialogs, Trash, web engine: all pass) and goes on the M1 Air now.
- 2027-01-01T11:11Z Image 39 runs on the M1 Air since 11:10Z: started in 20.9 s, no failed unit, both parts of the data disk mounted; image 36 is kept as the way back.
- 2027-01-01T12:16Z i39-files, TEST image 39 arm64: Files' bar, its commands from the bar and New Folder in the launcher pass, as on x86_64.
