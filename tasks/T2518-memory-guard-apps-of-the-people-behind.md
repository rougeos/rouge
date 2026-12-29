---
id: T2518
title: Memory guard: apps of the people behind are paused first
status: queued
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T02:27Z
blocked: Waits until two people can be signed in at once (T1940) and pausing is switched on (T1622).
parent: T1622
---

## Goal

When memory runs out while several people are signed in, the person at the screen is disturbed last.

Today the guard looks at everybody's apps at once and takes the largest. So somebody in front can be stopped and asked although it would have been enough to pause the apps of a person who is not there.

**Wanted**, as the desktop's page says it (several-people.md, section 7):

- The apps of the people behind are paused first. Nobody is asked and nobody is told.
- Then those of the person in front, who gets the question.
- Nothing is ended without an answer, behind either.

It matters once two people can be signed in at once (T1940) and once pausing is switched on (T1622). Neither is on in an image today, so this waits for both.

## Done when

- [ ] With two people signed in, the apps of the one behind are paused first, the largest first and an agent at work last; tried on an image
- [ ] Where that is enough, nobody in front is paused and nobody is asked
- [ ] At their return, a person's apps go on by themselves as far as there is room, the one last used first; else they get the question about their own
- [ ] The list for the person in front has the apps of all others as one line with a size, and no way to end them

## Log

- 2026-12-29T02:27Z blocked: Waits until two people can be signed in at once (T1940) and pausing is switched on (T1622).
