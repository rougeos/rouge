---
id: T136
title: Kit CI: jobs start from a prepared image instead of installing Fedora packages each time
status: done
owner: ci agent
area: kit
created: 2026-12-18
updated: 2026-12-18T04:56Z
---

## Goal

Found by reading step times on 2026-12-18: every one of a run's 16 jobs pulls a bare Fedora image and installs its packages, Node and (for two of them) Rust from the network before doing anything:
- 33 to 84 seconds per job, about two and a half minutes of a 15-minute run because the build and the test jobs each pay it in turn;
- and when a mirror stalls it costs much more (one arm64 build spent exactly 10 minutes in that step, run 50210445770; an x86_64 build ran past 18 minutes the same night).

The jobs should start from an image that already holds everything, and a stalled download should cost seconds, not minutes.

## Done when

- [x] The step times of the container set-up measured over several recent runs (median and worst, per job kind), in the log
- [x] The test image is built once per version of its set-up script and pulled by every job;
  - a branch that changes the set-up script still works without anyone doing anything (it falls back to installing, as today)
- [x] A stalled download in the set-up fails or retries within a bounded time, stated
- [x] A green run read by the coordinator, with the new step times beside the old ones and the run's total against the 15-minute median
- [x] kit/docs/ci.md and the remote machine's path (tests/tools/remote reads the set-up script at each branch's commit) still correct

## Log

- 2026-12-18T03:04Z started
- 2026-12-18T03:05Z Coordinator: the OS coordinator has no objection to the workflow change and added three points, all taken and passed to the agent: the image is published as a package of its own (rouge-kit-box), not under the product image's name;
  - the permission to push sits on the one job that pushes, and a run for an outside pull request works through the fall-back;
  - superseded tags are deleted by the kit coordinator at the weekly performance review, with the commands in kit/docs/ci.md.
- 2026-12-18T03:07Z Measured the container set-up step over 18 completed kit.yml runs (2026-12-18, 01:23 to 02:41 UTC; 248 jobs).
  - Median and worst per job kind, arm64: build 68 s / 600 s, unit 64 s / 141 s, conformance 50 s / 405 s, pictures 44 s / 189 s, behaviour shards 40 s / 450 s. x86_64: build 52 s / 271 s, unit 60 s / 101 s, conformance 38 s / 255 s, pictures 36 s / 156 s, behaviour 35 s / 131 s.
  - 25 of the 248 set-ups took over two minutes. Cause of the outliers, from the job logs: dnf's package download, every time.
  - In run 50210445770 the arm64 build's dnf took 582 s, all of it silent between the transaction list (02:35:52) and the install (02:45:04), so the packages' download from a Fedora mirror;
  - the image pull took 6 s, dnf's metadata 12 s, Node a second or two, Rust 6 s.
  - The same in run 50208169236 (dnf 505 s in the build, 443 s in a behaviour shard) and in 50211000255 (dnf 397 s in conformance). The 18-minute x86_64 build is not in the completed runs I read.
- 2026-12-18T03:10Z Pushed the first version to kit/t136:
  - setup-fedora.sh split in --install (what goes in the image) and --user (per job), box.sh start uses ghcr.io/rougeos/rouge-kit-box:<inputs hash>-<arch>[-rust] when it exists and installs as before when not,
  - a box image job per architecture (the only one with packages: write) runs only when the build job had to install, the base pinned by digest in kit/tests/ci/box-base, dnf and the Node download bounded.
  - Run 1 should fall back everywhere and push the image.
- 2026-12-18T03:26Z Run 50215055466 (first push): every Linux job found no image and installed as before, all green (fall-back proven on both architectures; the rust toolchain now under /opt/rustup works for the build and unit jobs).
  - The box image jobs failed at docker commit (a flag it does not have); fixed and pushed with the docs.
- 2026-12-18T03:43Z Run 50217151680: all test jobs green through the fall-back again; the box image jobs reached docker commit and failed on an unquoted label (the install inside took 49 s on arm64, 19 s on x86_64).
  - Fixed and pushed.
