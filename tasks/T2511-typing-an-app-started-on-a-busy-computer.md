---
id: T2511
title: Typing: an app started on a busy computer is offered Chinese and Korean too
status: in-progress
owner: t1922-typing-build
area: kit
created: 2026-12-29
updated: 2026-12-29T02:01Z
parent: T1922
---

## Goal

For a person who has added a typing method, the desktop reads what an app is built with as the app connects, and only then offers it text input. It waits 100 ms for that at most.

On a busy computer the reading can take longer. The app then gets no typing method for as long as it runs, and a person who writes Chinese or Korean has to start it again without being told why.

Seen once on a hosted runner (T1394, `kit/t1394-slices`), and again with every reading held up for 300 ms.

Only the app itself waits, before it is let in, so a longer limit costs nobody else anything. The coordinator's lean: one second for this first reading alone; the window's first configure keeps its 100 ms.

## Done when

- [ ] An app that connects while its reading takes up to one second is offered text input all the same, with a check that is red with today's limit
- [ ] An app whose reading never ends still starts, after the limit, and holds up nobody but itself
- [ ] What the longer wait costs an app's start is measured, on an idle computer and on a busy one

## Log

- 2026-12-29T02:01Z The first runs are going: arm64 gh-52429725756, x86_64 gh-52429746734.
  - Each has the unit tests, clippy twice and five steps.
  - Then it measures an app's start on an idle computer and with 4 and 16 busy programs a core, and puts back two faults: today's limit, and no end to the wait.
- 2026-12-29T02:01Z started
- 2026-12-29T02:01Z The wait for an app's first reading is one second now, on `kit/t2511-busy-start` 30c5f16a88. The window's first configure keeps its 100 ms.
