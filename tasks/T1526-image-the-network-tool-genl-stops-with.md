---
id: T1526
title: Image: the network tool genl stops with an abort when it prints a family
status: queued
owner: os-coordinator
area: os
created: 2026-12-25
updated: 2026-12-25T06:08Z
---

## Goal

The tool genl (iproute2 7.3.0) stops with an abort whenever it prints a family, on our image, with or without our settings. Seen on ARM during T513; not looked at on x86_64. Nothing of ours uses it but two tests, which do not depend on that part.

The package is freedesktop-sdk's own, so it is not patched here: a newer version of theirs, or a line on the list of things to report.

## Done when

- [ ] The cause is known: iproute2's own, or how freedesktop-sdk builds it
- [ ] It is gone with a newer freedesktop-sdk, or it is on the list in os/docs/upstream.md
