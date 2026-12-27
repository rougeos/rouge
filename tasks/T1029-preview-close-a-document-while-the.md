---
id: T1029
title: Preview — Close a document while the packaged reader is starting
status: done
owner: Preview package agent
area: apps
created: 2026-12-23
updated: 2026-12-23T20:43Z
parent: T103
---

## Goal

The earlier T1026 trial used Kit 91b50aa73 and observed a signal on close. Kit T1016 found a process left behind after one of 60 cancellations on the real platform. Retest the generated viewer with Kit’s revised output-close path and a former document still waiting on a reply.

Keep the installed sandbox and real helper checks with Kit. Check what Preview itself can guarantee before T844 and T1017 arrive.

## Done when

- [x] Exercise close before dimensions, between dimensions and pixels, after registration and after a refusal. Observe whether either callback or any late image can outlive the document. Count descriptors and registrations through repeated cycles in one process.
- [x] Tie the evidence to the exact Kit change. Show which tests used a controlled launcher, distinguish direct execution from a real Flatpak and return any app or Kit issue to the respective task.

## Log

- 2026-12-23T20:38Z started
- 2026-12-23T20:39Z Inspected 13b60dc545b35703a5953b0185af0c8ff75f8f00. The Flatpak branch destroys stdout and still waits for child close. Direct reads retain SIGKILL. The proposal at this revision still describes SIGTERM. Keeping the unmodified one-document bundle separate from a repeat launcher so later opens do not imply policy.
- 2026-12-23T20:40Z The unchanged entry closed both outputs before dimensions and the controlled processes could not write afterward. First repeat pilot stalled waiting for the next size just after refusal. Checking whether the controlled host sent the next launch before the previous unmount was committed.
- 2026-12-23T20:40Z Waiting for the prior host deletion commit resolved the repeat-launch pilot. With 96 documents in one process, all 192 controlled children ended and all 36 image registrations released. The descriptor count returned to 22 in all 12 groups. However, reported array-buffer memory rose from 0.75 MB to 7.7 MB. Isolating application, reader and harness retention before concluding.
- 2026-12-23T20:41Z Isolated the buffer growth to the host omitting Kit’s requested presented callbacks. A success-only control kept all 36 test pixel buffers alive when callbacks were withheld. Delivering the requested acknowledgments reduced that to the last document still held explicitly by the probe. Kit 78671ab77 updates the cancellation docs and leaves the reader identical to 13b60dc54.
- 2026-12-23T20:42Z Final arm64 repeat trial used 13b60dc54 with controlled launcher processes on real pipes. Six separate one-shot cases passed. The repeat-only entry waited for view deletion, including when a retiring document still had two children alive.
  - Across 96 opens all descriptors closed and 192 stand-ins exited. Kit closed 72 pending outputs without signals. All 60 late writes failed and 12 buffered answers were discarded. All 36 registered pictures released, including 12 never shown. Only 24 were submitted. No late size or stale image update.
  - Process descriptors returned to 22 and array buffers to 228,187 bytes after each group, including 24 late presented acknowledgments. Heap rose 0.84 MB and RSS 9.16 MB from group one to idle. No tracked documents, children or buffers remained reachable after collection. The missing-ack control is a test host fault. Kit 78671ab77 separately records its real sandbox results.
- 2026-12-23T20:42Z checked: Exercise close before dimensions, between dimensions and pixels, after registration and after a refusal. Observe whether either callback or any late image can outlive the document. Count descriptors and registrations through repeated cycles in one process.
- 2026-12-23T20:42Z checked: Tie the evidence to the exact Kit change. Show which tests used a controlled launcher, distinguish direct execution from a real Flatpak and return any app or Kit issue to the respective task.
- 2026-12-23T20:42Z blocked: Awaiting Apps review of the generated viewer trial. T1016 owns the actual Flatpak process checks.
- 2026-12-23T20:43Z done

## Result

Reviewed the six single-document cases, repeat trial and bundle hashes at Kit 13b60dc54. All 96 documents closed and 36 pictures were released. No late size or image reached another document.

The test host used controlled processes and real pipes. With presentation callbacks delivered, descriptor and buffer counts returned to baseline in all 12 groups. Kit tested the real sandbox separately in T1016. The installed Preview path remains open.
