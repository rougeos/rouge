---
id: T1111
title: Checks: first-size on macOS 27, when a start is too late for the hold
status: done
owner: ci-hosted-jobs
area: kit
created: 2026-12-23
updated: 2026-12-24T05:05Z
---

## Goal

In the first run of the Mac's checks on macOS 27 with the fifth tree in it (51459814691, 2026-12-23), `first-size.first.document` and `first-size.first.big` were red: the first frame held the loading state, not the picture.

A window that is loading is held back for 150 ms from the app's first render, by design. In those two starts the app needed 385 and 793 ms, where 43 to 67 ms were measured in the two runs before. macOS 15 showed nothing of it with the same module.

So the question is why the app was late: a slow runner, or the fifth tree.

The kit coordinator, 2026-12-23: if it is the runner, the check must not judge a loading state that is due to come by then, and says UNJUDGED with the measured start.

## Done when

- [x] It is measured, old and new in turn on the same runners, whether the fifth tree makes starts slower on macOS 27
- [x] A start too late for the hold is UNJUDGED with its measured times, and a window that shows its loading state too early is still red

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
- 2026-12-23T23:49Z The Linux trial (gh-51465003472) showed a fault in the first form of the repair: with the app told its size too late, 20 of 22 cases were UNJUDGED and not red. On our compositor the app renders again when it hears the display's scale, and the rule took that for a box that came late. The second form (7a4e7be88) does not have that part; the same trial runs on it now.
  - The check as it is, on Linux: 5 rounds, two alone and three beside 8, 16 and 32 busy processes, 84 PASS each, nothing made again.
- 2026-12-24T00:00Z Second trial on macOS 27 (run 51466561965), the check's second form: 28 rounds without a fault, 12 of them beside 12 busy processes, 10 PASS each, nothing made again.
  - With the size told too late: red in 8 of 8 rounds. With the window shown too early (30 ms and not 150): red in 5 of 8, as the app is often ready within 30 ms there.
  - The line that was red once (the big document's app told two sizes) did not come back, with the Dock shown or hidden. Its cause is not known.
- 2026-12-24T00:09Z The second form on Linux arm64 (gh-51467148921): 5 rounds without a fault, 84 PASS each; the size told too late, 22 of 22 cases red; the window shown too early, 4 of 22 red.
  - Offered to the kit coordinator: kit/t1111-first-size, 7a4e7be88. No full run was made on it, and no start in the 28 rounds on macOS 27 was slow enough to need the new rule; it was tried on the three red starts recorded before, and takes each as a busy machine.
- 2026-12-24T00:09Z checked: A start too late for the hold is UNJUDGED with its measured times, and a window that shows its loading state too early is still red
- 2026-12-24T04:20Z blocked: waits for the seventh tree's landing
- 2026-12-24T05:05Z done

## Result

On main in 024ebe2ed. How often the check says not judged is counted in the weekly performance review.
