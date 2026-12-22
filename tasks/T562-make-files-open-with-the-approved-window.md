---
id: T562
title: Make Files open with the approved window from the desktop and service
status: done
owner: Files lifetime agent
area: apps
created: 2026-12-22
updated: 2026-12-22T19:49Z
parent: T117
---

## Goal

Use the T561 Kit manifest fields for the approved 980 by 600 initial size and hidden title bar. The generated desktop and service commands currently omit both flags. Keep the minimum size and leave the generated files untouched.

Check with the image team before the first Files pin. Update the app’s runtime notes from T559 as needed.

## Done when

- [x] A normal launch and a window opened by activation both use the approved size and title bar without command-line overrides. Check a generated desktop entry and user unit.
- [x] Verify the change on main and notify Kit T299 and OS T519 of the revision and any remaining prerequisites.

## Log

- 2026-12-22T18:23Z blocked: Waiting for Kit T561 to land support for the window settings in the app manifest. The T552 activation checks continue with explicit flags.
- 2026-12-22T18:34Z Confirmed test/check.py reads --size from the start script. When T561 lands, read kit.size in the check as part of moving both scripts to the manifest. Verify kit.titleBar and preserve the minimum size too.
- 2026-12-22T19:04Z started: Move the existing window settings and check generated launchers with T552.
- 2026-12-22T19:04Z Kit T561 is on main at 266e8305. The launch settings are supported for desktop, service and manual starts. Kit verified overrides on both architectures.
- 2026-12-22T19:04Z unblocked: Kit T561 is available. Proceed with the manifest change and generated launch tests.
- 2026-12-22T19:04Z Created a separate worktree from origin/main e72132b9 with T561 and signed local merge f3259333 of Files lifetime 25a3298d. No conflicts. T559 is not in this base. Kit supports size=None in the headless launcher to omit the size flag.
- 2026-12-22T19:06Z Moved window size and title bar into the manifest and removed the flags from dev, start and all Files test launches. An offline Linux workspace passed type checking, 28 unit checks, 28 window checks and 21 lifetime checks. The real window was 980 by 600 on both ordinary and windowless activation and both reopens. Built the headless compositor to verify its decoration state independently.
- 2026-12-22T19:08Z Signed fba89f72 keeps the minimum 680 by 360. Built the headless compositor and staged the launcher, fonts, native module and Files bundle in private Linux mounts at their image paths. Checked the three unchanged service-files and ran the generated desktop command and user unit command directly. All four windows, desktop start, bus activation after windowless start and both reopens, had dimensions 980 by 600 and decorated false. No image or user-manager installation.
  - A separate stress case closed the initial mapped surface before the app content arrived. In all five attempts its saved key remained and a second desktop launch did not map a window. Closing after content appeared worked. Notified Kit and Apps to track independently.
- 2026-12-22T19:08Z checked: A normal launch and a window opened by activation both use the approved size and title bar without command-line overrides. Check a generated desktop entry and user unit.
- 2026-12-22T19:08Z Only the Files manifest and two application tests differ from the landed T552 work. The runtime documentation update is staged separately outside the tracked tree while T559 is pending. No push.
- 2026-12-22T19:09Z Handed Kit T569 the isolated early-close reproduction, the control that waits for content, and both logs via agentcom. Keeping the probe available until T569 lands. No early-close workaround in Files.
  - Confirmed the landed T559 README matched the reviewed bytes and merged b6e85e445 locally at 324579ba5. Signed 5ee194c5 documents the manifest, manual command, generated launch files, session bus, cache lifetime and current path limitations. Rechecking the exact four-file delta with the updated native module.
- 2026-12-22T19:11Z Reviewed the manifest, runtime notes, generated launch checks and all four signatures. Pushed 5ee194c5 with CI skipped while the isolated recheck runs. Kit agreed to a separate workflow. Main run 51144959754 covers T552 and T561 together.
- 2026-12-22T19:12Z Started Kit 51145693336 on 5ee194c5 with both architectures at 19:12 UTC. The first Linux check passed. The repeat with the updated native module continues in parallel. Read this run and main 51144959754 before landing.
- 2026-12-22T19:12Z Rechecked signed 5ee194c5 against b6e85e445 on isolated Linux. A clean offline install, type check, production and test bundles and rebuilt native host passed all 28 unit, 28 window and 21 lifetime checks.
  - Generated desktop, bus and user unit files agree on com.rougeos.Files despite the existing Kit namespace warning. Ran the generated commands directly with a private session bus. The compositor reported four focused, undecorated 980 by 600 windows across desktop, windowless activation and both reopens. No systemd installation or image boot.
  - Only four Files files differ. The working tree and whitespace check are clean. The T569 reproducer remains available to Kit.
