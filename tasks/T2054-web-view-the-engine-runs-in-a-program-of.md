---
id: T2054
title: Web view: the engine runs in a program of its own
status: done
owner: t2054-engine-program
area: kit
created: 2026-12-27
updated: 2026-12-30T02:12Z
---

## Goal

The engine that draws web pages leaves the app's process, with ready-made builds. It is step 2 of the engine's page (kit/docs/proposals/web-view-engine.md, section 7).

The owner's answer of 2026-12-27 on T1656 settles what it waited for (D255): each app with a page open runs an engine of its own, and it ends soon after the last page closes.

Two things to carry from the start, since our browser is built on the same web view:

- A page's request for the camera, the microphone, the location, notifications or the screen is a message with the site's name and an answer that may come later. In an ordinary app it is refused at first.
- The page's pictures stay the graphics card's own, without a copy (T1660).

Nothing of Chromium is compiled here. If pictures or keys arrive clearly later than in one process, the plan is looked at again before going on.

## Done when

- [x] The engine runs in a program of its own inside the app's sandbox, on Linux and on macOS, and the app talks to it by messages of ours that name no engine
- [x] A crash of the engine leaves the app's window and its other pages' state; the page says so and can be loaded again
- [x] Measured against today's single process: the time from a key and a pointer move to the picture, memory for each app with a page open, and how soon it is given back after the last page closes
- [x] It is stated who owns a picture at each moment, and a check covers a picture that is given back late or never
- [x] What a hostile page or a hostile app could do with the messages is written down, and both outside readers have read the program before it merges

## Log

- 2026-12-27T15:32Z assigned: t2054-engine-program
- 2026-12-27T15:40Z Read the brief, the three pages, today's adapter and the surface code. The plan with its six points went to kit-coordinator; no code before the answer.
  - Found on the way: on macOS a port without a name reaches a program started with posix_spawn, and not one started by fork and exec (a plain Python trial on macOS 27.2.1).
  - The renderer does not call back for a picture it never drew, so "picture done" has to come from a guard that is dropped.
- 2026-12-27T15:40Z blocked: Waiting for kit-coordinator's answer on the plan (agentcom message 13700)
- 2026-12-27T15:50Z unblocked: The plan is approved. Pieces a (messages, limits, Linux channel) and b (picture done) come first, each handed in by itself; the measurement before anything on macOS.
- 2026-12-27T15:58Z Piece a is written: the messages, their limits, the account of what was asked for, and the Linux channel (d91f8c574). Its tests and 31 faults put back run as hosted jobs on both processor types.
- 2026-12-27T16:01Z First hosted runs of piece a (gh-52133909199 arm64, gh-52133920393 x86_64): 19 of 20 tests passed on both.
  - The one that failed was the test's own arithmetic (a subtraction below zero), not the ledger. Repaired; both jobs run again, with clippy and the 31 faults.
  - Not judged yet: the test that a graphics card's picture lies in its file. Neither runner has /dev/udmabuf, so it says NOT RUN.
  - Piece b (a frame says when nothing reads it any more) is committed and in its own job, gh-52134114560.
