---
id: T2843
title: Apps — Keep Open Preview from compiling the renderer on the Mac
status: done
owner: apps-coordinator
area: apps
created: 2026-12-31
updated: 2026-12-31T02:06Z
---

## Goal

Opening a design in Tasks should show the preview without compiling the renderer on the Mac. Kit reported a local build that used 29 GB while opening an older design. Check the current Apps previews before another opening triggers one.

## Done when

- [x] Compare the open Apps previews with the native modules available to Open Preview. Identify any missing inputs and count the distinct builds needed.
- [x] Provide matching modules for the uncovered previews. Check resolution without launching a preview or building the renderer on the Mac.

## Log

- 2026-12-31T01:55Z started: Kit flagged 19 Apps previews on local branches. Compare their native inputs with the modules the launcher can actually reuse before ordering any builds.
- 2026-12-31T01:56Z The 20 tasks in the first check use 19 worktrees. T2064 and T2189 share one. T2444 already has a matching native module in its own folder.
- 2026-12-31T01:57Z All 19 worktrees in the first group found a local module. The wider check found one gap among 30 open Apps previews.
  - T2031 has no matching module in the local search paths. Its checkout and last fetched branch head agree on the native inputs, so no draft needs publishing. The package installation also needs checking.
- 2026-12-31T01:58Z checked: Compare the open Apps previews with the native modules available to Open Preview. Identify any missing inputs and count the distinct builds needed.
- 2026-12-31T01:58Z T2031’s checkout at d6af229cd4 checked both main and its own branch. Neither has a saved module for 3ee6870fb315cfad9a88eb4e.
  - The local JavaScript package stamp also differs from the lockfile. An immutable package check precedes native module reuse.
- 2026-12-31T01:59Z The external disk preview in T2031 needs one module. Its own checkout found no matching artifact. Ordered run 52882716597 at d6af229cd4 on a hosted Mac. No branch changes.
  - A comparable build took 3 minutes and 33 seconds. The shared wait has a 14-minute limit.
- 2026-12-31T01:59Z The audit found 17 native keys and one older stamp format. All matched the checkout inputs except the installed module for T2031.
  - Among 29 worktrees, 25 found their own module. T644 and T1690 have seven local alternatives each. T2064 and T2189 share five.
  - The closest T2031 module is restricted to another branch. Check the existing T2031 branch with its own tools. Its Yarn lock has also changed since the last install.
- 2026-12-31T02:01Z The installed T2031 module differs in 24 native inputs, including the Cargo lockfile. About three minutes into the wait for hosted run 52882716597, local compilation remains disabled for the recovery.
- 2026-12-31T02:05Z Kit verified the branch artifact from run 52882716597 against commit d6af229cd4. Its module hash and input stamp matched. The stamp limits reuse to T2031’s branch.
- 2026-12-31T02:05Z T2031 now resolves its own verified module first. The immutably installed packages match the lockfile. A second check with compilation disabled reported the module current.
  - The module and its stamp match the verified artifact byte for byte. No window opened, no local native compile ran and the worktree is clean.
- 2026-12-31T02:06Z Run 52882716597 finished successfully in 5 minutes and 5 seconds. I verified the T2031 checkout’s input match, artifact hash and installed package stamp. The working tree is clean.
  - T658 still uses the older stamp format. Its own launcher accepts the module but does not check a module digest. No preview window was opened during this audit.
- 2026-12-31T02:06Z checked: Provide matching modules for the uncovered previews. Check resolution without launching a preview or building the renderer on the Mac.
- 2026-12-31T02:06Z done

## Result

The 30 open Apps previews share 29 worktrees. All 19 worktrees flagged by Kit already had matching modules available on this machine.
The wider review found one missing build, for the external disk preview. A hosted Mac built it in run 52882716597. The checkout now accepts its own copy, and the package installation matches its lockfile.
This checked module lookup with compilation disabled. It did not open the previews or test each design.
