---
id: T3232
title: Compositor: what a session that is given back does in two rare cases
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T09:59Z
---

## Goal

Two things were seen while the input devices were being moved to our own code (T3195). Neither comes from that change, as far as is known. Neither was tried on a real computer.

- A mouse button held down while the session goes behind another one may stay down, as the input library does not let go of a button when its device is taken away
- When the compositor had asked for a session that does not exist, it did not come back when its own session was given back

## Done when

- [ ] A button held while the session goes behind is let go, on main and with our own reader, and a check shows it
- [ ] A session that was asked to switch to one that does not exist still comes back, or the record says why it cannot happen on a real computer
