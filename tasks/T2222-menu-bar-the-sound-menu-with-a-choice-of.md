---
id: T2222
title: Menu bar: the sound menu, with a choice of output and microphone
status: in-progress
owner: t2222-sound-menu
area: kit
created: 2026-12-27
updated: 2026-12-28T14:38Z
parent: T193
---

## Goal

Today a person can change the volume and nothing else. There is no way to say that sound should go to the headphones or the display.

D210 gives sound a menu of its own in the bar, beside its place in the Control Center: the volume, the outputs with a check on the one in use, the inputs with theirs. The page is `kit/design/status-items.md`, section 4.2. The image has PipeWire and its session manager, which is all this needs.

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
