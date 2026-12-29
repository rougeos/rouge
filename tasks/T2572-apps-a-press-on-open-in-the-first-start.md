---
id: T2572
title: Apps: a press on Open in the first start's question brings the app to the front
status: in-progress
owner: t2572-open-front
area: kit
created: 2026-12-29
updated: 2026-12-29T10:40Z
---

## Goal

An app that is started without a press on the desktop, for example by a command in a terminal, opens behind the window in use and asks for attention. That is meant: nothing may take the keyboard from the person by itself.

At its first start, though, the person is asked what the app may do, and presses Open. That is a press for this app, so its window should come to the front.

Seen on the test computer on 2026-12-29 with ten apps that were started over the network: after Open, each came up behind Files. From the dock and the launcher they come to the front already.

## Done when

- [ ] An app that was started without a press (from a terminal or by another program) comes to the front after the person presses Open in the question of its first start
- [ ] An app whose question the person did not answer, or that starts without a question, still opens behind and asks for attention
- [ ] Checked with the real service on both processors, and seen to fail without the change

## Log

- 2026-12-29T10:36Z assigned: t2572-open-front
- 2026-12-29T10:36Z started
- 2026-12-29T10:39Z Cause: a start with no token (command, another program) left the answered question with nothing to make good. The compositor now gives that press to the app (once, 10 s, last press only); committed and pushed. Checks next.
- 2026-12-29T10:40Z Checks started: compositor step on arm64 gh-52503100908 and x86_64 gh-52503121342; whole way with the real permissions service gh-52503111112 (arm64) and gh-52503131540 (x86_64).
