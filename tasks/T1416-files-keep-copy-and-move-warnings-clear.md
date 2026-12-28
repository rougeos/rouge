---
id: T1416
title: Files — Keep copy and move warnings clear while other transfers run
status: done
owner: Files transfer design agent
area: apps
created: 2026-12-24
updated: 2026-12-28T02:44Z
parent: T797
---

## Goal

The current preview covers a move that needs attention. T1411 also keeps a completed copy visible if its folder cannot be confirmed. Display both results using the actual transfer fields.

Preserve the two live speeds, each window’s subtotal and the existing four examples. Work in a separate design folder until review.

## Done when

- [x] Show an uncertain copy alongside both move cases. Keep the requested path visible and avoid offering to repeat a finished transfer. Include grouped, separate, collapsed and compact views with a mix of completed and active transfers.
- [x] Review the localized warnings and transfer speeds in both appearances, and carry the feedback into T797. No live operations, native checks or integration before design approval.

## Log

- 2026-12-24T11:23Z started
- 2026-12-24T11:24Z The isolated sample starts at 942ab1ebc with the five design files and keeps the current Files open and selection handlers.
  - There is no matching local native module for that Kit revision. I’ll check the types there and draw the same Files sources with T1410’s matching Kit in a separate copy.
- 2026-12-24T11:26Z Strict Files types passed on 942ab1ebc. The exact same Files sources drew in light and dark with the local Kit host matching 9277538c4. The copy warns about the folder specifically. Moving the top limit by four points keeps all five rows visible with the two active speeds.
  - The grouped sample totals 164.5 MB/s. Waiting for normal memory pressure before the other offscreen sizes.
- 2026-12-24T11:27Z I read the mixed transfers grouped, separated, split and collapsed, including compact views, with both appearances. The 1× set contains 14 states and the 2× set contains six.
  - The detached archive shows 41 MB/s, the remaining group 123.5 MB/s, and the strip 164.5 MB/s. The copy and two moves retain all three requested paths and offer no retry. The stalled and finished examples show 101 MB/s and no speed respectively.
  - The five-file patch and drawing notes are in build/t1416. The Kit overlay is separate. The registered T797 round is unchanged.
- 2026-12-24T11:27Z checked: Show an uncertain copy alongside both move cases. Keep the requested path visible and avoid offering to repeat a finished transfer. Include grouped, separate, collapsed and compact views with a mix of completed and active transfers.
- 2026-12-24T11:27Z blocked: Awaiting Apps review and T797 design feedback before verification or integration.
- 2026-12-24T11:33Z I checked the grouped, separate and collapsed drawings and the warning markup. The copy retains the original file. Popping out the 41 MB/s move leaves 123.5 MB/s in the group and 164.5 MB/s overall.
  - The checked-out branch has a different native dependency set. The matching build started at 11:29 for a fresh offscreen review before the next round.
- 2026-12-24T11:34Z Signed the five Apps files at 43c5f2343, with the progress control separate. I built the branch’s exact native module and repeated strict types and the offscreen review. All four entries drew at 1×. The four entries and ten additional states drew at 2× in light and dark.
  - Posted iteration 5 on T797. These are examples only.
- 2026-12-24T11:34Z checked: Review the localized warnings and transfer speeds in both appearances, and carry the feedback into T797. No live operations, native checks or integration before design approval.
- 2026-12-24T11:34Z blocked: Waiting for the T797 design review before native transfer checks or integration.
- 2026-12-28T02:44Z done

## Result

The sample kept the requested copy and move paths, separate speeds and grouped totals visible. T797 retains review and integration.
