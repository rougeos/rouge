---
id: T780
title: Desktop: the dock
status: in-progress
owner: t061-frost
area: kit
created: 2026-12-23
updated: 2026-12-23T23:23Z
waiting: the owner
preview: canvas kit/t780-dock: Dock: choose; Dock: what an icon can say
---

## Goal

The dock at the bottom of the screen, as a real piece of the desktop's shell: the running apps, the apps a person keeps there, and the way back to a minimized window.

D80 decided that the desktop has one, and several decisions wait for it. It had no task of its own until now.

What already leans on it:
- Minimize does nothing until the dock exists (D202).
- An app that is starting, or does not respond, is shown there (T662, D230).
- The launcher opens from it and sits above it (D99).
- A folder can be pinned in it, Downloads first (T774).
- Any window can be moved from it (D202).

The canvas has a prototype of it, whose sizes, colors and behavior were its agent's choices and not the owner's.

## Thread

- 2026-12-23T18:09Z agent, iteration 1: The dock, on a whole screen that works. In "Dock: choose", press icons, minimize and zoom a window, open Downloads, and right-click anything. Press Photos too: it never opens.
  - Seven choices, one switch each above the screen, my pick first:
  - Size: 48 pt, or 40.
  - The dock is always there, or hides until the pointer reaches the bottom edge. Always there costs a zoomed window 82 pt of height.
  - A press on the app in front does nothing, or minimizes it.
  - A running app has a dot, or a dot that is longer for the app in front.
  - A minimized window becomes its own small picture, or goes into its app's icon. In the icon, only the menu tells you it is there.
  - A pinned folder opens as a grid, or as a list.
  - The dock takes the wallpaper's tint as windows do, or not. The difference is small.
  - "Dock: what an icon can say" shows every state: starting, stuck, quit by a fault, asking for you, a download under way.
  - Downloads follows wherever Downloads is set to be. Invoices is an ordinary folder.
  - The app icons are the unsettled ones of T224. The two folders and the small window picture are stand-ins. None of them is judged here.
  - Some menu items and the Apps button do nothing yet. There is no Trash.
  - Your turn: which of the seven would you change, and is anything missing?
- 2026-12-23T23:23Z agent: A small change since iteration 1: Photos turns dark after 10 seconds now, not 3, because a healthy app on a slow machine can take that long. Until then its dot pulses. An app that quit by a fault can also be dismissed from its menu. Nothing else changed, and the seven questions are the same.

## Done when

- [ ] A design round with the owner from the prototype: size, material, what a press and a second press do, the mark of a running app, whether it hides, where a minimized window goes
- [ ] Built as a piece of the shell on our own compositor, with the space it reserves declared, seen in the image
- [ ] A window can be minimized to it and brought back; the frame's minimize button is live
- [ ] Which app has which windows comes from the compositor's list, given to the shell only

## Log

- 2026-12-23T17:18Z assigned: t061-frost
- 2026-12-23T17:18Z started
- 2026-12-23T17:19Z Started: the design round first, in the canvas, on kit/t780-dock. No code of the real dock.
  - Taken in: a pinned folder (T774), and the look of an app that is starting or does not respond (T662).
  - From the apps coordinator: a pinned Downloads follows where Downloads is set to be (T658, T716); an ordinary pinned folder keeps its place. The sample shows both.
  - No app icon is on main yet but a placeholder: the drawn set waits for the owner's answer in T224. Asked the coordinator whether the round may show it.
- 2026-12-23T17:34Z The prototype is written on kit/t780-dock (d528e5630), group Prototypes/Dock.
  - A live screen with a switch for each question: size, always there or hides, the press on the app in front, the running mark, where a minimized window goes, a folder as grid or list, the tint. A second entry shows every state of an icon (T662).
  - Looked at off-screen in light and dark, with the tint and without. Now a hosted trial presses, minimizes and hides, to see it move before anyone else does.
- 2026-12-23T17:47Z Iteration 1 is ready and waits for the coordinator's look; the owner has not been asked yet (0c50c38ad).
  - A hosted trial with a real pointer went through it: minimize and back, start, late, Force Quit, a folder, hiding. All as meant.
  - It found two faults that still pictures could not show, both fixed: the window turned see-through on its way to the dock, and its picture hung outside the dock until the bar had grown.
  - Not driven yet: the second options for the press and for where a window goes, dragging, and the motion in dark.
  - The preview waits for the joint tree to be on main: until then opening it would compile on the owner's machine.
- 2026-12-23T18:03Z Rule for the real piece, from the coordinator: a stuck app's spinner turns for 10 seconds, then stays as a still sign, so that a stuck app never keeps the dock drawing.
  - The prototype does it already. Measured in a hosted trial: 16 frames in a second while it turns, none in the 2 seconds after it has stopped.
- 2026-12-23T18:03Z The coordinator looked at iteration 1; its changes are in.
  - An app's menu lists its windows by their own names (Documents), with a mark on the one in front.
  - Names of files are cut in the middle (T861), and the pointer resting on one shows it whole.
  - Main is merged in. The second options, a drag and the zoom button were driven with a real pointer: a window followed a drag late just after it had moved, and that is fixed.
  - Next: the pictures again on main's module when its workflow has made it, then the preview and iteration 1.
- 2026-12-23T18:09Z preview: canvas kit/t780-dock: Dock: choose; Dock: what an icon can say
- 2026-12-23T18:10Z Iteration 1 is posted and waits for the owner (e97a9e8cf, main merged in).
  - The last hosted trial with a real pointer is as meant, both second options, a drag and the zoom included.
  - Not seen: the motion at full speed or in dark, and combinations of the second options.
- 2026-12-23T19:34Z For the real piece, from T511's second landing (2e601de39):
  - What the dock starts needs a token handed on, or its window opens behind the one in front. launchEnvironment() gives it, asked for at the press.
  - Which apps ask for attention is in the shell feed's state line, under attention; the piece needs readsShellFeed. It gives no number, which is the state iteration 1 shows as "Asks for you".
  - Where it is written: kit/docs/shell-surfaces.md and desktop/compositor/docs/activation.md.
- 2026-12-23T23:23Z The prototype follows T662's accepted design (42ec42d41):
  - An app is called slow to open after 10 seconds, not 3; one that does not answer, after 3.
  - The menu of an app that quit by a fault has Open and Dismiss.
  - A hosted trial with a real pointer is as meant. Dismiss itself was not pressed: no app quits by a fault in the live sample.
  - Rule for the real piece, on an opening quicker than 0.3 s: the dot comes at the press, and only the pulse and the words "is opening" wait 0.3 s. A press is always answered, and nothing flashes, since the dot is the one a running app has.
