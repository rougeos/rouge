---
id: T1686
title: The desktop's twenty-seventh build in the image
status: done
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T19:01Z
parent: T1638
---

## Goal

The twenty-seventh build of the desktop is in the image: commit 49a01ff0a.

It brings the live picture of the sound that plays, one focus ring around a link of several lines, rows that stay clear of the edge when they are scrolled to, and the rule that an app gets what was copied only right after a press in it.

## Done when

- [x] A full run with the pin is green
- [x] On main, and seen on the test PC

## Log

- 2026-12-26T15:01Z Pushed for its full run (51965011321), now that main has its kernel.
- 2026-12-26T16:01Z checked: A full run with the pin is green
- 2026-12-26T16:02Z Full run 51965011321 green: 266 checks pass, 6 only record, none fails. It goes onto main now. Left: seeing it on the test PC.
- 2026-12-26T16:02Z blocked: On main. It is seen on the test PC with main's next image.
- 2026-12-26T17:21Z The look on the test PC is taken together with the twenty-eighth's (T1711), whose image holds everything of this one: one restart instead of two.
- 2026-12-26T19:00Z checked: On main, and seen on the test PC
- 2026-12-26T19:01Z done

## Result

On main and seen on the test PC.
