---
id: T2380
title: Desktop: the question that wants an administrator's password
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T12:57Z
parent: T878
---

## Goal

Some things need an administrator: a restart while somebody else is signed in, forgetting another person's Wi-Fi network or Bluetooth device, or showing one's own app data.

The desktop asks for it. An administrator types their password at the screen, the account service checks it, and the program that asked hears yes or no.

The lines between the compositor and the account service are agreed with the base system (T878). This is the desktop's half: the look, with the owner, and the compositor's part.

It is built after the change between two people (T2315), on the same connection. Until then a restart with somebody else signed in stays a notice with one button (T2200).

## Done when

- [ ] The owner has seen the question for a restart, a forgotten network and an app's data, and said that the look is right
- [ ] Built in the compositor against a stand-in for the account service: every answer and every ending of the agreed lines, each seen red once
- [ ] No program of the desktop and no app gets a letter of the password, and none can answer or draw over the question
- [ ] Tried on an image with the real account service
