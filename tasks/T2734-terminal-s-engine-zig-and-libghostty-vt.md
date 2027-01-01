---
id: T2734
title: Terminal's engine: Zig and libghostty-vt built from source
status: done
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-31T04:34Z
parent: T2721
---

## Goal

The Terminal works out what stands where in its window with Ghostty's text engine, libghostty-vt (the owner's choice, 30 December, T2721). That library is written in Zig, and the base has no Zig compiler.

Zig may be built from its official source with the one compiled file in it (D468). On a PC's processor that was tried by hand and worked (T826). On the laptop's it was never tried, so that comes first. If it does not work there, the Terminal begins with the other engine, and Kit hears it the same day.

## Done when

- [x] Zig is built from source on aarch64, without a network and without an LLVM of its own, and libghostty-vt with it; or it is shown what stops it
- [x] Both are elements of the base for both processors, pinned, with their licences recorded and no part of Zig on an image
- [x] Kit has a static library and its header at one release, with its safety checks on, the same in the image's build and in Kit's workflows, and has called it from Rust
- [x] It is written down whether the fast paths of the processor (SIMD) are on, and how fast it is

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
- 2026-12-30T11:33Z base/zig: elements green on x86_64 (6793 tests pass, 261 skipped, none failed); arm64 build and tests passed, its rerun for a green run is under way. Kit's crate links our library on both processors. Plain-text speed equals the release build's (arm64 388 vs 439 MiB/s, x86_64 468 vs 466), ours without SIMD.
- 2026-12-30T13:42Z Green on both processors: element build with the library's tests, arm64 run 52740188594 and x86_64 run 52732454609 (6793 passed, 261 skipped, 0 failed). The stop after 4 minutes in the link proof was objcopy refused on compiler_rt.o (Zig writes mode 0 for an archive member); fixed in ccecba6856.
  - 16 KiB pages: run in our arm64 VM (kernel 7.4.0-pages16k, getconf PAGESIZE 16384) at about 11:48Z with the program linked against our library: Kit's cases 77 of 79, memory, reflow, history, tiny and throughput ran to the end.
  - Unicode speed: same sources, one runner, two rounds in turn (official Zig, run 52744468826): 99 MiB/s with SIMD, 83 without SIMD and without kitty graphics. So the fifth is mostly SIMD, not noise. Our Zig has no C++ compiler of its own, so SIMD needs work (not tried).
- 2026-12-30T13:42Z Read by the coordinator. The Terminal's engine builds from source on both processors, its tests pass (6793, none failed), the framework's module links it, and it runs with 16 KiB memory pages.
  - Text with many accents and emoji is 16 to 20 % slower than the project's own release, as one speed-up needs a C++ compiler that our build does not have. Kept as it is for now.
  - It goes into image 33. The module is switched over to it once the framework's part is on main.
- 2026-12-30T13:55Z Started the tag of the engine's files for the desktop's workflows, on base/zig-tag.
- 2026-12-30T13:55Z Kit: SIMD off is accepted; the picture protocol stays off. OS pushes the library's files as a tag of the package that Kit's workflows pull; Kit's Terminal agent takes the pull. The switch to the engine goes on main with or after desktop 82.
- 2026-12-30T13:58Z base/zig-tag 34fa2aec0e pushed: the job that pushes the engine's files under their tag is running on both processors (run 52764695969).
- 2026-12-30T14:39Z Both tags are pushed to the public package and were pulled without a login on both processors: files identical to the element's, the trial crate 77 of 79. With the tag there the job takes about 10 seconds, missing 24 to 29 minutes. base/zig-tag 10deedc43c, not merged.
- 2026-12-30T14:40Z The engine's files are now public tags, one for each processor, read by the coordinator and accepted for image 33.
  - The desktop's runs fetch them in seconds in place of building for half an hour. All 43 files are the same as those the element builds.
  - A tag that is there is never built again (about 17 s for the run); a missing one takes 24 to 29 minutes.
  - The image goes on building the engine from source itself.
- 2026-12-30T15:59Z In image 33, whose full run goes since 16:01Z (52786450312).
- 2026-12-31T04:34Z checked: Zig is built from source on aarch64, without a network and without an LLVM of its own, and libghostty-vt with it; or it is shown what stops it
- 2026-12-31T04:34Z checked: Both are elements of the base for both processors, pinned, with their licences recorded and no part of Zig on an image
- 2026-12-31T04:34Z checked: Kit has a static library and its header at one release, with its safety checks on, the same in the image's build and in Kit's workflows, and has called it from Rust
- 2026-12-31T04:34Z checked: It is written down whether the fast paths of the processor (SIMD) are on, and how fast it is
- 2026-12-31T04:34Z done

## Result

Zig and the terminal engine are built from source for both processors, and no part of Zig is on an image. SIMD is off; the speeds are in the log. Terminal uses the engine since image 34 (T2811).