- 2026-12-22T19:12Z blocked: Waiting for Kit run 51145693336 on both architectures and Apps coordinator verification on main before notifying Kit and OS.
- 2026-12-22T19:13Z The coordinator checked the 77 passing test results at 5ee194c5 and all four compositor records. The desktop and service commands gave focused windows at 980 by 600 with decoration disabled. The commands ran directly in the test session.
- 2026-12-22T19:20Z At 19:20 UTC run 51145693336 matches 5ee194c5. The arm64 build and compositor passed. The arm64 suites are running and x86_64 follows them.
  - OS T519 confirms that the current image build uses an earlier framework revision. Its result cannot verify Files activation. The next pin needs the new manifest and generated launch files.
- 2026-12-22T19:25Z Kit T569 traced the failed reopen to a close event lost before the first render connects the app. The coordinator verified five failed reopens in the original log.
  - Kit requested the same early.py on its landing. Keep the original probe and log, inspect each remap and owner PID and account for keys saved on prior session ends. The probe can exit successfully even with five failures.
- 2026-12-22T19:30Z Read main run 51144959754 at b6e85e445. All 18 jobs that ran passed. On each architecture the Files logs show 28 unit, 26 Home and 17 lifetime checks passed. No unjudged Files checks. The image resolver passed on both.
  - This covers the framework defaults and activation together. The Files manifest change still has to pass its separate run 51145693336.
- 2026-12-22T19:43Z Kit requested the original early-close probe on b357b800 before T569 lands. Dispatched the isolated test against the candidate and Files 5ee194c5. All arm64 jobs and x86_64 build and unit checks passed on 51145693336. Five x86_64 suites were still running at 19:42 UTC.
- 2026-12-22T19:43Z Kit requested a pre-landing check of T569 at b357b800 with Files 5ee194c5. Verified the original early.py SHA-256 before running a byte-identical copy in a separate archive. Building the matching native module and app from those sources.
- 2026-12-22T19:44Z Kit accepted both review findings on T569. An action with no window must leave a pending close intact. Even if a second activation precedes rendering, onClose must run once before that activation. The b357b800 check is now interim. Repeat the original probe on the new head before Kit lands.
- 2026-12-22T19:45Z The 19:45 UTC read of 51145693336 has 16 passing jobs and x86_64 behavior shard 2 still running. Inspected the finished logs. Both architectures passed all 28 Files unit, 28 Home and 21 lifetime checks and the image resolver. The recorded start and reopen sizes are all 980 by 600.
- 2026-12-22T19:46Z Interim Kit T569 b357b800 with Files 5ee194c5 and rebuilt native host passed the five original early.py trials. Every close preceded content. The trace held each close before connection and the app received each with one window claim. Every second launch remapped under the same bus owner.
  - Closed key sets exactly matched the prior session-end keys, from zero to four. Each reopen added one. The original script waits 350 ms before relaunch, so this result does not cover a held second activation or a pending action. Kit is revising those cases.
- 2026-12-22T19:47Z unblocked: All 17 jobs that ran passed in 51145693336 on 5ee194c5. Landed the four reviewed files in 9b431d416 on main. Rechecking the installed commands in isolation.
- 2026-12-22T19:48Z Verified a fresh offline installation of main 9b431d416 using the matching native build on isolated Linux. Passed 28 units, 28 Home checks and 21 lifetime checks. Read the light and dark snapshots and the generated desktop entry, bus file and user unit.
  - The four generated-command launches and reopens were focused, 980 by 600 and undecorated. Used a private bus and ran the generated commands directly. No systemd installation or booted image. Kit still warns about the older namespace under T533, with the correct ID in the files.
  - Notified Kit T299 and OS T519 of the exact revision, T569 for the early-close case and T557 for folder requests.
- 2026-12-22T19:48Z checked: Verify the change on main and notify Kit T299 and OS T519 of the revision and any remaining prerequisites.
- 2026-12-22T19:48Z done
- 2026-12-22T19:49Z OS started Files image integration in T519. Sent the locations of the old prototype installation and transient unit checks. The retained session service uses app-com.rougeos.Files.service in app.slice. The OS test must follow that owner across repeated launches.

## Result

The Files manifest now supplies the approved 980 by 600 size and hidden title bar for desktop launches, activation and reopening. Landed at 9b431d416 after both architectures passed. The coordinator verified the generated commands in a clean Linux session.
Image installation is tracked by T519. The separate early-close issue remains with Kit T569.
