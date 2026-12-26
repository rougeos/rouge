---
id: T1767
title: Store — Refresh an unverified catalog once across open windows
status: done
owner: Store refresh agent
area: apps
created: 2026-12-26
updated: 2026-12-26T19:56Z
parent: T1766
---

## Goal

OS T1765 records the supplier of a local catalog, but the system’s daily update check never fetches one. T1766 correctly hides results when the supplier is unknown or disagrees with the current source. That can happen after a source changes or on an older installation.

Try one background Refresh for an affected enabled source at startup or after a change. Use a generated service and the Kit reader from ea024debf. Keep other verified sources available. The periodic refresh interval stays open under D538.

## Done when

- [x] Show two windows sharing one attempt. Check an older reply, a replacement under the same name, unchanged catalog bytes after success, repeated searches, a disconnect and an unrelated source change. No automatic Look or install operation.
- [x] After failure, leave a retry to the next opening or a deliberate press. Test overlap with an explicit refresh, a disabled source and closing a window. Record call counts and provide a private replay.

## Log

- 2026-12-26T19:44Z started
- 2026-12-26T19:46Z Read D538, T1765 and T1766. The service joins running refreshes by name and can report unchanged bytes even when it records a supplier. Only a current List can confirm that supplier.
  - Trying one shared attempt per enabled name and source mark. Confirmed origin followed by a new loss can trigger another. A reported success alone, changes to another source and repeated missing aggregate marks cannot.
- 2026-12-26T19:48Z Reproduced with T1766’s two mounted readers and the actual ea024debf Kit decoder. A fresh List with a replacement mark and the old catalog left that source hidden. Two local reads and a shared Watch sent zero Refresh requests. Using that case as the before control.
- 2026-12-26T19:50Z The old-daemon cases sent one Refresh each despite twenty query and Watch changes plus reconnection. With and without the aggregate mark, each made six local List calls. The same-name replacement case found that the earlier progress label stayed set after retirement. Fixing that stale status in the private trial.
- 2026-12-26T19:51Z An independent check found two requests for one manual refresh. Another source changed its title during the request. List still saw a verified catalog, then lost the supplier and the outstanding reply. The first reader tried again automatically. Sent the reproduction to the agent.
  - A first List arriving ahead of Watch with no aggregate mark did send just one request. The replay included 164 passing Store tests, 22 Kit tests and nine origin checks.
- 2026-12-26T19:51Z Independent review found that a List confirming the current supplier while a manual refresh was running could clear the attempt early. Supplier loss followed by a lost, refused or successful terminal reply then sent a second Refresh. Reproduced all three and a source changing away and back under the same name.
  - The fix keeps the name and source mark of the running call until it ends. A different source under that name waits for a new local reading.
- 2026-12-26T19:53Z Seventeen focused cases now pass twice. Two readers shared each request, a retired first List started none, and an older daemon returning unchanged bytes made just one attempt with either a missing or a fixed aggregate. The manual overlap regression now sends one call through a lost, failed or successful answer. A current List proving recovery followed by another supplier loss did rearm.
  - In the focused cases the generated service received 125 List, 24 Watch, 24 Refresh, zero Look and zero Install requests. A separate combined run also passed strict Store types, nine controller structure checks, 22 Kit, 164 Store and nine T1766 tests.
- 2026-12-26T19:53Z checked: Show two windows sharing one attempt. Check an older reply, a replacement under the same name, unchanged catalog bytes after success, repeated searches, a disconnect and an unrelated source change. No automatic Look or install operation.
- 2026-12-26T19:54Z Repeated the lost response and early List cases independently. With the correction, the first made eight local List calls, the second made four and each made one Refresh, one Watch, zero Look and zero Install calls. All 17 agent cases passed alongside these two repeats.
  - The unaffected source stayed visible during the refresh. Its rows disappeared in both readers while the next List was held. Checking whether that can be avoided without accepting stale selections.
- 2026-12-26T19:54Z A separate experiment covers the visible gap while the ordinary local recheck hides all results. When Refresh reported unchanged bytes on the same hidden source, Watch and List had the same known aggregate, and no app was selected, both readers kept the other verified result usable until List answered. A new Watch mark immediately retired it and the older List.
  - All 23 experiment cases passed. Missing aggregate, changed bytes, a failed or lost reply and an already verified source kept the existing full invalidation. This extra change stays separate from the primary trial.
- 2026-12-26T19:55Z Independently replayed the separate change. All 27 cases passed, including two repeated cases and two added here. Both readers retained the independent result while local confirmation was pending. A failed List or a disconnected Watch immediately retired it, including a press held before the failure.
  - Strict types, 22 Kit, 164 Store and nine supplier checks passed. The trial used the T1765 reader and generated replies. Recheck with the installed service after integration in T1766.
- 2026-12-26T19:55Z The private handoff is in build/t1767. Run bash build/t1767/retry all for the primary patch or use continuity for the separate experiment. Failure and uncertainty each sent only the initial request, the deliberate retry and the next opening. Closing one window left the other connected. Closing the last stopped waiting and ignored a late reply.
  - Only generated inputs were used. The service can continue after disconnect. Actual fetch behavior, installed integration, the selected app page and any periodic schedule remain separate.
- 2026-12-26T19:55Z checked: After failure, leave a retry to the next opening or a deliberate press. Test overlap with an explicit refresh, a disabled source and closing a window. Record call counts and provide a private replay.
- 2026-12-26T19:56Z done

## Result

Two Store windows shared one refresh for an unverified source. Searches, unrelated changes and reconnects did not retry it after a failure. A deliberate retry or a new opening did.

Verified with generated service replies and the T1765 reader. T1766 tracks integration, Linux checks and the installed service.
