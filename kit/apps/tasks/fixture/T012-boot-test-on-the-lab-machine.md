---
id: T012
title: Boot test on the lab machine
status: queued
owner: lab agent
area: os
created: 2026-12-14
updated: 2026-12-14T17:45Z
---

## Goal

The image boots on the **physical** test machine and reaches the login screen *without* help, in a test that takes a few minutes, not an hour.

## Done when

- [ ] The image written to the disk from the network.
- [ ] Reaches the login screen.

## Plan

1. Write the image with `bootc install` from the rescue system.
2. Power-cycle through the smart plug.
3. Read the screen through the KVM and compare it with the reference picture.

Run it as:

```
lab/boot-test --image latest --timeout 300
```

Notes from the [lab's guide](https://example.invalid/lab-guide): keep the test _short_, and know the way back before every step.