- 2026-12-27T16:15Z Piece a: 20 tests pass on both processor types (gh-52135173409 arm64, gh-52135191045 x86_64), clippy is clean, and 31 of 32 faults put back are caught.
  - The 32nd (a graphics card's picture with too many pixels) had no case of its own; it has one now, in the run that is going.
  - Found while reading it again: a thin picture in long rows could ask the app for 2 GiB. It is limited now, with its case and its fault.
  - Piece b: the backend's 99 tests pass. The proof with the real engine did not run: the job built the compositor without its test hooks, which --headless needs since T1995. Corrected, running again.
  - Piece c is written (the framework's side, and a stand-in engine without Chromium): 866fd4f6e, its first run is going.
- 2026-12-27T16:27Z started
- 2026-12-27T16:27Z Piece c, first full run of its checks (gh-52136507028, gh-52136517406): 9 of 14 pass on both machines.
  - One failure is a real fault, now repaired: an engine that hung at a message sent while the answer to an older question was still awaited was never said to be silent.
  - The other four were the checks' own mistakes and the stand-in's.
  - Piece a: the check of a graphics card's picture takes its buffer from the kernel's virtual card now, which the test container is given; it fails in CI when the card is not there.
  - Runs under way: gh-52137525581, gh-52137538151 (a), gh-52137551464, gh-52137564780 (c), gh-52136019815 (b), gh-52136529134 (d, first run).
- 2026-12-27T16:33Z Piece a is handed in: 20 of 20 tests and 36 of 36 faults on arm64 (gh-52137525581) and x86_64 (gh-52137538151), with a real buffer of the kernel's virtual card.
  - Piece d, first run (gh-52136529134): the real engine works as a program of its own, 12 of 13 checks both ways; the one is the known scale 2 (T1688).
  - After the last page closed, all of the engine's memory is back within 11 s; in one process about 290 MiB stay in use.
  - The gate's measurement runs (gh-52138281707). It also counts the time until our own drawing is submitted now.
  - Correction to the entry before: the real fault stood behind two of the five failures, not one.
- 2026-12-27T16:33Z Piece b is handed in: 99 of 99 of the backend's tests, both of its faults caught (gh-52137881992).
- 2026-12-27T16:40Z Piece c, third run (gh-52137551464 arm64, gh-52137564780 x86_64): 14 of 14 checks pass on both, clippy clean.
  - After an app was killed, quit, exited, or went with its engine hung or stopped, no engine was left, 50 times; the slowest took 3.0 s (a hung one).
  - 19 of 23 faults caught. Of the other four, one was caught and judged wrongly by the job's script; three checks saw too little and are sharpened.
  - Those run again: gh-52139222555, gh-52139246173.
- 2026-12-27T16:52Z The gate is measured (gh-52138281707, no graphics card, 1800 samples a row, old and new in turns).
  - Within the agreed limits: pointer to picture 6.22 to 6.21 ms in the middle, key to picture 6.13 to 5.86, the slowest in a hundred no later.
  - Over them in a second, smaller test: a single input into a page at rest is 1.2 to 1.3 ms later in the middle (30 and 40 samples, twice).
  - On an animated page our own drawing follows the picture 3 to 7 ms later than before. Whether that stays with a card cannot be said on a hosted runner, so a pack for a real machine is made next.
  - The app's side and the native module's part wait for the coordinator's word.
- 2026-12-27T17:10Z Piece (e) is written and in its first jobs (`9c389265d`).
  - `WebView` is in a package of its own, `@rouge-kit/web`, and uses the engine's program on Linux.
  - A page that stopped, or does not answer, says so under a notice with a Reload button. Its look is a proposal, with a canvas entry.
  - A behavior part, `web-view`, drives it with real input over the stand-in engine.
  - Of the pieces before: (a) 25 of 25 checks and 42 of 43 faults on both architectures. The one left is a slip in the job's own script, repaired there.
  - The app and the engine's side of the limits for each page: 15 of 15 on x86_64; the faults run now.
- 2026-12-27T17:28Z The behavior part `web-view` runs with a real window: a killed engine is said within 0.03 s, nothing else in the window changes, and Tab reaches Reload.
  - The rest of its checks run now; its first two runs stopped on mistakes of the check itself (the painter, the key).
  - The run of piece (a) showed a real fault in the new folder of one run: its name could come twice, so that the later removal took the next run's. Repaired in `4d4f4026f`, with a check.
  - With the real engine: a page that is stopped before the next one answers, or reloaded while that loads, opens again itself (for T2133).
- 2026-12-27T17:31Z `src` of a web view is the first address, not the present one: the rule, its example and the reason are in the page, the README and the change page (asked by Apps, T2147).
  - A `src` equal to the address reported last stays a visit. The address changes only when the next page answers, so leaving it out would strand an app that goes back to B while C still loads.
- 2026-12-27T17:36Z The gate is closed: on two real machines a page moves as evenly as before or more so, and a key press costs a little more, far less than the time of one picture.
  - Why a key does and a pointer's move does not is not known; it stays as a note.
- 2026-12-27T17:37Z The entry before this one in its right words: on two real machines a page moves as evenly as before or more so, and a key press costs a little more, far less than the time of one picture.
- 2026-12-27T17:38Z (a) the messages and the socket, (c) the framework's side with its stand-in, and (d) the real engine's program are handed in for review, at `66bc0e08f`.
  - (a): 43 of 43 faults seen on arm64, 42 on x86_64 (the last was a slip of the script, repaired since).
  - (c): every fault seen, no engine left in 50 rounds of each kind of end, on both.
  - (d): what the real engine says of a page, 8 of 8 on x86_64; the page's limits are in a table in `kit/docs/web-view.md`.
- 2026-12-27T17:49Z The behavior part `web-view` is whole: 29 of 29 on arm64 (gh-52145640625) and x86_64 (gh-52145625609), about 20 s, with six faults seen on both. It does not judge how the surface rebuilds.
  - The real engine: 9 of 9 on x86_64 (gh-52146320556), with a page that is stopped halfway among them.
  - (a) and (c) are being read by outside readers, at `66bc0e08f`.
- 2026-12-27T17:51Z The web package's texts have German and Korean drafts. With the native module built as the suites build it, the plain tests of files, preview, apps, fs and the command line package pass (gh-52147210822); types, lock file, plan, shards and notices pass too (gh-52145707897).
  - An agent's own job can run on a hosted Mac: `remote start --hosted --macos`, in `1016e16e0`, a commit of its own; its first job runs.
- 2026-12-27T17:51Z checked: A crash of the engine leaves the app's window and its other pages' state; the page says so and can be loaded again
- 2026-12-27T17:51Z checked: Measured against today's single process: the time from a key and a pointer move to the picture, memory for each app with a page open, and how soon it is given back after the last page closes
- 2026-12-27T17:51Z checked: It is stated who owns a picture at each moment, and a check covers a picture that is given back late or never
- 2026-12-27T17:53Z An agent's job on a hosted Mac works (gh-52147914714: ready after 30 s); Linux jobs are as before (gh-52147893592). It is `1016e16e0`, to land by itself.
  - Next: (f), the ports that carry the messages on macOS, in files of their own while (a) and (c) are read.
- 2026-12-27T18:05Z (f), macOS: the ports that carry the messages run on a hosted Mac (gh-52149145192: 20 of 21 tests). The red one was a true finding: a program that greets and is gone at once was taken for one that broke a rule. Repaired in `065a5bb96`.
  - A program that ends before it is let in, after strangers were at the door, is started once more; any other end is the end.
  - A picture's surface is asked itself before it is drawn, and its port given back first: with the port alive the renderer would copy it.
  - The piece (e) is handed in. The line's files wait for the outside readers' findings.
- 2026-12-27T18:14Z (f): the ports and the picture's surface on a hosted Mac (gh-52149685451, macOS 15): 22 tests, five rounds, all green; 18 of 20 faults seen. Two are not proven yet: for one the fault put back was too weak, for the other the job did not count a crash. Both go into the next job on a Mac.
  - Nothing uses these files yet: the line's own files stay as they are until the outside readers' findings are in.
- 2026-12-27T18:18Z Both outside readings and the coordinator's are judged; the list of what is to change before it merges went to the agent. The component and its package are read and accepted. After the repairs it is read once more. The notice for a stopped page gets a small design round of its own later.
- 2026-12-27T18:20Z The readings of the line, the program and the package are in. The shape stays; a list of repairs comes before it merges, in commits by theme. Then the checks of the line and the program once more on both processors, and one whole run of the branch.
  - Hosted jobs on a Mac have their own branch, `kit/hosted-mac-job` (`3b42c4136`), to land by itself: tried on a Mac and on Linux (gh-52151178829, gh-52151186282).
- 2026-12-27T18:51Z What the readings asked for is in the works, theme by theme, each a commit of its own on the branch: whose number a question has and what a page leaves behind; how long a text is on the line; a start that nobody waits for; a surface that is one producer's at a time; the line's room; a picture's files and a view's size.
  - None of it is verified yet: the first two jobs were red on the checks' own mistakes and one line that did not compile (gh-52153046589, gh-52153853156), which are repaired. Running now: gh-52154552659, gh-52154566122 and the one for the newest commits.
- 2026-12-27T19:49Z What the readings asked for is in the branch (head 2217e52be), by theme, and its page with it.
  - Clean on x86_64 (gh-52160652620): 55 unit tests, 16 checks with the stand-in, clippy.
  - Faults put back and seen: 56 for the readings' points, 2 for two repairs of my own, 42 of the line's older ones on both types, 47 of the framework side's older ones on x86_64; the last of those run on arm64.
  - The real engine works as before on both types (gh-52157182063, gh-52157171021), and its program ran on a hosted Mac for the first time (gh-52158419167).
  - Next: a look at today's engine on a hosted Mac, main merged once more, then the one whole run.
- 2026-12-27T19:57Z Today's engine in the app's process crashes at some starts on macOS, on main as on this branch (gh-52159852456: 2 of 8 and 4 of 8 starts on a hosted Mac). It comes from main, not from this branch.
  - Likely cause: the window tells the page's size before the engine's library is loaded. A repair of a few lines is being tried on a Mac (gh-52163184927).
  - The macOS native module builds on the branch, and everything with the web view checks there.
- 2026-12-27T19:58Z The framework side's 47 older faults are seen on arm64 too (gh-52159408675 and gh-52161212466). The first of the two jobs is marked failed: two faults in its older list no longer fitted the code, and were written anew for the second.
- 2026-12-27T20:24Z On macOS a view that is laid out before the engine is loaded no longer ends the app: a commit of its own. On a hosted Mac the start ended by itself in 3 of 6 tries before it, and in none of 16 with it.
- 2026-12-27T20:45Z What the second reading asked for is on the branch, in six commits up to ba3d583fa: the line, one rule for sizes, windows of a page, the engine's folder and the app's variables, a hold of its own for each page, and the page of the docs.
  - Clean build on both types (gh-52167569215 x86_64 with clippy, gh-52167579592 arm64): 60 unit tests, three rounds, 17 with the stand-in, 14 of the surface's.
  - Under way: each repair taken out again on both types, the parts surfaces and web-view, and the real engine.
- 2026-12-27T21:53Z main is merged into the branch (ten behavior shards; the web view's part is in the eighth).
  - The types, the lists of parts and notices, and the packages' tests are green on the merged tree (gh-52175968144: 235 and 208 tests); the lint is clean and kit-web's 79 tests pass on x86_64 (gh-52175977932).
  - The web feature gives no crate that the renderer uses other features, so it is still compiled once in the build job (gh-52176846027).
  - Under way: the real engine's 13 checks on both types, and the macOS side's own run. Then one whole run.
- 2026-12-27T22:21Z The whole run is green on both types, the Mac job too (52177806082, head ea9921d83).
  - The web view's part has 34 checks in 26 s, the surfaces 20 in 2 s, and kit-web's 79 tests ran in the Rust unit job of both types.
  - The real engine in its own program: 13 checks on both types, and the two faults put back were seen (gh-52176251290, gh-52176261630).
  - Handed to the coordinator for landing. Next: the macOS side, whose own checks are green (gh-52176793509).
- 2026-12-27T22:33Z Joined in the forty-sixth's tree after its whole run (52177806082) was read job by job: green in every job on both architectures and on macOS. The macOS half follows on a branch of its own.
- 2026-12-27T23:08Z The macOS side goes on, on a branch of its own over the joined tree (`kit/t2054-mac-engine`, not pushed yet).
  - The app now makes both ports of the line itself, and lets the engine's program in with one answer. Every right that comes is judged as it comes, by its kind and by its whole shape.
  - A Mac job runs the checks with each of 42 faults put back; a Linux job runs the same sources there.
- 2026-12-27T23:55Z The Linux half is on main with f92f43261: the engine runs in a program of its own, and `WebView` is in `@rouge-kit/web`. The whole run 52187839185 was read job by job on both processor types and macOS, with none red.
  - Open: the macOS half with its two readings, and the look of the notice for a stopped page.
- 2026-12-28T00:04Z The macOS half is on its own branch, kit/t2054-mac-engine, on main with the forty-sixth: three commits (the line and the program's start, the engine's program, the step in CI with the pages).
  - The new step passed on a hosted Mac: 32 tests of the crate and 18 with the stand-in, in 83 s (run 52186473771).
  - On Linux the same sources: 63 and 17 tests, no lint (run 52186479462).
  - Next: the rest of the faults put back one at a time, the real engine on a Mac, then the whole run.
- 2026-12-28T00:14Z From the apps' trial (T2253, hosted job gh-52192225822, arm64): the first time the component itself ran over the real engine on Linux.
  - One view with a fixed address, two local pages: both were fetched, both titles and addresses arrived, and Back and Forward were right before the link, after it and after going back.
  - After the check the cleanup of the test session printed twelve lines about processes it may not read; nothing failed by them.
- 2026-12-28T01:21Z The macOS half: every one of 44 faults put back was seen by a check (runs 52186473771, 52197729053, 52199316693).
  - The real engine on a hosted Mac, in the app's process and in its program: both measured, 14 checks of pages passed, no engine left (run 52199316693).
  - Two checks that waited for a state which the next one can overtake are repaired, in a commit of their own that went to the coordinator (run 52196633955).
  - Main with the forty-seventh is merged. The whole run on both processors and a Mac is under way; the hand-in follows it.
- 2026-12-28T02:13Z The macOS half is handed in: kit/t2054-mac-engine at 1c65782bf.
  - The whole run 52203127897 is green in every job, on both processors, on macOS 15 and on macOS 27.
  - The new step runs on macOS 27 too, as the same step: 32 and 18 tests passed on each.
  - Next: the coordinator's reading, then the two outside readings. Beside it, a section on running the demo on a Mac (T2276).
- 2026-12-28T02:42Z The macOS half is handed in and read by the coordinator; its whole run was green on both processor types and on macOS. Both outside readers have it now.
- 2026-12-28T02:50Z The web demo runs on a hosted Mac with the engine in its own program (gh-52210496364): a page, its link by a click, and Back.
  - The demo did not build before: its theme lacked the design tokens that the web view's notice uses. Repaired in 93a7b79df.
  - How to run it and a check of it is in kit/docs/web-view.md, "Running it on macOS" (058e50b0a), and with the apps' coordinator for T2276.
- 2026-12-28T02:56Z The readings of the macOS half are in (the coordinator's and two outside ones): the design stays, and a list of corrections comes before the merge.
  - Next: one commit with them, each with its check seen red, some measurements, then a whole run.
- 2026-12-28T02:56Z Both outside readings of the macOS half are in and judged; the repairs are with the agent.
- 2026-12-28T03:13Z The points of the macOS readings are written, with their checks and the page. Two hosted jobs run: the Mac (gh-52215017702) and Linux with the lints (gh-52215218479).
- 2026-12-28T04:35Z The new cases of the macOS line are red on the branch as it was and green with the change.
  - Linux: the tests, the lints and 10 of 10 faults (gh-52217103514). Mac: the tests, three rounds of them, and 16 of 16 new faults (gh-52216687952).
  - The 44 older faults run once more, as their code changed (gh-52224522392). The commit comes after that.
- 2026-12-28T05:18Z Committed locally: 71e41e816 (the points of the readings), and main with the fiftieth merged (847b25659). Not pushed yet.
  - gh-52224522392 ended at the 45 minutes a job may take: the tests green, 22 of the 44 older faults seen, none missed. The other 22 run now (gh-52230402379). The whole run follows.
- 2026-12-28T06:12Z gh-52230402379 judged none of the 22 faults it was for: the script's own helper waited for a child that the first fault leaves stopped, until the 45 minutes were over. The clean build was green in it (38 and 19 tests, three rounds).
  - The helper is repaired and tried by itself; the 22 run again on the branch as pushed, 847b25659.
- 2026-12-28T06:30Z The other 22 older faults are seen, none missed (gh-52237459623). With gh-52224522392 that is 44 of 44, and 16 of 16 new ones (gh-52216687952).
  - The whole run of both systems is started on 847b25659.
- 2026-12-28T07:16Z The macOS half is ready to be read: kit/t2054-mac-engine at 298031f5e.
  - The whole run passed on both systems, 52239875047 on 847b25659: arm64, x86_64, macOS 15 and 27. The commit after it is Markdown only (the entry for app authors as a file of its own).
  - All faults put back were seen: 44 older and 16 new on macOS, 10 on Linux.
- 2026-12-28T07:28Z The macOS half is accepted and goes into the next joint build.
  - Piece (g) begins: the way that ran the engine inside the app is taken out, on kit/t2054-in-process-out, from 298031f5e.
- 2026-12-28T08:02Z Taking out the in-process way: the code and the pages are written, on kit/t2054-in-process-out. First results with the real engine and one way left:
  - Linux (gh-52250305262): the probe's check 13 of 13, scales 34 of 34, states 13 of 13, and the pack's reading runs. macOS (gh-52250309625): the demo's three checks pass.
  - That Linux job is red all the same: the probe is linted now and had a constant that nothing used (removed), and my script counted processes that had already ended. Both run again.
- 2026-12-28T08:11Z On main with 4646f0429: on macOS too, the engine is a program of its own. What is left is the old way inside the app's process, being taken out.
- 2026-12-28T08:36Z The in-process way is out, on kit/t2054-in-process-out with main merged. Seen with the real engine:
  - Linux (gh-52252943746): lints, the tests of kit-web, the probe's check, scales, states and the pack's reading. macOS (gh-52252948285): states, latency, pages, show.
  - Found on the way and repaired in a commit of its own: text from an input method never reached a page of the real engine. The probe has a check for it, red without the repair (gh-52254856132).
  - What web-probe can no longer compare: the engine in the app's process against the engine in a program of its own. That was a moving page's hand-over, start of drawing and submit; a move and a key on a page at rest; the memory of the two; the engine's start marks. Each is still measured for the one way there is, except the start marks. No measurement we still need had the old way as its only control, so the probe does not keep it.
- 2026-12-28T09:29Z The engine is only ever a program of its own: handed in on kit/t2054-in-process-out (d9448ccae).
  - The whole run is green (52259027569, 39 jobs, both architectures, macOS and macOS 27). With the real engine: gh-52252943746 on Linux, gh-52252948285 and gh-52258013341 on macOS.
  - Not covered by a check with the real engine: that a page is told it has the keyboard, and the new picture that is asked for after all were lent.
- 2026-12-28T11:12Z The merge of main (51fc09a07) is pushed to kit/t2054-in-process-out and its whole run is going (52278449760): arm64 and macOS 15 have ended without a failure, macOS 27 and x86_64 are still running.
  - When it is read, the head goes to kit-coordinator for the next train.
- 2026-12-28T11:27Z The whole run on 51fc09a07 is read (52278449760): arm64, macOS 15 and macOS 27 are green; on x86_64 two lines are red, canvas.switch and spinner.back.
  - Neither is of this piece, which changes no component and no canvas. The first is over its limit on main too, where it was left unjudged on a slower runner; the second passed in every other run that was read. Both jobs run once more on the same head; the head and both results are with kit-coordinator.
- 2026-12-28T11:40Z Both red jobs of 52278449760 passed when run again, once, on the same head. canvas.switch was at 5.98 frames of 6, so it stays on its limit; spinner.back read the arc whole this time. Told to kit-coordinator as one red and one green each.
  - 51fc09a07 is ready for the next train.
- 2026-12-28T12:24Z The next piece is begun, on top of T2303's app half. Its check runs on a Mac now (gh-52294340994).
- 2026-12-28T12:36Z The Mac job of the last piece has run (gh-52294340994). Its result and a question on how to go on are with kit-coordinator; nothing of the piece is handed in or pushed.
- 2026-12-28T12:47Z Handed over. kit/t2054-in-process-out at 51fc09a07 is pushed and ready to land; its whole run is 52278449760.
  - Left: landing it, one question on the last piece that is with kit-coordinator, and the design round of the notice when it is called for. No job is running.
- 2026-12-28T13:19Z In the 59th build (kit/joint-59a); both whole runs started.
- 2026-12-28T13:44Z On main with the 59th build (dee5decaf).
- 2026-12-28T15:24Z blocked: The coordinator: the last piece is being weighed and nothing of it lands for now. The first three pieces are on main; no agent is at work on it.
- 2026-12-30T02:12Z unblocked
- 2026-12-30T02:12Z checked: The engine runs in a program of its own inside the app's sandbox, on Linux and on macOS, and the app talks to it by messages of ours that name no engine
- 2026-12-30T02:12Z checked: What a hostile page or a hostile app could do with the messages is written down, and both outside readers have read the program before it merges
- 2026-12-30T02:12Z done

## Result

The engine that draws web pages runs in a program of its own, on Linux and on macOS, inside the app's sandbox. A crash leaves the app's window as it is, and all its memory is back within 11 seconds after the last page closes. On main since the 59th build (dee5decaf); both halves were read by both outside readers.

The piece that was still being weighed does not land. The task stood as blocked for that longer than it had to: the coordinator's mistake.

What a browser needs next are tasks of their own: pages that live apart from their view, profiles, and copying on Linux (T2342).
