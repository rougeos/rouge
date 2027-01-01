---
id: T2626
title: Updates: one start entry that cannot be read does not stop all updates
status: done
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-30T04:22Z
---

## Goal

An entry file without its version line in the start list makes bootc refuse to say anything about the installed versions. Then no update is staged and going back fails too.

It was seen through a mistake in a test. The updater should name the entry that cannot be read, and go on with the others where that is safe.

## Log

- 2026-12-29T15:27Z started
- 2026-12-29T15:42Z Updater change and image case G10 written, local commit; unit tests and source checks passed, the image case has not run. Waiting for the coordinator before a push.
- 2026-12-29T17:07Z Start-entry cases tried in a local VM with a staged update and a going back after each; unit tests and source checks passed. Committed locally, for image 30.
- 2026-12-29T17:07Z Built and tried in a virtual machine: five cases, each with an update and a going back. What is moved is kept, and the status names it. One more case is being added, then it goes into image 30.
- 2026-12-29T18:25Z The empty-entry case tried again in a local VM with a staged update and a going back: passed. Branch brought up to date with the next image's branch; unit tests and source checks passed.
- 2026-12-29T18:29Z Read and in image 30's branch. An empty entry that a power cut left no longer stops updates, and going back says when it has to wait for the next update. Shown on a real installation in a virtual machine; left: image 30's run.
- 2026-12-29T21:36Z blocked: Built and read; in image 30, which goes out after image 29.
- 2026-12-30T04:22Z done

## Result

On main with image 30. An empty start entry that a power cut left no longer stops updates. Shown on an installation in a virtual machine and in image 30's full run.
