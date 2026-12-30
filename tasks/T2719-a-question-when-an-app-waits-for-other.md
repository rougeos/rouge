---
id: T2719
title: A question when an app waits for other devices at home, and its switch in Settings
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T04:13Z
---

## Goal

When an app seems to wait for another device at home, the person is asked once for that app, and the answer is kept. Example: a phone that joins a game hosted on the computer.

The base side is T2334, with the word "reached" in the interface of the answers. Until the desktop asks, nothing at home reaches an app.

With UDP, which many games use, the service cannot tell that an app waits. There the switch in Settings is the way, so the switch is part of this.

## Done when

- [ ] The owner has seen the question and the switch, and said they are right
- [ ] An app is asked about once, a no is kept, and nothing is reachable while the question is open
- [ ] The answer can be changed in Settings, in the app's own page
