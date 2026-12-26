---
id: T1750
title: Files — Keep Open and Show in Files with the browser that received them
status: done
owner: Files session agent
area: apps
created: 2026-12-26
updated: 2026-12-26T18:22Z
parent: T1709
---

## Goal

Use two saved browsers as in T1748. Connect the current Open and Show handlers to the chosen browser in a private launcher trial. Hold the target fixed for the lifetime of the request. A second browser can be busy drawing or closing at the same time.

Use the existing Kit T1713 and T1715 behavior. Keep New Window, its starting folder, desktop integration and design review with T1709.

## Done when

- [x] Confirm that a second browser cannot confirm a Show request by drawing first. Closing the original before the answer must refuse the request, even if another browser later gets that placement.
- [x] Exercise both close orders, a delayed folder Open and a surviving target. Compare the current single-browser behavior. Report any remaining assumptions about focus and installed presentation.

## Log

- 2026-12-26T18:12Z started
- 2026-12-26T18:14Z The current Open queue, visit pin and Show controller belong to the single active browser. Preparing a private per-browser binding of those handlers over one cache and database.
  - Using Kit’s actual JavaScript launch and presentation checks with a recording host. Target choice is supplied by the trial. No design, focus policy or display is involved.
- 2026-12-26T18:17Z The current single-browser control and the private two-browser trial both ran on generated folders. The other browser’s own frame left Show pending. The original alone could confirm it.
  - Closing the target refused its Show and both a delayed and queued Open. A replacement at the same placement accepted only its own frame. The surviving browser completed its own work in both close orders.
- 2026-12-26T18:18Z checked: Confirm that a second browser cannot confirm a Show request by drawing first. Closing the original before the answer must refuse the request, even if another browser later gets that placement.
- 2026-12-26T18:18Z T1715 refused the deferred Open even after the original handler accepted and the placement was reused. Show also refused when the correct frame arrived but its browser closed in the same turn before the answer.
  - A final control expired a Show and then delivered its old frame during a new Show on the same browser. After correcting the recorder to consume distinct presentation IDs, only the fresh frame confirmed the new request.
- 2026-12-26T18:19Z Two independent final replays passed on generated SQLite data and folders. Current Files restores the first matching browser. The private trial restored both with separate request queues and captured each target at dispatch.
  - Replay with bash build/t1750/replay. The README covers evidence and limits. A real caller, desktop focus, native identity checks and presentation of the selected row still need an installed run.
- 2026-12-26T18:19Z checked: Exercise both close orders, a delayed folder Open and a surviving target. Compare the current single-browser behavior. Report any remaining assumptions about focus and installed presentation.
- 2026-12-26T18:21Z Coordinator replay passed with the existing one-browser launcher and the private two-browser model. The sibling’s own frame left the target waiting. Closing the target in the same turn as the frame withheld success. The Kit dispatcher refused a delayed reply after the original browser was replaced.
  - The test host supplies the target and presentation replies. A native desktop check is still needed in T1709.
- 2026-12-26T18:22Z done

## Result

The current launcher and the two-browser trial both kept requests with their original browser. In the trial a sibling's drawing could not confirm Show. Closing that sibling left Open and Show intact. Closing the target refused delayed responses even after another browser took its place.

Generated targets, row identities and presentation events were supplied. T1709 still requires the installed desktop.
