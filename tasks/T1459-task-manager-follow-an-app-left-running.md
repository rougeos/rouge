---
id: T1459
title: Task Manager — Follow an app left running after Remove App Only
status: done
owner: Task Manager agent
area: apps
created: 2026-12-24
updated: 2026-12-24T13:08Z
parent: T506
---

## Goal

T1456 found the app still running after Files removed its installed entry. Check whether it stays visible to the person in the session’s ordinary activity readings until its last process exits.

## Done when

- [x] Compare the real Task Manager reader and service with the generated app’s liveness and installed state before removal, after removal and after a normal exit. Record the time to any change and whether the app can still be identified.
- [x] Use a single bounded disposable arm64 test guest, only a generated app and the existing Keep route. No forced quit or erasure, additional privileges, network or visible windows.

## Log

- 2026-12-24T13:02Z started
- 2026-12-24T13:02Z T1449 used the real session activity reader with generated labels. This time both apps.running and apps.names will be live. The generated desktop name will differ from its ID so an ID fallback can be measured.
  - The reader uses the current account’s app.slice. A removal needs one populated matching unit, a live application response and agreement from both account inventories first. T1458 has the guest slot first.
- 2026-12-24T13:04Z All 80 tracked bundle inputs match 440823212. The installed Kit reader pin matches the session sources. Both headless controllers will use the same guest monotonic clock. T1458 confirmed stopped with both locks free. Memory pressure is normal and 209 GiB are free.
- 2026-12-24T13:05Z One private arm64 TEST guest completed. Files returned completed after 120.336 ms. The running app remained identified by the same ID on one populated session unit. Its generated title disappeared from the installed names source, and Task Manager changed the label to the app ID 9.525 ms after the Files reply.
  - Two later activity publications still showed it. The app reopened its sample twice with both installed lists empty. It exited normally. Task Manager dropped the row 737.915 ms after the account launch command returned zero. Both helpers exited normally and the private guest was independently verified stopped.
- 2026-12-24T13:05Z checked: Compare the real Task Manager reader and service with the generated app’s liveness and installed state before removal, after removal and after a normal exit. Record the time to any change and whether the app can still be identified.
- 2026-12-24T13:06Z The offline replay verified the bundle, helper hashes, source events, controller history, session samples and normal cleanup. Kept the driver and sanitized results in build/t1459/evidence. The single open process kept its generic icon and known CPU and memory fields. Only the friendly name was lost.
  - Times from this run describe observations. The public running reader polls about once per second. No window, erasure request, privilege change, forced quit or live user data was involved.
- 2026-12-24T13:06Z checked: Use a single bounded disposable arm64 test guest, only a generated app and the existing Keep route. No forced quit or erasure, additional privileges, network or visible windows.
- 2026-12-24T13:06Z blocked: Ready for Apps review of the session observations and offline replay.
- 2026-12-24T13:08Z unblocked
- 2026-12-24T13:08Z done

## Result

I verified the 157 session observations and the two successful document reads after removal. The running row survived with the app ID until the process quit. This covers the arm64 reader only.
