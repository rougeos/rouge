---
id: T2222
title: Menu bar: the sound menu, with a choice of output and microphone
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T22:01Z
parent: T193
---

## Goal

Today a person can change the volume and nothing else. There is no way to say that sound should go to the headphones or the display.

D210 gives sound a menu of its own in the bar, beside its place in the Control Center: the volume, the outputs with a check on the one in use, the inputs with theirs. The page is `kit/design/status-items.md`, section 4.2. The image has PipeWire and its session manager, which is all this needs.

## Done when

- [ ] A person chooses where sound goes (speakers, headphones, a display) and which microphone is used, from the menu bar and from the sound tile
- [ ] A device that comes or goes shows at once; the choice holds over a restart
- [ ] The look is right by the owner's word; checks against a stand-in, then tried on an image
