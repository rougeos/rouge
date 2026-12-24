---
id: T1450
title: Settings and Store follow an update preference on a disposable system
status: in-progress
owner: Settings updates agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:46Z
parent: T852
---

## Goal

Check the headless controllers on the installed arm64 test image. Use a new disposable test account, no installed user apps and no external network. Leave every real setting and design alone.

## Done when

- [ ] Read the default in both apps. In the private guest only, use the existing account service to switch it off from Settings and back on through a separate client. Check the second reader and a fresh Settings process after each change. Count intentional requests and record the first disagreement.
- [ ] Verify the final test value matches the initial one and the guest stopped. If normal support is missing, report the precise gap without changing privileges. Keep this separate from the visual design and the x86_64 check.

## Log

- 2026-12-24T12:45Z started
- 2026-12-24T12:46Z T1449 confirmed its guest stopped and both locks released. The Mac has 59 GiB available and normal memory pressure.
  - I will run the real Store and Settings readers, with Settings as the only caller allowed to request off. A separate client will request on and two new Settings processes will independently check the two saved values. The driver requires a known empty installed inventory before any change.
