---
id: T1680
title: Windows: an app that asks to draw its own title bar and draws none
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-29T07:44Z
---

## Goal

An app of another maker, seen on the test machine on 2026-12-26, tells the desktop that it draws its own title bar and then draws none. Its window has no bar and no buttons at all.

The owner, 2026-12, on title bars drawn by the desktop: "Decision: yes, support server side decorators. And we will need an option for apps that don't support it so that they can't get stuck."

Most apps that say this do draw something, so our frame around all of them would give two title bars. The compositor cannot see from the outside whether an app drew one.

Ways to look at: a command in the menu bar's window menu that puts our frame around this app's windows and is remembered; a list of apps that are known to draw none; the frame for every app of a kind that has no buttons of its own.

## Done when

- [x] What a person can do today with such a window is written down from a trial: move it, close it, minimize it, by the keys and from the menu bar
- [ ] The owner has chosen between the ways that remain, with a preview
- [ ] A window that draws nothing of its own can always be moved and closed with the pointer alone, shown by a check with a small client

## Log

- 2026-12-29T01:14Z assigned: t2395-grid-frame
- 2026-12-29T01:19Z started
- 2026-12-29T01:21Z The trial runs on a hosted machine (gh id in the next entry): the desktop as it ships, a small client that says it draws its own title bar and draws none, and beside it the same client with our frame.
  - Each way is tried on both: the pointer alone, the dock's menu, the menu bar, the keys, full screen, and an app that has stopped.
- 2026-12-29T01:32Z What a person can do today, tried on the desktop as it ships (gh-52424469666, at 71767c7603). The client says that it draws its own title bar and draws none; beside it ran the same client with our frame.
  - Move, by the pointer alone: only with Move Window in the dock's menu. A drag from its middle, its top or just over it does nothing.
  - Close, by the pointer alone: nothing does it. The dock's menu has its windows, Move Window and Keep in Dock; the app's name in the menu bar opens nothing.
  - Close, by the keys: Alt-F4, and only for a person who has chosen Control for shortcuts. Command-W and Command-Q go to the app, which may do nothing with them.
  - Minimize: Command-M. Nothing by the pointer. A press on its app in the dock brings it back.
  - Make larger: nothing, by the pointer or the keys. Its edges do not resize it and show the ordinary pointer.
  - Full screen: only its app can put it there or take it out. Escape, Control-Command-F, Command-M and Command-Option-Escape do not. It is the same for a window with our frame.
  - Its app has stopped answering: a drag from anywhere in it moves it, and the dock's menu has Move Window and Force Quit.
  - With our frame, the bar moves it, the edges resize it, and minimize and zoom work by their buttons. The close button was not pressed in this trial.
- 2026-12-29T01:32Z checked: What a person can do today with such a window is written down from a trial: move it, close it, minimize it, by the keys and from the menu bar
- 2026-12-29T01:34Z The coordinator's decision on the trial and the proposal, for the desktop's 69th build.
  - Quit in the dock's menu (T2501) is what always closes such a window with the pointer alone. No line "Close Window" beside it.
  - An app that takes part in the protocol for frames and asks for nothing in particular gets the desktop's frame, as docs/window-frames.md says. The code does not do that today.
  - Some twelve real apps are looked at next: what each asks for, and whether it draws a bar.
  - Giving the desktop's frame to one app, as a remembered choice, waits for that table and for the owner.
- 2026-12-29T01:39Z Decided by the coordinator: no line 'Close Window'. Quit in the dock's menu (T2501) is the way to close such a window by the pointer alone, and its check has this window too.
  - To repair now: an app that makes the protocol's object and names no mode, or takes its word back, gets our frame, as docs/window-frames.md, section 2, has it. The code told it to draw its own.
  - Nobody chose that: the rule is from the compositor's first stage, when there was no frame to give, and its reason was that our own apps draw theirs. They say so themselves, at once with the object, so nothing changes for them.
  - On kit/t1680-frame (6970d93420), with a check. It runs in gh-52426519674.
  - A survey of some twenty-five real apps runs beside it: what each asks for, and what it draws.
