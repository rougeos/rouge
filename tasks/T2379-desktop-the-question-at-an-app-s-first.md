---
id: T2379
title: Desktop: the question at an app's first start can be answered through assistive technology
status: done
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T15:42Z
parent: T1734
---

## Goal

When an app starts for the first time, the desktop asks what it may do (T1734). Only a press of the pointer or the keyboard counts as an answer, so that no app can answer for the person.

An answer given through assistive technology takes another way and does not count yet. A person who uses a screen reader hears the question and cannot answer it.

The question comes to `main` switched off. It is not switched on for people before this works.

First a short page: which way such a press takes, how the compositor can know that it came from the person's assistive technology, and what that asks of the base.

## Done when

- [ ] A person who uses a screen reader or a switch hears the question and answers it, with no pointer and no keyboard of their own
- [ ] The compositor can tell that press from one an app made, and a check shows that an app's own cannot answer
- [ ] Tried with a real screen reader on an image

## Log

- 2026-12-28T15:42Z done

## Result

The same work as T2414, which has an agent since today; its three conditions are taken over there.
