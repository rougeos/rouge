---
id: T1818
title: Idle: a computer that never sleeps still knows when nobody is there
status: done
owner: t090-sleep
area: os
created: 2026-12-26
updated: 2026-12-27T03:55Z
parent: T090
---

## Goal

An app that stays open gets its updates also on a computer that is set never to sleep.

The store's service updates an open app once nobody is at the computer (T1642). It hears that from the desktop, and the desktop says it after the time that the sleep service writes down for it. Where the setting is never to sleep, that time is "never" too, so the desktop never says it and an open app is never updated by itself. The same holds on every TEST image.

Found on 2026-12-26 on the test PC, while Apps' check of that update ran (T1787).

## Done when

- [x] With a setting of never, the desktop still says after half an hour that nobody is there, and the computer does not go to sleep
- [x] On a TEST image the same, and it does not sleep by itself
- [x] After a wake that nobody follows it still goes back to sleep after 2 minutes, whatever the setting
- [x] The image test for idle sleep checks the first and the third

## Log

- 2026-12-26T22:37Z started
- 2026-12-26T22:39Z Fixed in the guard alone on base/idle-never: the desktop's file is always a number (1680 where no sleep follows); whether a sleep is allowed comes from the time itself. Unit tests, service-check, own-elements pass. No other reader of the word needs a change. Hosted run started: images and G23.
- 2026-12-26T23:15Z Run 52019456928: the image build has been running over 30 minutes (usually about 13 for the job); waiting on it.
- 2026-12-26T23:38Z checked: With a setting of never, the desktop still says after half an hour that nobody is there, and the computer does not go to sleep
- 2026-12-26T23:38Z checked: On a TEST image the same, and it does not sleep by itself
- 2026-12-26T23:38Z checked: After a wake that nobody follows it still goes back to sleep after 2 minutes, whatever the setting
- 2026-12-26T23:38Z checked: The image test for idle sleep checks the first and the third
- 2026-12-26T23:38Z Result: run 52019456928 green on base/idle-never (627cb0d9d): x86_64 images and G23 passed (262 s).
  - Checked with a stand-in desktop and suspend; the 1680 s wait itself was not sat through, and nothing was tried on real hardware.
  - A selective run: a full one is still needed before the merge.
- 2026-12-26T23:44Z Run read: both image jobs and G23 passed on 627cb0d9d. Accepted. It lands with the eighth joint branch, after that branch's full run.
- 2026-12-27T00:26Z On the test PC both sleeps came: the ordinary one, and the one after a wake that nobody followed. The repair for a computer that never sleeps is in the eighth joint branch.
- 2026-12-27T01:20Z In the eighth joint branch; its full run has started (52037241345).
- 2026-12-27T03:05Z blocked: the eighth joint branch on main: its second full run is under way
- 2026-12-27T03:55Z unblocked
- 2026-12-27T03:55Z done

## Result

On main with the eighth joint branch; the image test for idle sleep (G23) passes there. A computer set never to sleep still says when nobody is there.
