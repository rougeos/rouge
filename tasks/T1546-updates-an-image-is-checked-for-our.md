---
id: T1546
title: Updates: an image is checked for our signature before it is staged
status: queued
owner: os-coordinator
area: os
created: 2026-12-25
updated: 2026-12-25T10:05Z
parent: T214
---

## Goal

Before a computer stages an update it checks that the image is signed by us, whoever or whatever asked for the update.

Spec 21 section 8 asks for this check, and it is not built. Only TEST keys exist today. It has to stand before the first real key signs a release (T246).

What is known from T246's design:
- it belongs in the image's container policy, which every pull obeys, a typed command too;
- the updater's own flag for it cannot be used together with the way our updater names the image it follows, so the policy is the place;
- our releases have to sign what they publish, and the version that the updater orders by has to be covered by that signature.

## Done when

- [ ] Tried in a virtual machine: whether the policy holds on the way our updater pulls (T246's trial D)
- [ ] Releases sign the image and what names its version, with the TEST key until the real one exists
- [ ] An unsigned image, one signed by another key, and one with a changed version are not staged, by our updater and by a typed command, in every build's update tests
- [ ] A second trusted key works, so that a key can be changed without locking a computer out
- [ ] Specs 08 and 21 say what was built
