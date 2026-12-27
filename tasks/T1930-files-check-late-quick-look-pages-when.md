---
id: T1930
title: Files — Check late Quick Look pages when the selection changes
status: in-progress
owner: Files reader agent
area: apps
created: 2026-12-27
updated: 2026-12-27T02:58Z
parent: T1062
---

## Goal

Extend the T1057 first-page check to requests for later pages of a generated PDF. Check the existing shared reader for cancellation, replacing the document and requesting a different page before the older reply arrives.

Keep this a private replay. T102 owns the panel and T650 the image motion review.

## Done when

- [ ] Demonstrate page identity, bounds and out-of-order results using the existing reader interface. Identify the current limit on retained work after closing.
- [ ] Separate behavior checked with the reader from simulated responses. Give Kit any missing capability with a small reproducible case.

## Log

- 2026-12-27T02:57Z started: Checking the shared PDF reader with generated pages, including a change of file and late requests. This replay has no window.
- 2026-12-27T02:58Z The current Quick Look hook declines PDF before opening. T1057 applied a private change to request page one. I will use the current reader, which has changed since then.
  - T1057’s temporary Linux decoder packages were removed. The guest check did not respond within 20 seconds. I will check the JS reader with controlled helper output and provide a separate generated stand-in for T102.
