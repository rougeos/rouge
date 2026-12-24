---
id: T884
title: First content: an app that quits before its window was ready never shows it
status: done
owner: t389-perf
area: kit
created: 2026-12-23
updated: 2026-12-23T18:08Z
---

## Goal

An app that is told to quit before its first content was drawn ends without its window being seen.

Found on 2026-12-23 while the first-content check was mended (T766): on busy processors, such an app showed its window for an instant as it ended. Seen once there, and never in the 360 results of hosted runs at hand.

The owner's rule is that no window opens blank (D230); a window that flashes as its app ends breaks it too.

## Done when

- [x] The order of the quit and of the first content is found in the code, with the case that shows the window
- [x] Such a window is never mapped, shown by a check that fails without the change, repeated on processors held busy

## Log

- 2026-12-23T15:20Z started
- 2026-12-23T15:21Z The order that shows the window is found by reading, and a change with its check is pushed: kit/t884-quit-unseen, c. 20 lines of the framework and one new check, on top of kit/first-content-slow-start. Not run yet.
  - The order: the end is asked for while the app's thread is busy. When it is free, the app renders its first content, and that lets the held window go. Only then does the app answer that it has closed. The window shows for the time in between.
  - So it is not only a matter of busy processors: an app that takes some time to close should show it every time. The new check does that on purpose: an app that takes 150 ms to close.
  - The change: once the app's end was asked for, nothing lets a held window go.
  - Waiting for the build machine, after T857: the check with and without the change, idle and with the processors held busy.
- 2026-12-23T15:22Z Hosted run 51367633031 started on bd306a75f, on the coordinator's word: arm64 and macOS. It is the first compile, and runs the check with the change. The case without the change goes with the next job on the build machine.
- 2026-12-23T15:45Z Run 51367633031 on bd306a75f: the change compiles, macOS and every arm64 part that has ended are green, but for the new check on the GPU painter.
  - There the check sent the quit too early: the window was not made yet, and the app ended at once, with nothing to judge. Its line said so.
  - Corrected: the app is busy for 3 s, and the quit comes 1 s before it is free. If the case still does not come about, one more try with 5 s, then it fails.
  - Next: the merge with main is pushed when the run's last part has ended, then a hosted job shows the check without the change and with it.
- 2026-12-23T15:51Z Run 51367633031 has ended: everything on arm64 and macOS is green but the new check on the GPU painter, whose fault is explained above.
  - Pushed 4e41a1a42: main merged in, and the corrected check. Hosted job gh-51373925017 compares the check without the change and with it: twice each on a free runner, three times each with its processors held busy.
- 2026-12-23T16:05Z The check tells the two apart every time. Hosted job gh-51373925017 on 4e41a1a42, both builds in one job on arm64.
  - Without the change: the new check fails in all 20 cases, 5 rounds of 4 (both painters, an app that runs without a window and one that does not). The window's first frame comes 36 to 174 ms after the app's thread is free, while the app is closing.
  - With the change: all 20 pass, no frame is presented, and every other first-content check passes too, 40 of 40 in each round.
  - Two of the rounds ran on a free runner, three with twice as many busy loops as processors.
  - So it was not rare: any app that takes a moment to close showed its window, if it was told to quit before its first content.
  - The head for landing is 4e41a1a42. This job is a trial and not a landing's run: a full run on this head, or on a joint tree with it, is still needed.
- 2026-12-23T16:05Z checked: The order of the quit and of the first content is found in the code, with the case that shows the window
- 2026-12-23T16:05Z checked: Such a window is never mapped, shown by a check that fails without the change, repeated on processors held busy
- 2026-12-23T16:05Z Correction to the entry before: the frames' times count from the start of the app's drawing side, not from the moment its thread was free. The first one came 3.04 to 3.17 s after that start, with an app that is busy for 3 s. What the check judges does not change.
- 2026-12-23T16:09Z The coordinator's word: this goes into the next joint tree, with no full run of its own before that. Nothing is left to do here until that run is read.
- 2026-12-23T16:53Z Tonight's batch of main is merged into the branch, 4f139867f, for the next joint tree. One conflict, in first_content.rs: main now shows a window at a size fitted to its content (T668), and the check for an app that is ending stays before it.
  - A hosted job builds that head and repeats the check three times (gh-51387235689).
- 2026-12-23T17:02Z The merged head 4f139867f builds with tonight's renderer, and its check passes three times out of three, 40 of 40 each (gh-51387235689, arm64). It waits for the joint tree.
- 2026-12-23T18:02Z The change is on main with tonight's joint tree: 3f09b34e8 is in 171946f81, read in first_content.rs there.
  - Nothing is left for me here. Whether it is done is the coordinator's word.
- 2026-12-23T18:08Z done

## Result

On main in 3f09b34e8. An app told to quit before its first content never shows its window.
