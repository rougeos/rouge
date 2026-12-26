---
id: T1809
title: System values: a change whose end nobody heard is not called unsent, in every family
status: queued
owner: t1774-keyboard-layout
area: kit
created: 2026-12-26
updated: 2026-12-26T22:53Z
---

## Goal

A page that changes a setting is told how the change ended. "unavailable" says that nothing was sent, so the page may offer to try again.

Found by the apps' coordinator for the computer's keyboard, language and time zone and repaired there (T1780): if the helper ends after it took a change and before it answered, the change may have happened. It now ends as "unknown".

The other families still say "unavailable" in that case: ending an app, the media player, the sound and the appearance. Brightness turns the service's "unknown" into "unavailable" too (T1137).

Example: Force Quit is pressed, the helper ends in that moment, and the app is told that nothing was sent, while the program has in fact been ended.

It is rare, and what a page shows is read back from the system either way. So this waits behind work that others stand on.

## Done when

- [ ] Every family's write that was under way as its helper went ends as not known where the helper may have handed it on, and the package's README says for each what unavailable proves
- [ ] Brightness keeps apart what the service did not get and what it may have done; the two callers show it; each case seen red

## Log

- 2026-12-26T22:14Z Reproduced by the apps' coordinator on the thirty-third build (T1808): a change of the appearance reached the helper, which then exited without an answer, and the writer was told unavailable. Apps read back and do not send it again.
  - Also theirs: the test stand-in (packages/system/test/fakeHelper.mjs) answers a change of one appearance setting as if it were the whole reading, so the other three are lost in a test. The real helper is not known to do that. The stand-in is put right with this task.
- 2026-12-26T22:53Z assigned: t1774-keyboard-layout
