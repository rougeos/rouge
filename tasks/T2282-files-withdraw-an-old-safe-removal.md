---
id: T2282
title: Files — Withdraw an old safe removal notice when the same reader opens again
status: done
owner: apps-disk-notice
area: apps
created: 2026-12-28
updated: 2026-12-28T02:34Z
parent: T2031
---

## Goal

Try Kit’s disk interface from T2035 in a private Files example. A reader can keep its power after a successful eject. A person can open the same volume again before the earlier result arrives, or after one window has already shown it. Never tell them it is safe to unplug on that earlier success.

## Done when

- [x] Use the public Kit state and numbered outcomes, two readers and generated disks to compare late success, another eject, an unavailable reading and a replacement with the same name.
- [x] Show when a genuine current success can be shown, how to retire it and how to preserve a failed write warning. Report the exact interface used and separate simulated results from an installed check.

## Log

- 2026-12-28T02:26Z started
- 2026-12-28T02:28Z Read T2035 at 5c91f6122. A numbered done records the outcome. When drawing a notice, canBeTakenOut must still return that exact number for the same attachment. The exercise will vary both when the result arrives and when each reader sees the next state.
- 2026-12-28T02:30Z The two generated readers withdrew the notice on reopening and during another eject. A delayed done after reopening was still done, but neither reader could use it. Busy, a lost reading and the same names on another card also passed.
  - A delayed response to a failed eject was overtaken by a later successful eject. Both calls then returned the later number. Treat the number as a disk outcome, never as proof of which request succeeded.
- 2026-12-28T02:30Z checked: Use the public Kit state and numbered outcomes, two readers and generated disks to compare late success, another eject, an unavailable reading and a replacement with the same name.
- 2026-12-28T02:31Z Held a local Open before its service action. Both windows can withdraw the notice immediately while Kit still has the earlier number. A replacement reader seeded from the later end could neither recover the overwritten failure nor announce the retained success as new.
  - The known failure for the original card survived a missing service and a later removal marked no. It did not move to the next card.
- 2026-12-28T02:31Z Two final replays passed all 11 checks with five generated Open calls and eleven Eject calls each.
  - The private example used startFakeDisks, disks.state.observe, disks.open, disks.eject and canBeTakenOut from Kit 5c91f6122. Transport, folder handling and change notifications were simulated. This checks state and delivery logic only. No installed or physical removal check.
- 2026-12-28T02:31Z checked: Show when a genuine current success can be shown, how to retire it and how to preserve a failed write warning. Report the exact interface used and separate simulated results from an installed check.
- 2026-12-28T02:32Z Review found the generated retry could succeed without reopening. Updating the example to require a different opening after failure and before the next eject, while keeping the earlier reply delayed.
- 2026-12-28T02:33Z The example now requires a fresh opening and checks that both readers still show the failed write warning on reopening. The first attempt to repeat it deferred under memory pressure.
- 2026-12-28T02:33Z Requested one change to the delayed reply test. Reopen the volume before the successful retry, as the real service can require after failure.
- 2026-12-28T02:33Z The corrected six-Open example is ready for review. Its guard again deferred the run, so only the earlier example with five Opens has been exercised. The updated example distinguishes the expected sequence from measured results.
- 2026-12-28T02:34Z I replayed all 11 cases with two observers, six Opens and eleven Ejects. Both readers kept the failure warning through the fresh opening. With the failed response held until a later successful eject, both calls returned that later number. An observer joining then saw no failure. I asked Kit to document this limit.
- 2026-12-28T02:34Z done

## Result

Files can withdraw a queued or visible notice when its exact eject number no longer qualifies on the current attachment. Share one announcement across windows and preserve observed warnings separately. The two-reader trial used Kit with generated disks and simulated delivery. Installed removal remains in T2031.
