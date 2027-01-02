---
id: T3190
title: Dock: what gives way once the icons are at their smallest
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T04:39Z
parent: T3183
---

## Goal

A Dock with very many items stays usable once its icons cannot get any smaller.

From T3183: the icons shrink until everything fits. With 40 items on a screen 1280 points wide they are about 24 points and clear. With 80 they are about 12 points, and the red mark of an app that failed covers its neighbors.

The choices, each drawn with 80 items at 1280:

- Keep shrinking, as Desktop 98 does
- Stop at 24 points and put the rest behind one item at the end that says how many there are ("+N"). The coordinator and the agent of T3183 lean to this one
- Stop there and let the row scroll

No hurry: it takes more than about 40 items to see it.

## Done when

- [ ] The owner has chosen from pictures what a Dock does once its icons are at their smallest
- [ ] It is built, with the keyboard and a screen reader reaching every item, and checked on both processors
