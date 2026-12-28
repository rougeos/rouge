---
id: T2477
title: Sound: outputs have names that people know, and the one with something connected is chosen
status: in-progress
owner: t2299-microphone
area: os
created: 2026-12-28
updated: 2026-12-28T21:07Z
parent: T498
---

## Goal

On the test PC, Settings and the sound menu name the output "800 Series Chipset Family Audio Context Engine (ACE) Digital Stereo (IEC958)". Nobody knows what that is.

The sound server already has what a good name needs: the connected screen's own name, and for each socket whether something is plugged in.

A second thing seen there: the output chosen by itself is the digital one, where nothing is connected. The screen is connected by HDMI and can play sound. A person would press Play and hear nothing.

Both are done once, in the base, so that every app shows the same. Agreed with the apps coordinator on 2026-12-28.

## Done when

- [ ] Each output and input has a short name made from what is connected or where it is: the screen's own name, Headphones, Line Out, Digital Output, Microphone
- [ ] Two of the same kind can be told apart, and the identifier that apps keep does not change
- [ ] With nothing else plugged in, a connected screen with sound is chosen before a digital output of which nobody knows whether anything is connected
- [ ] Settings, the sound menu and an app show the same name, on an image and on the test PC

## Log

- 2026-12-28T21:03Z assigned: t2299-microphone
- 2026-12-28T21:03Z Given to the agent who knows the sound server's rules, while its own branch waits for an image.
- 2026-12-28T21:03Z started
- 2026-12-28T21:06Z Read what the sound server knows on the test PC, its documentation and its sources. The rule for the choice is proposed to the coordinator before it is built.
  - Names come from the active socket or the screen. They have to follow when headphones are plugged in, which needs a small module in the sound server beside the script.
- 2026-12-28T21:07Z The rule for the choice is agreed: a digital output of which nobody knows whether anything is connected comes after a connected screen, and the choice of a person always wins.
  - Names are given when an output is made, without a piece of C. The choice is built first, then the names.
