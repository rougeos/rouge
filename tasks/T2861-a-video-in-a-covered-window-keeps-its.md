---
id: T2861
title: A video in a covered window keeps its quality
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T04:35Z
---

## Goal

A window that nothing of can be seen is told to draw once a second (desktop/compositor/README.md). Another compositor stopped doing this: Firefox read it as a slow screen and lowered the quality of a playing video. After some seconds it tells the window that it is suspended instead.

Not tried with ours yet. It may also save wake-ups while nothing happens (T2279).

## Done when

- [ ] A video plays in a covered Firefox and in a covered Chromium window under our compositor, and it is written down whether its quality drops, what comes back when the window is seen again, and what memory it takes
- [ ] If it drops: a covered window is told that it is suspended, and the video is right again at once when it is seen, by a check that is red without it
- [ ] Sound goes on in a covered window either way
