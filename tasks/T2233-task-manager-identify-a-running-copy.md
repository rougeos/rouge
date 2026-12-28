---
id: T2233
title: Task Manager — Identify a running copy when the app is installed again under another name
status: done
owner: apps-running-label
area: apps
created: 2026-12-27
updated: 2026-12-27T22:37Z
parent: T506
---

## Goal

An app can keep running after removal (T1459). The name may return before a new copy starts. Check what a person sees when the new installation uses the same app ID with another name. Compare it with an ordinary language change.

Use generated observations and the current reader. Keep the existing selection and launch scope in D541. No interaction with real processes or changes to the design under review.

## Done when

- [x] Track the original launch alone, both launches together and the new launch alone through two orders of name and activity updates. Show the name, grouping and accounting, including the first CPU interval and a delayed name after exit.
- [x] Separate what the app can determine today from what needs the desktop launch interface. Compare with an ordinary translation change. Leave a reproducible case and a concise example for the shared interface if needed.

## Log

- 2026-12-27T22:30Z started: Tracing which name a running copy receives across a same-ID reinstall and a language change. I will replay both orders of the generated name and activity updates.
- 2026-12-27T22:32Z The controller gets one memory and CPU sum per app ID and looks up the latest installed label for that ID. Kit also supplies a separate list of start IDs and states. Neither reading says which installation supplied a start. I will compare these inputs under both orders.
- 2026-12-27T22:33Z The generated replay passed with the real Kit worker and Task Manager controller. The new name reached the old 64 MiB copy before the second start in one order. In the other, both copies first shared a 100 MiB row under the full ID. CPU was unknown for each first interval, then zero at rest.
  - A delayed old name relabeled the remaining 36 MiB row. After both exited, another label produced no row. Names left the actual activity reading untouched.
- 2026-12-27T22:33Z checked: Track the original launch alone, both launches together and the new launch alone through two orders of name and activity updates. Show the name, grouping and accounting, including the first CPU interval and a delayed name after exit.
- 2026-12-27T22:34Z Two runs printed identical traces. With no observed removal, one unchanged start and a complete Maps to Karten label change gave equal names, runs, activity and controller rows for translation and reinstall.
  - Kit exposes original start IDs separately. The Apps inventory can show different installations or open builds, but provides no link from a build to each start. T1151 could supply a name tied to each start, or its installation identity when known. Retain D541’s original selection and desktop recheck.
  - Replay with python3 -I -B -S build/t2233/run.py. The private notes include the minimal case. Generated data only. No installed helper, window, live app or action was tested.
- 2026-12-27T22:34Z checked: Separate what the app can determine today from what needs the desktop launch interface. Compare with an ordinary translation change. Leave a reproducible case and a concise example for the shared interface if needed.
- 2026-12-27T22:36Z I ran the generated trial again. Its output matched both earlier runs, including the late label and the empty result after exit. Sent the two launches and the translation case to Kit for T1151.
- 2026-12-27T22:37Z done

## Result

The generated readings kept the right combined memory. A later name could relabel a different running copy. Kit has the two-launch example for T1151. Installed behavior remains open.
