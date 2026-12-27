---
id: T1379
title: Settings — Watch the active account’s storage report through Kit
status: done
owner: t1379-storage-report
area: kit
created: 2026-12-24
updated: 2026-12-24T18:41Z
parent: T803
---

## Goal

Give Settings T802 a watched, read-only storage family in the framework helper for the per-account report in OS T803. Reopen the current file by name after atomic replacement. Use the service’s time since boot including sleep. A missing, expired or unavailable reading clears prior data.

Keep whole, partial and missing values separate, including zero. Expose the view and opaque account keys only as supplied. Keep writable free space separate from the shared upper bound.

## Done when

- [x] Exercise a replacement at equal totals, administrative rights lost, two folders with no account, service stop and return, unreadable data and expiry after 30 seconds. No previous administrator detail survives a change or loss of access.
- [x] Publish the typed reader and subscription contract to Apps. Check both Linux architectures, including reopening an atomic replacement, and document behavior on unsupported systems.

## Log

- 2026-12-24T10:06Z Apps requested the reader from Kit. OS confirmed the changes from T1378, including the shared upper bound, three kinds of measurement and distinct keys for unowned folders.
- 2026-12-24T10:08Z OS confirmed an unchanged report keeps its serial. Each periodic replacement renews taken, counting whole seconds of CLOCK_BOOTTIME rounded down. Renew expiry on every new file. At age 30 the reading is current, at 31 it is unavailable.
- 2026-12-24T10:09Z started
- 2026-12-24T10:09Z assigned: t1379-storage-report
- 2026-12-24T10:09Z Handed to a new agent: a watched, read-only family `storage` in the framework's helper, from the design the OS and Apps coordinators settled. First the types as an app writes against them, then the build with a stand-in that writes as the service will.
- 2026-12-24T10:16Z Reader built and pushed on kit/t1379-storage-report (b30bb78a3). Node tests of the package pass on the Mac. Hosted jobs started for arm64 (with 19 faults put back) and x86_64.
- 2026-12-24T18:04Z Checks done. cfc1530d4 is ready to land.
  - Hosted arm64 gh-51563675728 and x86_64 gh-51563703397: run.sh 464 PASS, 0 FAIL (storage 43), package Node tests 116 pass, 0 fail, 1 skipped. Both runs are marked failed only because clippy was not installed.
  - arm64: 19 faults put back, all seen red.
  - Clippy alone, gh-51639867949: 0 errors, 4 older warnings (T1374), none in storage.rs.
- 2026-12-24T18:41Z checked: Exercise a replacement at equal totals, administrative rights lost, two folders with no account, service stop and return, unreadable data and expiry after 30 seconds. No previous administrator detail survives a change or loss of access.
- 2026-12-24T18:41Z checked: Publish the typed reader and subscription contract to Apps. Check both Linux architectures, including reopening an atomic replacement, and document behavior on unsupported systems.
- 2026-12-24T18:41Z done

## Result

On main in 9136a6f2e, with Settings' figures over it in 0b08482bb: the framework reads and watches the account's storage report; kit run 51640389189 on arm64 and macOS, desktop run 51640394019 on both processor types, and desktop run 51643588724 on the tree that landed, read job by job (the kit run's x86_64 jobs were still running then).
Not tried against the real service, which is not built yet (T803): every computer says 'no reading' until then.
