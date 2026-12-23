---
id: T1034
title: macOS checks on macOS 27 beside 15
status: in-progress
owner: ci-hosted-jobs
area: kit
created: 2026-12-23
updated: 2026-12-23T20:44Z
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

- [ ] A trial on the image with macOS 27 says, for each check of the macOS job, whether it works there: passes, fails or is unjudged, with the reason
- [ ] A second macOS job runs the checks on macOS 27 with the module the macOS 15 job built, on main and with `ci macos`, not on every branch run; it decides no run at first
- [ ] Its log says which system it ran on, and a red line of it is seen in what `ci status` prints
- [ ] Its time and its share of the five macOS places are measured and written in kit/docs/ci.md

## Log

- 2026-12-23T20:44Z The plan for the trial: the real change is written first (kit/t1034-macos-27), and the trial is that workflow cut down to its two macOS jobs, as T991 did.
  - The macOS 15 job builds the module and the flick's window and hands both on. The xcode-27 job builds nothing of ours and runs the same steps, shared by reference in the file, so no check is written twice.
  - So the kept renderer build stays macOS 15's alone, and its name need not change.
