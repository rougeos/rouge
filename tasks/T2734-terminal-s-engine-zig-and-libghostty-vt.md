---
id: T2734
title: Terminal's engine: Zig and libghostty-vt built from source
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-30T09:37Z
parent: T2721
---

## Goal

The Terminal works out what stands where in its window with Ghostty's text engine, libghostty-vt (the owner's choice, 30 December, T2721). That library is written in Zig, and the base has no Zig compiler.

Zig may be built from its official source with the one compiled file in it (D468). On a PC's processor that was tried by hand and worked (T826). On the laptop's it was never tried, so that comes first. If it does not work there, the Terminal begins with the other engine, and Kit hears it the same day.

## Done when

- [ ] Zig is built from source on aarch64, without a network and without an LLVM of its own, and libghostty-vt with it; or it is shown what stops it
- [ ] Both are elements of the base for both processors, pinned, with their licences recorded and no part of Zig on an image
- [ ] Kit has a static library and its header at one release, with its safety checks on, the same in the image's build and in Kit's workflows, and has called it from Rust
- [ ] It is written down whether the fast paths of the processor (SIMD) are on, and how fast it is

## Log

- 2026-12-30T06:20Z started
- 2026-12-30T06:20Z What Kit needs of the library (T2721):
  - libghostty-vt 1.1.0 from its release archives, with the sums that our trial checked: libghostty-vt-1.1.0.tar.gz e6bc7f1299b57c74c61fbf8d8a05cc102974d0a848731dae568bb7a362eee570, libghostty-vt-1.1.0-deps.tar.gz a4165a3ad16193a0740eb77d1b1379d43cfd90f42d42a89bf74ce21794eb5ac8.
  - A static library that can be linked into a shared one (position independent), with all its public headers, none left out: terminal, render, modes, key, mouse, focus, paste, selection, search, formatter, osc, snapshot, size_report.
  - The trial's switches: -Doptimize=ReleaseSafe, -Dcpu=baseline, and --system with the unpacked deps archive, so that nothing is fetched. ReleaseSafe is the one that is wanted.
  - Pages of 16 KiB: the same library ran on both page sizes in the trial. Pictures in the terminal are not needed.
  - If SIMD can only be had with the second compiler, leave it off; the figure for plain text decides later.
- 2026-12-30T06:47Z arm64: Zig's own compiler stage builds; its built-in arm64 code writer crashes on the first program. Looking for a way round.
- 2026-12-30T07:22Z arm64: the library builds from source and two of its C examples run. Its own tests and the speed come next.
- 2026-12-30T07:22Z arm64: builds. Zig writes, the base's kind of clang compiles; Kit's cases 77 of 79, as with the official release. Tests, speed beside the release and the elements are left.
- 2026-12-30T07:22Z The engine builds from source on aarch64: 77 of 79 of Kit's cases, the count that Kit has with the ready-made one. Next: the elements of the image, both processors, and a trial with memory pages of 16 KiB.
- 2026-12-30T07:28Z The two elements are written on base/zig; their first build runs on an arm64 hosted runner, with the speed comparison.
- 2026-12-30T09:32Z Some green trial runs meant nothing, as their scripts only printed the results: the two arm64 crash studies, run 52697599374 (its examples, tests and comparison builds had failed) and the LLVM probe 52717084673 (its build had failed). The scripts now end with the result of what they check.
- 2026-12-30T09:32Z LLVM probe: Zig with the base's LLVM stops at configure. That LLVM is built for 3 processor targets and Zig's build requires 20. Not on the way to the M1; left.
- 2026-12-30T09:36Z The library's own tests on both processors, with the elements' build: 6791 passed, 261 skipped, 2 failed, the same two on each.
  - They ask for a system library that this build leaves out on purpose; that one check is now skipped, and new builds run on both.
  - A build of both elements takes 34 minutes on arm64 and 27 on x86_64 on a hosted runner, once, and then comes from the build cache.
- 2026-12-30T09:37Z The library's tests run on both processors: 6791 of 7054 pass, 261 are skipped by the project, and one check that needs the C library fails in each test program. That check is skipped in our build; a new build of both is running.