- 2026-12-29T01:56Z The first survey of real apps (gh-52426791800, arm64): 20 of 29 gave a window. The other nine did not start in the job or were not there, and are tried again in gh-52429031632.
  - Asks for our frame, and has it: foot, Alacritty, kitty, ffplay and ScummVM (SDL), swayimg, Gwenview and a Qt window, RetroArch, a GTK 3 and a GTK 4 window (through KDE's older protocol), Java's Swing and xterm (through the X11 bridge).
  - Says that it draws its own, and does: Firefox, Chromium.
  - Makes the object and names no mode: Godot. Before the repair it had a gray bar of its library's with a close button alone; with it, our frame.
  - Never speaks of it, and draws no bar: imv, a picture viewer. So do three small test programs (wev, weston-simple-shm, weston-simple-egl).
- 2026-12-29T01:58Z The repair is checked (gh-52426519674, 6970d93420, arm64): an app that makes the protocol's object and names no mode has our frame, whose bar moves its window. One that takes its word back has it again.
  - 664 unit tests; the new step either_frame with server_frames, 64 lines with each renderer; 1307 lines of 29 steps beside them with the software renderer. 0 failed, 0 unjudged.
  - With the old answer put back, both new lines are red.
  - Not run: x86_64, and the 29 steps with OpenGL.
- 2026-12-29T02:08Z The second survey (gh-52429031632, arm64). With the first, 25 programs of other makers were read, and three toolkits' plain windows.
  - | What the app says | Which | What is seen |
  - | --- | --- | --- |
  - | Asks for our frame | foot, Alacritty, kitty, mpv, ffplay and ScummVM (SDL), swayimg, Gwenview (Qt), RetroArch, vkcube, Electron with its usual frame; plain Qt, GTK 3 and GTK 4 windows; Swing and xterm through the X11 bridge | our frame |
  - | Makes the object, names no mode | Godot, a GLFW program, eglgears | before: a gray bar of the library libdecor's, with a close button alone; with the repair: our frame |
  - | Draws its own, and says so | Firefox, Chromium | its own bar, which moves it |
  - | Draws its own, and has none | Electron with 'frame: false' and a page without a bar | no bar, nothing to move it by |
  - | Never speaks of it | imv; the test programs wev, weston-simple-shm and weston-simple-egl | no bar |
  - So the repair is for every program that takes its bar from libdecor as this archive has it, GLFW's among them.
  - Two kinds of app have no bar at all: the one that never speaks of it (imv), and the one that says that it draws its own and does not (Electron, where the app's maker left the bar out).
  - Blender asks for our frame; its window had gone before it was looked at.
  - Not seen: VLC, Emacs, weston-terminal and cool-retro-term did not start in the job; ImHex and glmark2 neither; Luanti is not in the archive. Wine's own Wayland windows were not tried.
  - No app was seen that makes the object of KDE's older protocol and asks for nothing. GTK and Firefox make it and ask at once.
- 2026-12-29T02:08Z Correction to the count above: 20 programs of other makers gave a window that was read, and five small windows of the check's own (GLFW, Qt, GTK 3, GTK 4 and Swing). The page in Electron was the check's own too.
- 2026-12-29T02:15Z The repair for an app that names no mode is read whole by the coordinator, right (branch head 6970d93420). It is for the desktop's 69th build. KDE's older protocol stays as it is: no app fell into its gap.
- 2026-12-29T02:28Z The repair is whole on both processors, for the 69th build: kit/t1680-frame, 29c0437a3d. x86_64 (gh-52431685649): clippy, 664 unit tests, and its step with server_frames with both renderers, 128 lines, 0 failed, 0 unjudged.
  - The older protocol's gap is noted beside the rule in docs/window-frames.md.
  - What is left: the owner's choice (item 2), which the coordinator puts when there is room, and the check with Quit (item 3), which comes with T2501.
- 2026-12-29T04:17Z Nothing is being worked on here: the repair is in the desktop's 69th joint branch and waits for its landing. What is left after it is the owner's choice (item 2) and what comes with T2501 (item 3).
- 2026-12-29T04:31Z In the desktop's 69th build (kit/joint-69), which is being tested whole. It waits for that landing.
- 2026-12-29T06:04Z On main in 74d797e860 (the 69th joint branch); it comes to the test computer with the base's image 25.
- 2026-12-29T07:44Z assigned: kit-coordinator
