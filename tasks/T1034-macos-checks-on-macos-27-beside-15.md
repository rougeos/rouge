---
id: T1034
title: macOS checks on macOS 27 beside 15
status: done
owner: ci-hosted-jobs
area: kit
created: 2026-12-23
updated: 2026-12-24T20:08Z
---

## Goal

Our checks for the Mac run on macOS 15 only, and have missed two faults that only macOS 27 shows (T653, T991). They should run on macOS 27 too.

GitHub has a hosted image with it: the label is `xcode-27`, arm64, macOS 27.0.1, free for a public repository. There is no label named after macOS 27.

The plan, as the kit coordinator settled it on 2026-12-23:

- The macOS 15 job stays as it is and builds the module, once.
- A second job on `xcode-27` takes that module and runs the checks only. So one module is judged on both systems.
- It does not decide a run at first, and prints `sw_vers`, since the label follows Xcode and not the system.
- It runs on `main` and with `ci macos`, not on every branch run: the organization has five macOS places in all.
- A trial comes first, with T991's cut-down workflow. If the picture checks do not work there, the others are worth having alone.

After that, the script of T653 (a font's memory) can become a check there.

## Done when

- [x] A trial on the image with macOS 27 says, for each check of the macOS job, whether it works there: passes, fails or is unjudged, with the reason
- [x] A second macOS job runs the checks on macOS 27 with the module the macOS 15 job built, on main and with `ci macos`, not on every branch run; it decides no run at first
- [x] Its log says which system it ran on, and a red line of it is seen in what `ci status` prints
- [x] Its time and its share of the five macOS places are measured and written in kit/docs/ci.md

## Log

- 2026-12-23T20:44Z The plan for the trial: the real change is written first (kit/t1034-macos-27), and the trial is that workflow cut down to its two macOS jobs, as T991 did.
  - The macOS 15 job builds the module and the flick's window and hands both on. The xcode-27 job builds nothing of ours and runs the same steps, shared by reference in the file, so no check is written twice.
  - So the kept renderer build stays macOS 15's alone, and its name need not change.
- 2026-12-23T21:09Z The trial ran (51434409332): macOS 27 works for our checks. macOS 15 gave 116 PASS; macOS 27.0.1, with the same module, 113 PASS, 1 FAIL, and one line more UNJUDGED.
  - Posted input, menus and their pictures, the first frame, the drags of a window's corner, accessibility: all judged and green there. The system's own menus look different on 27, and the picture shows it.
  - FAIL os.mac.quit-asks: the first request to quit was not sent; one a second later was, and the app ended as it should. Being measured on both systems.
  - UNJUDGED scroll.mac-flick.glides-reduced-motion: the runner merged the posted movements in all three attempts. macOS 15's runner did so in one attempt of the other line.
  - macos.fs did not run: its step is skipped once a step before it is red. That is so in the macOS 15 job too, and is repaired here.
  - Time: 7m48s for the job on macOS 27, of which the checks 7m25s. It starts when the macOS 15 job has ended (13m14s).
- 2026-12-23T21:16Z The red line is the check's: on macOS 27 the system sends an app no request to quit until it counts it as launched, 0.35 to 0.75 s after its first frame (12 of 12 starts; on macOS 15 at once in 11 of 12). Measured in run 51439349950. The check's helper waits for that now.
  - Pushed: kit/t1034-macos-27, 9c0f11720, with kit/docs/ci.md. The real workflow runs on it now with the macOS jobs (ci macos), as the proof before landing.
- 2026-12-23T21:16Z checked: A trial on the image with macOS 27 says, for each check of the macOS job, whether it works there: passes, fails or is unjudged, with the reason
- 2026-12-23T21:49Z The real workflow ran whole with both macOS jobs (51440004766, 9c0f11720): both green, 116 PASS on each, quit-asks and macos.fs among them, on macOS 15.8.3 and 27.0.1. macOS 27 took 7m15s; the macOS 15 job 12m43s.
  - The run itself is red by two lines of Linux on arm64, where this change alters nothing: launches.copies stood still for 137 s after the-rate-of-all until its timeout, and player.a-song-does-not-wait-for-its-app. Both told to the kit coordinator.
  - Waits for the OS coordinator's reading of kit.yml, and for kit/joint-e0 on main: T991's new check is then shared with this job too.
- 2026-12-23T21:49Z checked: Its log says which system it ran on, and a red line of it is seen in what `ci status` prints
- 2026-12-23T22:21Z One reading for the OS coordinator, with T1080: kit.yml of kit/t1080-font-memory, 4c739d58a. Both land together after the fifth tree. The request is one message now, #7483 and #7921 with it.
- 2026-12-23T23:28Z The OS coordinator has read the workflow files and said yes. Joined on today's main as kit/ci-three, e7891e37b, for the kit coordinator to land.
- 2026-12-24T01:08Z Waits for the sixth tree (kit/ci-three, e7891e37b, is in it): its first run on `main` is read for this task then. Not on `main` at 01:08Z.
- 2026-12-24T02:10Z Still waits for the sixth tree. Its third run, 51486420154, began at 01:53Z on the head that is to land.
- 2026-12-24T02:26Z The macOS 27 job is on main in 262c41f82. Its time and its share of the places are read from main's first runs.
- 2026-12-24T02:55Z Main's first run with the macOS 27 job (51491335384): 8m24s, begun 4 s after the module was handed over, on macOS 27.0.1. 125 passed, none red, two not judged (one display, at scale 1), one known (T621).
  - Its share of the five places: 4% of a day at most, by the runs of main on the last three days. The macOS job itself took 34% on 12-23.
  - Both figures are in kit/docs/ci.md on kit/t1127-shards.
- 2026-12-24T02:55Z checked: A second macOS job runs the checks on macOS 27 with the module the macOS 15 job built, on main and with `ci macos`, not on every branch run; it decides no run at first
- 2026-12-24T02:55Z checked: Its time and its share of the five macOS places are measured and written in kit/docs/ci.md
- 2026-12-24T03:29Z done
- 2026-12-24T20:08Z Kit coordinator: a check that fails now and then on macOS 27 only: edit-menu.mac.no-field, in runs 51525934625 and 51654897992, out of about twenty.
  - It is the first check after the window opens. The Edit menu is opened with nothing focused and closed with Escape; what opened it should then have the focus, and nothing has. Every later check of the same run passes, and macOS's other job never failed it.
  - Not known yet: whether the window was not the active one at that moment (the test's start), or whether the focus is lost (a fault). To tell them apart, the check has to print whether the window was active.
  - It decides no run, as nothing on that macOS does. It is to be looked at before that job does decide one.

## Result

The Mac's checks run once more on macOS 27, with the module the macOS 15 job built, on main and with ci macos. The job decides no run. On main's run 51491335384 it was green.
