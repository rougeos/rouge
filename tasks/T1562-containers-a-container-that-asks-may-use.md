---
id: T1562
title: Containers: a container that asks may use the graphics card
status: in-progress
owner: t-gpu-container
area: os
created: 2026-12-25
updated: 2026-12-25T21:29Z
parent: T215
---

## Goal

A container that asks for it may use the computer's graphics card, Nvidia included. Never by default.

Decided by the owner (D400, point C4): through the standard device description (CDI), made by the image at start, asked for per container.

Today no description exists in the image, so Podman refuses every request for the card, and an open graphics driver works only by naming its device by hand.

What it opens: programs in a dev environment that compute or draw on the card.

## Done when

- [ ] On a computer with an Nvidia card, a person's own rootless container that asks for the card uses it: seen on the test PC, for computing and for drawing
- [ ] The same request works with a card of an open driver, tested in every build in a virtual machine
- [ ] A container that does not ask reaches no graphics device, and an account that is not signed in at the screen gets no more than it has today
- [ ] The description follows the machine: right after a start, a driver's late arrival and an update, and absent where there is no card

## Log

- 2026-12-25T21:29Z started
