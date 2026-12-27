---
id: T2150
title: Sign-in: every place from which something of a person's starts by itself
status: in-progress
owner: os-start-places
area: os
created: 2026-12-27
updated: 2026-12-27T17:27Z
parent: T114
---

## Goal

Know every place from which a person's service manager starts something at sign-in, so that the list a person will see (D173, spec 32 section 3.2) leaves none out.

The section names one folder, marked as assumed. Another system had a program that stayed on the computer through a unit in a place nobody looked at (T114's log, 2026-12-27).

This piece only finds out and writes down. The list itself, its question to the person and its page in Settings come later.

## Done when

- [ ] Every place that the manager loads units, timers, sockets and generators from, read on the TEST image, with who may write to it
- [ ] A test on the image plants a harmless unit in each place that a person or their apps can write to, and says which of them start at the next sign-in
- [ ] Spec 32 section 3.2 names the real places, and what the list has to do about each

## Log

- 2026-12-27T17:25Z started
- 2026-12-27T17:27Z Read systemd 261.5 unit paths, T255's earlier trial (test F16) and the session units; next a trial on the TEST image in a VM of my own on the Mac (private findings must not go to a public run)
