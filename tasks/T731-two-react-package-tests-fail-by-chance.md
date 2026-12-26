---
id: T731
title: Two React package tests fail by chance on a busy machine
status: done
owner: t298-bar-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T13:01Z
---

## Goal

Two of the React package's own tests fail now and then on a busy machine, on main.

- The strict-mode cases of early-close.test.mjs: 17 of 120 runs at a load of about 50, the close is asked where nothing should be asked.
- A collection case of release.test.mjs, more rarely.

A test that fails by chance costs a whole run each time it does. Either the test waits for a moment and not for an event, or the framework really asks a window to close in strict mode when it should not. Which one it is comes first.

## Done when

- [x] It is known whether the fault is the test's or the framework's, shown by a run that fails on purpose
- [x] Both tests pass 200 of 200 under load, with no timer added as a wait

## Log

- 2026-12-23T10:41Z started
- 2026-12-23T10:44Z The causes are known, each shown by a run that fails on purpose. One fault is the framework's, the other is the test's.
  - early-close.test.mjs, strict mode: the framework. The first mount tells the app of the close; strict mode's second mount of the same `<Window>` claims a new window as if nothing had been closed, and asks for it. React usually removes that claim before it is sent; a pause of 5 ms lets it out. With an effect of 10 ms in the app, all four orders fail, 20 of 20; without it, 0 of 20.
  - release.test.mjs: the test. It waits 10 ms by the clock and takes the 50 ms collection for not yet come. With the process held up for 60 ms, its five collection cases fail, and the framework did what it should.
  - The repair: a `<Window>` that was told it is closed claims a closed window when its effects run again, and the release test drives a mocked clock.
  - Found on the way, not part of this task: React's reconciler calls suspendOnActiveViewTransition, which our renderer does not define, so a commit of startTransition or of a Suspense boundary's data throws. Told to the kit coordinator.
- 2026-12-23T10:44Z checked: It is known whether the fault is the test's or the framework's, shown by a run that fails on purpose
- 2026-12-23T11:07Z Repaired, and both tests pass 200 of 200 under load. No timer is waited for.
  - The framework: a `<Window>` remembers that it was told it is closed, and claims a closed window when React runs its effects again.
  - early-close.test.mjs has the slow effect as a case for each of the four orders, and a closed window that a Suspense boundary brings back, in both of React's builds. Without the repair exactly these six fail.
  - release.test.mjs has its own clock. It still fails for a release that is 2 ms early or late, is not taken back, or comes twice.
  - The load: 40 runs at once on 4 processors of the arm64 machine, load 35 to 51, in batches through the short lock. main's tests under it: early-close failed 39 of 40, release 29 of 40. Repaired: 200 of 200 each. The two tests of T733 as well: 200 of 200 each.
- 2026-12-23T11:07Z checked: Both tests pass 200 of 200 under load, with no timer added as a wait
- 2026-12-23T11:27Z main has T705's repair of release.test.mjs, made at the same time. It is the better one and stays; mine is dropped.
  - Under my load it still failed about 1 run in 100, always in its one case on the real clock, and that is a second fault of the framework:
  - The collection at rest looks once, 50 ms after the close. If React has not yet given the window's elements back by then, it waited for the next commit, and a closed app makes none: the memory was never given back. My own version of the test, on a stopped clock, hid this.
  - Repaired: it is asked again when the last element is given back. A case in release.test.mjs makes it happen every time, and failed before the repair.
  - The loaded series runs again on the final tree, 600 runs of release and 200 of early-close.
- 2026-12-23T11:48Z Done on the final tree, head f3407fec9, main merged in: the type check and the React package's whole suite pass (77 of 77). Under load, release passed 600 of 600 and early-close 200 of 200.
- 2026-12-23T13:01Z done

## Result

On main as 012c0c6a5: the two chance failures were traced and repaired, with no timer added as a wait. Green on arm64, x86_64 and macOS.