- 2026-12-18T03:45Z One more case, from the coordinator: run 50212855760, pictures (arm64), 41m32s.
  - Its container step took 2308 s, and dnf 2301 s of it: the transaction list at 02:58:23, then nothing until the install began at 03:36:20, so 38 minutes downloading packages, the same cause as the others (the pull took 3 s, Node 2 s).
  - Against that case: on the prepared-image path dnf does not run at job time at all;
  - on the fall-back, dnf now drops a mirror slower than 256 KB/s for 20 s, stops an attempt after 5 minutes and makes one more (at most about 10 minutes), and the whole container step is stopped after 25 minutes.
- 2026-12-18T04:02Z Run 50219310654: green; both box image jobs built and pushed ghcr.io/rougeos/rouge-kit-box, tag 390c9935df118b18-<arch> and -rust.
  - The package was created public and linked to the repository by the workflow's own token: no setting had to change. Sizes (uncompressed): 1275 MB and 2469 MB on arm64, 1334 MB and 2629 MB on x86_64.
  - Starting a run by hand on the branch to prove every job starts from the image.
- 2026-12-18T04:18Z Run 50221625545 (started by hand on kit/t136, same commit as the run that pushed the image): every Linux job started from the prepared image, the box image jobs were skipped, all 16 green.
  - Container step: arm64 build 29 s, unit 30 s, conformance 20 s, pictures 22 s, behaviour 18 to 23 s; x86_64 17 to 44 s (was medians 35 to 68 s, worst 7 to 26 minutes).
  - Push to the last arm64 result 12m53s (median 14m47s). PASS counts the same as main's run 50213876403 in every job (behaviour 225/111/255, conformance 188 + 1 KNOWN, pictures 282, unit 24, macos 1);
  - that main run itself lost 845, 1222 and 1572 s to dnf in three shards. Docs in kit/docs/ci.md.
  - Done on the branch; for the coordinator to read and land.
- 2026-12-18T04:18Z checked: The step times of the container set-up measured over several recent runs (median and worst, per job kind), in the log
- 2026-12-18T04:18Z checked: The test image is built once per version of its set-up script and pulled by every job;
  - a branch that changes the set-up script still works without anyone doing anything (it falls back to installing, as today)
- 2026-12-18T04:18Z checked: A stalled download in the set-up fails or retries within a bounded time, stated
- 2026-12-18T04:18Z checked: kit/docs/ci.md and the remote machine's path (tests/tools/remote reads the set-up script at each branch's commit) still correct
- 2026-12-18T04:19Z Landed on main (7264f61) as one commit; the workflow and the CI scripts are exactly as on the tested branch.
  - Read by the coordinator: run 50221625545 (every job from the image, 16 of 16, the last arm64 result 12m53s after the start against a 14m47s median; PASS counts equal to main's),
  - the workflow's diff (one job per architecture with packages: write, only when a build had to install, never for a pull request or a fork; time limits on the downloads and the container step), and the agent's measurements:
  - the set-up step goes from 40 to 68 s at the median and 141 to 600 s at worst (2301 s in one job) to 18 to 30 s.
  - AGENTS.md's CI pointer says so. Main's own run is read before this is marked done.
- 2026-12-18T04:56Z checked: A green run read by the coordinator, with the new step times beside the old ones and the run's total against the 15-minute median
- 2026-12-18T04:56Z done

## Result

On main at 7264f61.

Main's own run on it, 50223761719, read by the coordinator:
- all 16 jobs passed from the prepared image, the image jobs skipped because the image existed;
- the arm64 jobs' set-up no longer shows in the totals (unit 1m38s, pictures 4m01s, behaviour shards 4m01s to 5m42s, conformance 7m58s), against jobs of 25 to 41 minutes earlier the same night when the package mirror was slow.

The landing stack's run from the image (50226140545) had every arm64 test job under 6 minutes as well.
