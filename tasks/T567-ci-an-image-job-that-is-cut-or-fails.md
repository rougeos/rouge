---
id: T567
title: CI: an image job that is cut or fails late keeps what it built
status: in-progress
owner: coordinator
area: os
created: 2026-12-22
updated: 2026-12-22T19:05Z
---

## Goal

On 2026-12-22 main's x86_64 image job built for five hours from an empty cache and was cut by its time limit before it had saved the kernel, our own elements and the pieces freedesktop-sdk's cache cannot serve (task T538, run 51089909796).

The saves after the main build step already run when that step fails. They do not run when the job is cut, and the freedesktop-sdk pieces are measured and saved only after a build that succeeded.

A cut or a late failure of that job must lose minutes, not hours: what the build step had finished is saved either way.

## Done when

- [ ] The image job's main build step has a time limit of its own, below the job's, so that a build that runs too long ends as a failed step with time left for the saves The saves of the kernel, of our own elements and of the freedesktop-sdk pieces built here run after a build step that failed or ran out of time, and a save of part of the pieces never stops the rest from being saved by a later run What a step's own time limit does to the steps after it is read in GitHub's documentation, not assumed, and written in os/docs/ci.md with the limits chosen and why Seen in a run: a build step that fails late still saves (the first real failure after this lands is read for it)

## Log

- 2026-12-22T19:05Z started
