---
id: T2461
title: Checks: the scroll bar past an end is not judged from two readings
status: done
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T22:49Z
---

## Goal

The check `scroll-bar.shrinks-past-an-end` wants three pictures of the bar while the list is stretched. A slow machine gives two, and the line is red though both are right.

It was red so once on x86_64, in the whole run of the 65th build of the desktop, a run that decides nothing.

It should say that it could not judge, as the check of the glide beside it does.

## Done when

- [x] With too few readings while the list is stretched, the line says that it could not judge
- [x] A knob that does not shorten is still red

## Log

- 2026-12-28T20:15Z Repaired on the joint tree of the 66th build. Tried on made-up readings:
  - the slow run's own two readings are not judged; three right ones pass; a bar that never shortens, does not in one of two, is too short, leaves its end or does not come back is red.
- 2026-12-28T20:15Z checked: With too few readings while the list is stretched, the line says that it could not judge
- 2026-12-28T20:15Z checked: A knob that does not shorten is still red
- 2026-12-28T22:49Z done

## Result

On main with the desktop's sixty-sixth build (a936014a4), 2026-12-28.

The check of the scroll bar past an end says that it could not judge where it has too few readings. On a slow machine it stopped with an error of its own before; that is repaired too.
