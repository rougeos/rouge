---
id: T1818
title: Idle: a computer that never sleeps still knows when nobody is there
status: in-progress
owner: t090-sleep
area: os
created: 2026-12-26
updated: 2026-12-26T23:15Z
parent: T090
---

## Goal

An app that stays open gets its updates also on a computer that is set never to sleep.

The store's service updates an open app once nobody is at the computer (T1642). It hears that from the desktop, and the desktop says it after the time that the sleep service writes down for it. Where the setting is never to sleep, that time is "never" too, so the desktop never says it and an open app is never updated by itself. The same holds on every TEST image.

Found on 2026-12-26 on the test PC, while Apps' check of that update ran (T1787).

## Done when

- [ ] With a setting of never, the desktop still says after half an hour that nobody is there, and the computer does not go to sleep
- [ ] On a TEST image the same, and it does not sleep by itself
- [ ] After a wake that nobody follows it still goes back to sleep after 2 minutes, whatever the setting
- [ ] The image test for idle sleep checks the first and the third

## Log

- 2026-12-26T22:37Z started
- 2026-12-26T22:39Z Fixed in the guard alone on base/idle-never: the desktop's file is always a number (1680 where no sleep follows); whether a sleep is allowed comes from the time itself. Unit tests, service-check, own-elements pass. No other reader of the word needs a change. Hosted run started: images and G23.
- 2026-12-26T23:15Z Run 52019456928: the image build has been running over 30 minutes (usually about 13 for the job); waiting on it.
