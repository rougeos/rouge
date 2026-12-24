---
id: T1111
title: Checks: first-size on macOS 27, when a start is too late for the hold
status: in-progress
owner: ci-hosted-jobs
area: kit
created: 2026-12-23
updated: 2026-12-23T23:46Z
---

## Goal

In the first run of the Mac's checks on macOS 27 with the fifth tree in it (51459814691, 2026-12-23), `first-size.first.document` and `first-size.first.big` were red: the first frame held the loading state, not the picture.

A window that is loading is held back for 150 ms from the app's first render, by design. In those two starts the app needed 385 and 793 ms, where 43 to 67 ms were measured in the two runs before. macOS 15 showed nothing of it with the same module.

So the question is why the app was late: a slow runner, or the fifth tree.

The kit coordinator, 2026-12-23: if it is the runner, the check must not judge a loading state that is due to come by then, and says UNJUDGED with the measured start.

## Done when

- [x] It is measured, old and new in turn on the same runners, whether the fifth tree makes starts slower on macOS 27
- [ ] A start too late for the hold is UNJUDGED with its measured times, and a window that shows its loading state too early is still red

## Log

- 2026-12-23T23:33Z It is the runner. Before and with the fifth tree in turn, on two macOS 27 runners, 30 starts each a runner (51463626844): from the first render to the size, median 90 against 83 ms and 100 against 105 ms; one red start of 60 in either state.
  - A fresh macOS 27 runner has a load of 64 to 93 on three processors, and Spotlight's indexing was busy for minutes after.
- 2026-12-23T23:33Z checked: It is measured, old and new in turn on the same runners, whether the fifth tree makes starts slower on macOS 27
- 2026-12-23T23:36Z The repair is on kit/t1111-first-size (4dc44fb1a), not checked yet. The app's log says when a size is told; the check uses it to tell a slow start from a fault, makes such a start again, and says UNJUDGED after three.
  - Its trials run now: on macOS 27 with and without busy processes (branch kit/t1111-mac-trial), and on Linux with two faults put in (gh-51465003472).
- 2026-12-23T23:46Z First trial on macOS 27 (run 51464968386, 24 rounds, 120 starts): three red first frames were left, and each is the machine too. There the window's own thread was late: it told the size 124, 278 and 313 ms after the window's release.
  - The check now takes that as a busy machine as well (7a4e7be88). So that a real fault cannot hide behind it, a check in which no case could be judged is red.
  - One more red line of another kind, once: the big document's app was told 935x623 and then 938x625. The room on that system's screen differs from window to window (933 to 948 points wide in the runs so far), perhaps the Dock's doing.
  - The second trial runs now: the Dock shown and hidden, and the two faults on macOS 27 as well.
