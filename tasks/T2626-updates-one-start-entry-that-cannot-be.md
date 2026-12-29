---
id: T2626
title: Updates: one start entry that cannot be read does not stop all updates
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T15:42Z
---

## Goal

An entry file without its version line in the start list makes bootc refuse to say anything about the installed versions. Then no update is staged and going back fails too.

It was seen through a mistake in a test. The updater should name the entry that cannot be read, and go on with the others where that is safe.

## Log

- 2026-12-29T15:27Z started
- 2026-12-29T15:42Z Updater change and image case G10 written, local commit; unit tests and source checks passed, the image case has not run. Waiting for the coordinator before a push.
