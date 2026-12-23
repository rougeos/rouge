---
id: T562
title: Make Files open with the approved window from the desktop and service
status: done
owner: Files lifetime agent
area: apps
created: 2026-12-22
updated: 2026-12-22T20:51Z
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
- 2026-12-22T19:58Z Rechecked 2bff8452 with the original early-close probe. Five of five real launches reopened correctly after the 350 ms delay, with unchanged session owners and no orphaned keys. The four tests with a simulated host and a handler registered in an effect also passed.
  - Files registers its launch handler at process scope and can do so before the window is mounted. Checking a second launch held across this case separately.
- 2026-12-22T20:01Z On 2bff8452 both registration timings lost the second activation in the full Files component with a simulated host. SQLite had no surviving key and no window was requested. A delayed activation did reopen.
  - Kit confirmed the ordering bug and changed the hold to start with the close itself. Repeating both checks on c3e25ba1.
- 2026-12-22T20:01Z Accepted Kit candidate c3e25ba1 for workflow testing. Eight Kit tests passed. The same Files probe passed four sequences with both the full component and a minimal view. On a simulated host both early timings retired the old SQLite key before requesting one new window.
  - The original Linux compositor probe passed all five early closes and delayed reopens with the same bus owner per pair, one new key and no orphan. Kit owns the workflow and landing. Notified OS T519.
- 2026-12-22T20:02Z Kit requested further checks for unmounting, Strict Mode and shared state before running its workflow. The passing evidence applies to c3e25ba1. Repeat against the revised candidate before acceptance.
- 2026-12-22T20:05Z Kit sent 52a06db3 for verification. Its React change from c3e25ba1 is documentation only. Asked Kit to reconcile the three remaining framework checks before landing. Running the same Files checks against this revision.
- 2026-12-22T20:06Z 52a06db3 passed the Files checks. The rebuilt Linux compositor handled all five early closes and delayed relaunches. Every pair kept its bus owner, old session keys and one new window key. No orphaned keys.
  - The two immediate launch timings passed with the full Files component and minimal view on a simulated host. Eight Kit unit cases passed. Sent results to Kit, which still owns its additional checks and workflow.
- 2026-12-22T20:08Z Kit addressed its three review points in 09184387. Only the React reconciler and its test changed. Repeating both Files probes and checking that the revision chosen for the workflow has the same sources.
- 2026-12-22T20:09Z 09184387 passed all five real delayed reopens. Four sequences passed in both versions of the simulated-host test. All 26 React tests passed, including 14 early-close cases covering Strict Mode and removal before the callback.
  - Sent the evidence to Kit. Compare the workflow revision with these sources before landing.
- 2026-12-22T20:13Z OS T519 now builds the real Files app in place of the prototype on its work branch. It uses the generated entries and starts the service without a window at sign-in. No booted image test yet.
  - Reviewed the installation and activation checks. Asked OS to distinguish an unavailable compositor query from a successful empty window list. The image run awaits the T569 merge and the x86_64 build cache.
- 2026-12-22T20:13Z OS confirmed the false pass in its Files test and assigned a fix. The two checks for no Files window will require a successful reading that also shows a known session window.
- 2026-12-22T20:14Z The workflow for T569 uses 9517a7ef. Compared the sources with 09184387. Only a comment changed in the reconciler. Repeating the two probes on the exact workflow revision.
- 2026-12-22T20:16Z Accepted 9517a7ef for the Files portion of T569. Same JS as 09184387. Verified 26 React tests and both sets of four Files registration cases. Five of five real reopens mapped with the correct keys.
  - The original probe stops on mapping and logged only four first frames. Repeated with an explicit frame wait. All five drew a focused 980 by 600 window without a system title bar.
  - Reviewed OS 433a19d1. Failed reads now fail the window checks. This was source review, with no booted image.
- 2026-12-22T20:46Z Kit landed T569 on main at 2eaf47ee. Verified that the framework, Files and compositor sources match the merged branch e9643a19 and sent the pin to OS. Rechecking the real launch against the newer native code and renderer pin from main.
- 2026-12-22T20:47Z All eight Files activation traces matched 9517a7ef on the merge and 26 React tests passed. A fresh native build uses the exact newer renderer commit found in the project’s existing cache.
- 2026-12-22T20:51Z Verified the merged sources with the native module rebuilt offline in 3 minutes 24 seconds against the pinned renderer. All five delayed reopens kept their process and added one key. The previous sessions stayed intact.
  - The original probe terminates on mapping and logged four first frames. A separate wait for rendering saw five focused windows at 980 by 600 with no system title bar. Kit and OS have the results. The booted image is still T519.

## Result

The Files manifest now supplies the approved 980 by 600 size and hidden title bar for desktop launches, activation and reopening. Landed at 9b431d416 after both architectures passed. The coordinator verified the generated commands in a clean Linux session.
Image installation is tracked by T519. The separate early-close issue remains with Kit T569.
