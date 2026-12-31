---
id: T2176
title: Files — Keep the Save name until the destination is handed over
status: done
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T19:34Z
parent: T659
---

## Goal

The T2174 trial lost the name when a disk closed just after dismissal. Trace the choice from Files through Kit to the portal. Find the last point where Files can still keep that Save request open.

Try the smallest change in the private copy if Files can do it alone. Otherwise show exactly what Kit or the portal would have to report. Never send a second answer or choose a new destination for the person.

## Done when

- [x] Distinguish losing the disk before Files returns, before Kit settles the request and after the portal takes it. Show who can still recover the name at each point.
- [x] Check one late failure against a successful Save and caller cancellation, using generated replies. Show that the same request cannot settle twice and its choices are released or handed over once.

## Log

- 2026-12-27T19:27Z started
- 2026-12-27T19:29Z T2174 dismissed the dialog before the server finished awaiting its answer. Kit then awaits the server and sends the result to the native host.
  - I will check each return point and the portal outcome with generated responses.
- 2026-12-27T19:30Z Only Files can still withhold its answer after dismissal and before returning from server.choose. I will try restoring just that draft as unavailable on the still pending request.
  - Kit removes the turn before calling settleFileRequest. The native book consumes the request, and the portal returns ENDED on a failed look. Neither result returns to Files.
- 2026-12-27T19:32Z The private Files change released the accepted pin on loss at dismissal and restored the typed name on the same still-pending request with no destination. A new explicit opening, Save and Replace yielded one chosen answer.
  - In the five generated traces six pins retired once each, four went to the simulated portal and caller withdrawal gave no JS reply. Initial name observations also create holds, so the check verifies each batch independently of the pin count.
- 2026-12-27T19:32Z checked: Distinguish losing the disk before Files returns, before Kit settles the request and after the portal takes it. Show who can still recover the name at each point.
- 2026-12-27T19:32Z checked: Check one late failure against a successful Save and caller cancellation, using generated replies. Show that the same request cannot settle twice and its choices are released or handed over once.
- 2026-12-27T19:33Z The private patch applies to the T2174 trial and reproduces the tested source. The replay and ownership trace are ready for coordinator review.
  - Recovery after server return would need a provisional acknowledgment for the same request and attempt while it is still open. A failed portal look would need to participate before ENDED. Native settlement and portal replies were simulated. No installed grant, physical eject or UI was tested.
- 2026-12-27T19:34Z I replayed the five traces and checked the Kit and portal code. Six choices each had one outcome. All 11 observed batches released once, including a variable number of name lookups. No watchers remained.
  - Kit removes the live turn before native settlement. A failed portal check then ends the request. I sent the disconnect timing to Kit for T2035.
- 2026-12-27T19:34Z done

## Result

The private trial kept the typed name on the pending Save request when the drive disappeared at dismissal. It cleared the destination and the previous Replace confirmation. A fresh choice and confirmation produced one answer. Withdrawing the caller produced none.

Files can recover only until it returns the choice to Kit. Later recovery would need a response before the portal ends the request. Native replies were simulated. No installed grant or physical disk was tested.
