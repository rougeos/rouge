---
id: T2755
title: Desktops: a swipe of three fingers reaches the next desktop on the M1 laptop
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T07:21Z
---

## Goal

The owner, 2026-12-29, using the M1 laptop (image 28): "Desktop: 3 finger scroll to new desktop is impossible (it starts, but I can't swipe far enough)."

By our rule 30 millimeters of the fingers' way are enough, or less with some speed at the lift (desktop/compositor/src/swipe.rs). That was a starting value, never tried on a real touchpad.

## Done when

- [ ] The cause is known from the laptop's own events
- [ ] An ordinary swipe of three or four fingers goes to the next desktop on the M1 laptop, and still does on another touchpad
- [ ] The owner has tried it
