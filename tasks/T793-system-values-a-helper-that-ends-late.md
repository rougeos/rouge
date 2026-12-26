---
id: T793
title: System values: a helper that ends late must not clear a newer one's values
status: done
owner: t194-overlays
area: kit
created: 2026-12-23
updated: 2026-12-23T15:00Z
---

## Goal

Found while the Settings app was built (T498): an app that leaves a page and comes back quickly loses the value it had.

A helper that was told to end (the last watch of its family ended) is still running for a moment. A new watch starts a second one, which gives its values. When the first then ends, @rouge-kit/system makes every value unknown again, starts a third helper after a second, and leaves the second one's input open at the end.

Two smaller limits in the same place, for the battery: the power helper waits without end when its first connection to the system bus or its subscription fails, and a missing answer to 'is there a battery' reads as 'there is none'.

## Done when

- [x] A helper that is no longer its family's says nothing: its end and its late lines change no value, start no other and answer no write of the newer one. A test with two helpers whose ends cross fails on the code of before
- [x] Leaving and coming back ten times quickly ends with one helper, and the last watch's end leaves none
- [x] The power helper tries again by itself when its first connection or subscription fails, and a battery that was not said to be absent is unknown, not absent

## Log

- 2026-12-23T12:14Z started
- 2026-12-23T12:22Z The late helper is fixed in the package, and the power helper's part is written; its checks run on the build machine now (branch kit/t793-late-helper, 54253417a).
  - A helper that was told to end is no longer heard: neither its lines nor its end.
  - Three new tests fail on the code of before: two helpers whose ends cross, ten quick returns, and a watcher that comes back as it hears the end.
  - The power helper tries a missing or silent bus again after 1 s, doubled to 60, as the sound helper does.
  - A battery the service does not speak of is unknown.
- 2026-12-23T12:31Z The checks of 54253417a wait in the build machine's line since 12:22Z: place 5 of 9 now, two jobs at a time. Work goes on with T613 meanwhile.
- 2026-12-23T12:40Z Still waiting for the build machine: in its line since 12:22Z, now second of eight. Nothing else is left before the report.
- 2026-12-23T12:49Z The coordinator started a hosted run on 54253417a with x86_64, as the build machine has twelve jobs in line. The job there stays, for what only it shows: main's versions failing the new checks.
- 2026-12-23T12:55Z Checked on the build machine (aarch64), 54253417a, all green:
  - the helper's build and unit tests; the power checks twice, 42 of 42 each; the player's checks; the licences; the package's tests three times, 43 of 43.
  - Main's versions fail the new checks, as they must: 4 of the package's 15 family tests with main's family.ts, 7 power checks with main's power.rs.
  - No wakeup at rest: the app, its helper and a helper alone, 0 each.
  - Left: the hosted run's result, with x86_64.
- 2026-12-23T13:22Z The apps coordinator tried 54253417a from Settings (T498): the failure is there on the earlier source, where a late answer replaced 51 percent with no battery, and gone with it, over ten subscriptions ended and begun again and one app ended while it watched. Nothing new is asked.
- 2026-12-23T13:40Z Hosted run 51336135347 on 54253417a: every job passed on arm64 and x86_64. Ready to land.
- 2026-12-23T15:00Z checked: A helper that is no longer its family's says nothing: its end and its late lines change no value, start no other and answer no write of the newer one. A test with two helpers whose ends cross fails on the code of before
- 2026-12-23T15:00Z checked: Leaving and coming back ten times quickly ends with one helper, and the last watch's end leaves none
- 2026-12-23T15:00Z checked: The power helper tries again by itself when its first connection or subscription fails, and a battery that was not said to be absent is unknown, not absent
- 2026-12-23T15:00Z done

## Result

On main as 7bc7333fc. Run 51347768497, green on arm64, x86_64 and macOS, read by the coordinator; main equals the tested tree.
