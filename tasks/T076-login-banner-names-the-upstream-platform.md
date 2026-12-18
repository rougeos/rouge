---
id: T076
title: Login banner names the upstream platform, not Rouge
status: in-progress
owner: os coordinator
area: os
created: 2026-12-17
updated: 2026-12-18T09:10Z
---

## Goal

The text console's login banner says 'Freedesktop Platform 26.08': the image's /etc/issue is the one freedesktop-sdk ships. The OS's own identity file is already right (NAME=Rouge, ID=rouge). Found by the Nvidia image's boot test and confirmed on the lab desktop on 2026-12-17. Ship our own banner from one of our elements (no patch to freedesktop-sdk), and let the boot tests check the name at the prompt.

## Done when

- [ ] The login banner names Rouge and its version in every image
- [ ] A boot test checks it

## Log

- 2026-12-18T09:10Z started
