---
id: T2334
title: Apps: ask when an app waits for other devices at home
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-29T13:10Z
parent: T2143
---

## Goal

Another device at home reaches a server inside an app only after the person has said yes for that app (T2143, D454). Example: a phone that joins a game hosted on the computer.

The owner, 2026-12-28: "could we detect when an app wants that based on whether it listens on 127.0.0.1 or 0.0.0.0?"

As the moment to ask, yes. An app that listens on 127.0.0.1 is never asked about. One that listens on every address may want other devices, so the person is asked once for that app. Many programs listen everywhere without needing it, so it is never taken for a yes.

With UDP, which many games use, an app that waits looks like one that only sends. There the switch in Settings remains.

## Done when

- [ ] Tried with ten common apps which of them listen everywhere, so that it is known how often a person would be asked
- [ ] On an image, a second device reaches the app after the yes and not before
- [ ] Kit has the question's words, and Settings the switch

## Log

- 2026-12-29T12:35Z started
- 2026-12-29T12:35Z An agent tries ten common apps and records which of them wait for other devices, and how often a person would be asked.
- 2026-12-29T12:36Z started
- 2026-12-29T13:10Z First trial of Flathub apps on a hosted runner is in; a short second round for those that showed no window.
