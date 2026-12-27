---
id: T1809
title: System values: a change whose end nobody heard is not called unsent, in every family
status: done
owner: t1774-keyboard-layout
area: kit
created: 2026-12-26
updated: 2026-12-27T01:31Z
---

## Goal

A page that changes a setting is told how the change ended. "unavailable" says that nothing was sent, so the page may offer to try again.

Found by the apps' coordinator for the computer's keyboard, language and time zone and repaired there (T1780): if the helper ends after it took a change and before it answered, the change may have happened. It now ends as "unknown".

The other families still say "unavailable" in that case: ending an app, the media player, the sound and the appearance. Brightness turns the service's "unknown" into "unavailable" too (T1137).

Example: Force Quit is pressed, the helper ends in that moment, and the app is told that nothing was sent, while the program has in fact been ended.

It is rare, and what a page shows is read back from the system either way. So this waits behind work that others stand on.

## Done when

- [x] Every family's write that was under way as its helper went ends as not known where the helper may have handed it on, and the package's README says for each what unavailable proves
- [x] Brightness keeps apart what the service did not get and what it may have done; the two callers show it; each case seen red

## Log

- 2026-12-26T22:14Z Reproduced by the apps' coordinator on the thirty-third build (T1808): a change of the appearance reached the helper, which then exited without an answer, and the writer was told unavailable. Apps read back and do not send it again.
  - Also theirs: the test stand-in (packages/system/test/fakeHelper.mjs) answers a change of one appearance setting as if it were the whole reading, so the other three are lost in a test. The real helper is not known to do that. The stand-in is put right with this task.
- 2026-12-26T22:53Z assigned: t1774-keyboard-layout
- 2026-12-26T23:41Z started
- 2026-12-26T23:41Z On kit/t1809-lost-writes at 91c535001. Every family's lost write ends unknown; sound, player and units answer unknown where the change may have happened; brightness keeps not sent and not known apart; the flag on the source is gone, as it is the rule for every writable source.
  - The hang of 00:00-00:45 was the test's, not the product's: an expectation of mine failed and the test left its watch open, so the stand-in stayed. The test now closes it also when it fails; each package test file ends.
  - Package tests on the Mac: all pass but main's own interface-file line. Seen red with the old family.ts, serviceSource.ts and stand-in. Hosted jobs on both types started: gh-52026439374 gh-52026459121
- 2026-12-26T23:53Z Verified: gh-52026439374 (arm64) and gh-52026459121 (x86_64): clippy clean, the helper's whole check 559 PASS 0 FAIL, package tests 150 pass, 1 skipped, 1 fail (main's own interface-file line).
  - Rust faults on arm64, each seen red: sound 2 cases, player 3, units 1.
  - Main merged after the jobs: 3b47780c0; package files run again on the Mac, the same one line.
- 2026-12-26T23:53Z checked: Every family's write that was under way as its helper went ends as not known where the helper may have handed it on, and the package's README says for each what unavailable proves
- 2026-12-26T23:53Z checked: Brightness keeps apart what the service did not get and what it may have done; the two callers show it; each case seen red
- 2026-12-26T23:54Z Coordinator: read whole and accepted. It joins the thirty-fifth build's tree; the task closes when that lands.
- 2026-12-27T01:31Z done

## Result

On main (bdbc2b254, the thirty-fifth build). A change whose end nobody heard ends as unknown in every family, and unavailable proves that nothing was sent. Both processor types are green in the full runs.
