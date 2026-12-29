---
id: T2507
title: Sign-in screen: a folder that is open with no desktop to bring back, and too little memory for a second person
status: queued
owner: t2315-between-people
area: kit
created: 2026-12-29
updated: 2026-12-29T01:24Z
parent: T1939
---

## Goal

The base's coordinator told of three things for the change between two people (T1940), on 2026-12-29. They wait for the base's half, which is switched off in every image for now.

- **A new state in the list, `open`:** the person's folder is open, and there is no desktop of theirs that could be brought back, after three crashes for example. That person signs in with their password, as one with the state `inactive` does. Only `active` means that Return without a password brings the desktop.
- **Too little memory:** a sign-in beside somebody who has a desktop needs 1.5 GiB of free memory. With less it is refused with `unavailable`, `memory`, before the password is looked at. A computer with 2 GB never gets a second person beside the first. The number is a first limit; the sentence is ours.
- **The permission file:** without the switch it is still what opens a desktop after a sign-in. So the compositor's reader of it stays until no image is left without the switch, not only until the base's half is on main.

## Done when

- [ ] The sign-in screen takes the state open in the list: that person signs in with their password, and Return alone does nothing for them
- [ ] A sign-in refused for too little memory says so in one plain sentence, in every language, and names nobody's app
- [ ] The reader of the permission file stays until no image is without the switch, and the page of the line says so

## Log

- 2026-12-29T01:24Z Agreed with the base's coordinator (#17805): any state that the screen does not know reads as "with a password". That is a rule of the list, so that a later state needs no new screen first.
  - Both sides do it today, by reading the code: only the word active gives the short way (greet.rs in the compositor, lockLine.ts in the drawing program). No test holds it yet; one on each side comes with this task, and the rule goes on the line's page.
