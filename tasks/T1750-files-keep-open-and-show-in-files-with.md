---
id: T1750
title: Files — Keep Open and Show in Files with the browser that received them
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-26
updated: 2026-12-26T18:14Z
parent: T1709
---

## Goal

Use two saved browsers as in T1748. Connect the current Open and Show handlers to the chosen browser in a private launcher trial. Hold the target fixed for the lifetime of the request. A second browser can be busy drawing or closing at the same time.

Use the existing Kit T1713 and T1715 behavior. Keep New Window, its starting folder, desktop integration and design review with T1709.

## Done when

- [ ] Confirm that a second browser cannot confirm a Show request by drawing first. Closing the original before the answer must refuse the request, even if another browser later gets that placement.
- [ ] Exercise both close orders, a delayed folder Open and a surviving target. Compare the current single-browser behavior. Report any remaining assumptions about focus and installed presentation.

## Log

- 2026-12-26T18:12Z started
- 2026-12-26T18:14Z The current Open queue, visit pin and Show controller belong to the single active browser. Preparing a private per-browser binding of those handlers over one cache and database.
  - Using Kit’s actual JavaScript launch and presentation checks with a recording host. Target choice is supplied by the trial. No design, focus policy or display is involved.
