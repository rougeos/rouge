---
id: T1786
title: Store — Follow an automatic update waiting for the app to close
status: done
owner: Store integration agent
area: apps
created: 2026-12-26
updated: 2026-12-26T20:58Z
parent: T1338
---

## Goal

OS T1642 lets an open app wait without a job while someone uses the computer. A person can still ask for Update or Update All. The Store must distinguish what it knows from a guess about why no job is running.

Compare the Store controllers with generated List and Watch replies using the landed reader. Prepare the observations needed on the installed test image. Keep the design unchanged.

## Done when

- [x] Use two readers. Check an available update with no job, one app updating while another is open, a manual request while waiting, and an automatic start after exit. Compare the result when an app opens during a download.
- [x] Record which replies support an action, progress or restart advice. Count requests and check reconnect or late messages. Leave a repeatable comparison and the installed checks for OS. Use generated data only.

## Log

- 2026-12-26T20:52Z started
- 2026-12-26T20:53Z The OS releases a deferred update as an individual automatic Update, without a new UpdateAll group. A group already downloading can omit an open app. In that case an explicit UpdateAll starts a separate group. Checking how the Store tracks both paths.
- 2026-12-26T20:54Z Reproduced a stale Updates inventory twice. When an app’s automatic update ran separately after its group, both detail readers saw the new build. Updates still listed the old one with update available. Opening the app mid-download also left Updates behind. The detail pages correctly cleared restart advice after exit.
- 2026-12-26T20:57Z Ten generated two-reader comparisons passed with a private change. Three failed on main, including a single manual Update. The correction adds one local List after a standalone app update, and none per part during a group.
  - Without a job the app may be running with an update available. Neither fact explains why work has not started. A waiting row is a separate observation. One manual action produced one write in each case.
  - Both takeover outcomes, a late report and reconnect passed. An unrelated active group can delay the Updates inventory until that group ends. Both detail pages refresh independently. Strict types and 153 Store tests passed. T1787 covers installed observation.
- 2026-12-26T20:57Z checked: Use two readers. Check an available update with no job, one app updating while another is open, a manual request while waiting, and an automatic start after exit. Compare the result when an app opens during a download.
- 2026-12-26T20:57Z checked: Record which replies support an action, progress or restart advice. Count requests and check reconnect or late messages. Leave a repeatable comparison and the installed checks for OS. Use generated data only.
- 2026-12-26T20:58Z My replay on a4530f2b5 reproduced three failures in ten comparisons. An automatic update after exit, an app opened during download and a manual single update all left the old offer in Updates.
  - The candidate passed strict types, 153 Store tests and all ten comparisons. It rereads once when a standalone update finishes. AppJob has no group identifier, so an unrelated active group can delay that read until the group ends.
- 2026-12-26T20:58Z done

## Result

Two detail readers already handle progress, the current build and restart advice. An available update while an app is open does not establish when the service will run it.

T1789 covers the stale Updates inventory. T1787 checks the installed service with OS. This comparison used generated replies only.
