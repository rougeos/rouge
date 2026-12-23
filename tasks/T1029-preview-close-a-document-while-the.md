---
id: T1029
title: Preview — Close a document while the packaged reader is starting
status: in-progress
owner: Preview package agent
area: apps
created: 2026-12-23
updated: 2026-12-23T20:40Z
parent: T103
---

## Goal

The earlier T1026 trial used Kit 91b50aa73 and observed a signal on close. Kit T1016 found a process left behind after one of 60 cancellations on the real platform. Retest the generated viewer with Kit’s revised output-close path and a former document still waiting on a reply.

Keep the installed sandbox and real helper checks with Kit. Check what Preview itself can guarantee before T844 and T1017 arrive.

## Done when

- [ ] Exercise close before dimensions, between dimensions and pixels, after registration and after a refusal. Observe whether either callback or any late image can outlive the document. Count descriptors and registrations through repeated cycles in one process.
- [ ] Tie the evidence to the exact Kit change. Show which tests used a controlled launcher, distinguish direct execution from a real Flatpak and return any app or Kit issue to the respective task.

## Log

- 2026-12-23T20:38Z started
- 2026-12-23T20:39Z Inspected 13b60dc545b35703a5953b0185af0c8ff75f8f00. The Flatpak branch destroys stdout and still waits for child close. Direct reads retain SIGKILL. The proposal at this revision still describes SIGTERM. Keeping the unmodified one-document bundle separate from a repeat launcher so later opens do not imply policy.
- 2026-12-23T20:40Z The unchanged entry closed both outputs before dimensions and the controlled processes could not write afterward. First repeat pilot stalled waiting for the next size just after refusal. Checking whether the controlled host sent the next launch before the previous unmount was committed.
- 2026-12-23T20:40Z Waiting for the prior host deletion commit resolved the repeat-launch pilot. With 96 documents in one process, all 192 controlled children ended and all 36 image registrations released. The descriptor count returned to 22 in all 12 groups. However, reported array-buffer memory rose from 0.75 MB to 7.7 MB. Isolating application, reader and harness retention before concluding.
