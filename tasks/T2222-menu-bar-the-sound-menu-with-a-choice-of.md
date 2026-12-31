---
id: T2222
title: Menu bar: the sound menu, with a choice of output and microphone
status: in-progress
owner: t2222-sound-menu
area: kit
created: 2026-12-27
updated: 2026-12-31T02:16Z
waiting: the owner
parent: T193
preview: canvas kit/t2222-width: Long device names; Two outputs, two microphones
---

## Goal

Today a person can change the volume and nothing else. There is no way to say that sound should go to the headphones or the display.

D210 gives sound a menu of its own in the bar, beside its place in the Control Center: the volume, the outputs with a check on the one in use, the inputs with theirs. The page is `kit/design/status-items.md`, section 4.2. The image has PipeWire and its session manager, which is all this needs.

## Thread

- 2026-12-28T15:30Z agent: The sound menu is built, in the bar and under a Sound tile in the Control Center. Open Preview shows it with two outputs and two microphones; the other states are under Desktop/Sound on that canvas. A thread holds no pictures, so the preview stands for them.
  - What may still change, when you have looked:
  - The volume is a new slider row in our menu; devices have no icons; a press on the tile mutes and its arrow opens the menu; the heading over the slider says Sound.
  - A long device name makes the menu very wide.
  - The Control Center has one more row of tiles.
  - After a press on the slider, an arrow key lights its row again before Left and Right step it.
- 2026-12-31T02:05Z owner: Let's have a max menu width and use our standard fade for names that are even longer.
- 2026-12-31T02:06Z agent, state: Seen: a widest size for the menu, and longer names fade out in our standard way. Working on it.
- 2026-12-31T02:16Z agent, iteration 1: The sound menu has a widest size now, 320 pt, and a longer name fades out, as in the sidebar.
  - Open Preview shows it on the page Long device names, from the bar and from the Control Center. The other page is the menu as you saw it, with short names: it stays as narrow as it was.
  - "Living Room Television Speakers (HDMI 2)" still fits whole at 320. At 280 it was cut.
  - An Arabic name fades at its left, where it ends.
  - Your turn: is this right to go in? And two small questions:
  - The Sound tile in the Control Center puts a long name on two lines and ends it in "…". Should it be one line that fades too? I would do that.
  - Bluetooth's menu can get as wide from a long name. Shall it take the same widest size? I would.

## Done when

- [ ] A person chooses where sound goes (speakers, headphones, a display) and which microphone is used, from the menu bar and from the sound tile
- [ ] A device that comes or goes shows at once; the choice holds over a restart
- [ ] The look is right by the owner's word; checks against a stand-in, then tried on an image

## Log

- 2026-12-28T14:33Z assigned: t2222-sound-menu
- 2026-12-28T14:34Z started
- 2026-12-28T14:38Z Piece 1, the source (kit/t2222-sound-menu 04953697c): sound.devices lists the outputs and inputs with the one of each in use, served while watched; a choice writes the node's number, checked against the list, to 'wpctl set-default'. Names from hardware lose control and direction characters and are cut at 200.
  - The choice is the session manager's to keep: WirePlumber saves it under XDG_STATE_HOME (the person's config/xdg/state, os/files/sound). sound-real.py now chooses through the helper, restarts the server and reads it back.
  - Not covered: a choice between sockets of one sound card that the server does not offer as devices of their own (a card profile or route, such as HDMI on some PCs).
  - Hosted job gh-52317035885 running (unit, stand-in, real server, 7 faults).
- 2026-12-28T14:44Z Piece 2 written and pushed (97bfcc89d on kit/t2222-sound-menu): the menu under a sound item in the bar and under a Sound tile in the Control Center; node tests and types pass locally (4 faults seen caught). Linux behaviour check, pictures and 12 faults are in hosted job gh-52318221423, not yet read.
  - For the owner to look at later:
  - the volume is a new slider row in our menu (the menus had no such row);
  - devices have no icons;
  - a press on the tile mutes, its arrow opens the menu;
  - the heading over the slider says Sound.
- 2026-12-28T15:22Z Menu checked on Linux (gh-52321713471 at 7a01e0398): 12 behaviour checks pass, 11 of 12 faults caught. The missed one was a weak fault, not a missing check for appearing inputs; a sharper one runs with the merged head (156b02e97, on kit/joint-63) in gh-52324989729.
  - Also for the owner to look at later:
  - a long device name makes the menu very wide;
  - the Control Center has one more tile row;
  - after a press on the slider, an arrow key lights the row again before Left and Right step it.
  - Not proven: column.py under our compositor (no compositor in a hosted job for these sources); 'Sound Settings…' bringing Settings to the front.
- 2026-12-28T15:30Z preview: canvas kit/t2222-sound-menu: Two outputs, two microphones
- 2026-12-28T15:33Z Merged head 156b02e97 checked (gh-52324989729): types, node tests, 86 behaviour checks pass, the last fault caught, so each of the 12 behaviour checks has been seen to fail. kit-coordinator has the head, 724fa8d9b.
- 2026-12-28T15:59Z Kit coordinator: on main with the 63rd build (0076a2596). Whole runs of kit and of the compositor green on arm64 but for one known line of a check (T2396); x86_64 runs on main now.
- 2026-12-31T02:06Z The owner, 2026-12-31: "Let's have a max menu width and use our standard fade for names that are even longer."
  - on a new branch from the open build, since the old one is already on main
- 2026-12-31T02:07Z Width round started on kit/t2222-width (from the joint build). A menu can ask for a widest size; only the sound menu will. Longer device names fade out as a sidebar row's title does.
- 2026-12-31T02:16Z Sound menu width done on kit/t2222-width, head 56f20b2f21, for the coordinator to look at.
  - At most 320 pt; a longer device name fades out at its end, an Arabic one at its left.
  - A short menu is as narrow as before; 280 was tried too and cuts an ordinary TV's name.
  - Canvas entries: Two outputs, two microphones; Long device names.
  - Types, the structure test, the menu tests and the menu bar and Control Center tests pass.
- 2026-12-31T02:16Z preview: canvas kit/t2222-width: Long device names; Two outputs, two microphones
- 2026-12-31T02:16Z A widest size of 320 pt and the standard fade, on kit/t2222-width (56f20b2f21), looked at in light and dark and posted
  - after the owner's word: behaviour checks (widest size, a short menu unchanged, the side of the fade, the full name for a screen reader), the change note
  - to look at: other rows that fade a Hebrew or Arabic name may cut its start; not checked
