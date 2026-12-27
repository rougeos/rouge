---
id: T985
title: Compositor: several screens, connected and taken away while in use
status: in-progress
owner: t985-real-screens
area: kit
created: 2026-12-23
updated: 2026-12-27T00:25Z
blocked: Waits for the trial with two real screens: someone has to plug and pull monitors on the test machine. The pack is ready.
---

## Goal

Our compositor draws one screen. A person who plugs a monitor into a laptop gets nothing on it, and T121 (monitors do not flash), T122 (layouts remembered for each monitor) and the menu bar's place all assume that several screens work.

This task is that base: a second screen that appears, shows windows and goes away again, each at its own scale and refresh rate. No task for it was found when the board was read (T982).

The owner, 2026-12-18 (D171): "For multi-monitor support, it should be as much as possible like macOS, where the connected monitors don't flash when plugging in a new one."

## Done when

- [x] A short design accepted by the coordinator: where a new screen goes, which one has the menu bar and the dock, a window over two screens at two scales, what happens to windows when a screen goes and comes back, frames and refresh for each screen, the lock screen on all of them, what an app is told
- [ ] Built in steps that can each land, with checks on headless screens that come and go; nothing on the first screen blinks or waits for the second
- [ ] Seen on real hardware with two screens (the lab machine or the laptop, by its coordinator)

## Log

- 2026-12-23T19:13Z started: Reading for the design while T980's proving job runs; the design comes first, nothing is built.
- 2026-12-23T19:18Z The design is written: desktop/compositor/docs/proposals/several-screens.md on kit/d-several-screens. Nothing is built.
  - Counted: 167 reads of the one output in 95 functions of 19 files, and 19 pieces of state kept once that belong to one screen.
  - Read in the library at our pin: switching a screen on is a call that waits, on the thread that draws every screen; and when the card is short of bandwidth, a running screen whose scene is not handed over is drawn black. Both have a proposed way around, to be tried before step 3 is built.
  - Six steps; the first changes nothing that can be seen. Three questions for the owner, each with a pick. They are not in the inbox: the coordinator reads the page first.
- 2026-12-23T19:21Z The coordinator has accepted the design. Added to the page, head 2c42deb2a of kit/d-several-screens: what happens when the call that lights a screen never comes back, the scale of a screenshot over two screens, and that the three questions are held.
  - Step 1 waits for tree E and an hour the coordinator gives; nothing of it is written until then. Next, after T980 and T983: the trials of section 5 on a virtual card, if the hosted runner's kernel has one.
- 2026-12-23T19:21Z checked: A short design accepted by the coordinator: where a new screen goes, which one has the menu bar and the dock, a window over two screens at two scales, what happens to windows when a screen goes and comes back, frames and refresh for each screen, the lock screen on all of them, what an app is told
- 2026-12-23T19:49Z The trial of section 5 on a virtual card is run (gh-51422680541; the hosted runner's kernel has one). Two screens at 60 Hz, the second switched on and off five times each way: the first missed no refresh.
  - All on one thread: the call holds us 1.2 to 1.3 ms. Lit by a thread first: 17.9 to 18 ms, one refresh of the new screen, since the library's last call waits for it. So that call must be made not to wait, in step 3.
  - It says nothing of a real monitor, which a virtual card does not have. That waits for the test machine; the same program can be used (branch kit/t985-virtual-card, not for landing). The page has the numbers.
  - A first run (gh-51421924015) drew nothing, by a fault of the program, and counts for nothing.
- 2026-12-23T20:24Z The design has a new section, what it leaves room for so that several desktops (T629) can follow; from T629's reading of the source. Head 47df6f420, document only, one commit on top of the one in the fifth tree; the coordinator is asked to accept it.
  - One thing in the page was wrong and is corrected: a window's place to return to is counted from its screen's corner, not in the plane, since a screen can come back elsewhere.
- 2026-12-23T20:33Z Step 1 is begun ahead of its hour, at the coordinator's word: first the files that none of the four open compositor branches touches. Branch kit/t985-per-screen, from the fifth tree; three commits, 9cd04cd93, none meant to change anything that can be seen.
  - What keeps the screen on is looked for on every screen there is.
  - A pass's screen is read once, where the pass is prepared, and handed to the frames and the grips' tints.
  - A popup that goes remembers the screen that showed it.
  - This is a small part. The four branches share 17 of the source files; the state of a screen, and the functions nearly every caller uses, are in those. So the rest waits until the four are in. Nothing is checked yet: the hosted run is started.
- 2026-12-23T20:41Z The coordinator agreed to one line in main.rs, so the design's two questions have their names now (screens.rs): every window there is, and the windows in sight on a screen. Five places ask the second. With one screen both answer the same.
  - The design page has four more pieces of state that belong to one screen, found on the way. One of them would show: a frame of one screen marks a window's new corners as shown on the other too, where the old ones would stay.
  - Head 54bf603a9 of kit/t985-per-screen; its hosted run is gh-51433397660, not ended yet.
- 2026-12-23T20:47Z The first three commits (9cd04cd93), gh-51431949062, arm64: 279 unit tests, clippy, and 12 steps in both renderers, 1140 PASS and 0 FAIL.
  - The run itself is marked failed, by my job script and not by the compositor: it counted the lines that say a step begins as well as those that say it ended (49, where it expected 24). All 24 steps ended with 0 failed.
  - The run of the head 54bf603a9 (gh-51433397660) has the same wrong count and will be marked failed for it too; it is judged by its lines.
- 2026-12-23T20:56Z The part of step 1 that could be done now is done: kit/t985-per-screen, 54bf603a9, five commits; it stays off the tree until the step is whole.
  - Its run gh-51433397660, arm64: 279 unit tests, clippy, 12 steps in both renderers, 1140 PASS and 0 FAIL, all 24 steps ended with 0 failed. It is marked failed for the wrong count of my job script told above, which is repaired.
  - Not run: the whole headless check, x86_64, bench_frames. They come with the whole step.
  - The rest waits for the coordinator's word, when the four open compositor branches are in.
- 2026-12-23T22:17Z blocked: The rest of step 1 waits for four branches to be in the tree (T664, T972 with T455, T1007, T1008), then for the coordinator's word. What could be done before is ready: 54bf603a9 on kit/t985-per-screen.
- 2026-12-23T22:44Z The page is on main in 75ed6b00e.
- 2026-12-23T23:33Z OS coordinator: whether a laptop goes on with its lid closed and a monitor connected is the owner's to say, since D135 allows no exception today. The recommendation is yes, as on macOS, with sleep within 5 seconds once the monitor is unplugged. It is asked when the steps for several screens begin.
- 2026-12-25T22:42Z Moved forward: the owner wants 120 pictures a second with a 5K screen attached (T1566), and today the desktop draws only one screen.
  - The rest of step 1 no longer waits for T1007 and T1008, which wait for an answer of the owner's. They will be brought onto the new tree when they are answered.
  - Of the four branches it waited for, T664 and T972 with T455 are on main.
- 2026-12-25T22:42Z unblocked
- 2026-12-25T22:43Z assigned: t985-screens
- 2026-12-25T22:43Z started
- 2026-12-25T22:43Z t985-screens takes step 1: branch kit/t985-step-1 from main 2662b1b91. Reading and counting first; a plan goes to the coordinator before code.
- 2026-12-25T22:44Z Recounted on main: 150 reads of the one screen in 90 functions of 22 files (test modules left out). Plan for step 1 sent to the coordinator; no code until the answer.
- 2026-12-25T22:49Z Part 1 written on kit/t985-step-1 (not pushed yet): the five earlier commits on today's main, then three commits that move 18 fields into screens::ScreenState. A hosted build, unit tests and clippy (gh-51859872303) are running on a trial copy, kit/t985-step-1-try.
- 2026-12-25T22:54Z Part 1 pushed to kit/t985-step-1 at e5f643006. Its trial build passed: build, 365 unit tests, clippy (gh-51859872303). Now running: the whole desktop run with x86_64 (51860433759), and a hosted job that builds each commit and takes the frame timings before and after, five times by turns (gh-51860430760).
- 2026-12-25T23:13Z Part 1 of step 1 (e5f643006): desktop run 51860433759 read whole, 6,590 checks a processor type, 0 FAIL, all 196 steps; the change read. Before it lands: the before and after of a frame's time, whose first job measured nothing.
  - The closed lid with a monitor attached is asked of the owner by OS as T1569. For step 3: the built-in screen is taken away when the lid closes and given back when it opens; what triggers it comes from the base after the answer.
- 2026-12-25T23:14Z Part 1, desktop run 51860433759 on e5f643006: every job passed, 6590 PASS and 0 FAIL on arm64 and the same on x86_64, 365 unit tests. All nine commits build with no warning. The frame timing job ran nothing the first time (my script did not copy the probe programs); it is running again (gh-51862672968).
- 2026-12-25T23:26Z Part 1 sent to the coordinator to land: kit/t985-step-1 at e5f643006. Frame timings before and after are the same within 0.04 ms (gh-51862672968, five rounds each, 149 PASS and 0 FAIL every round).
- 2026-12-25T23:28Z Part 1 of step 1 is on main (eec5b6069): eighteen fields in one struct for each screen, windows asked for by two names. Frame times before and after, five rounds by turns: five of six cases alike, rounded windows on the card's painter 5.76 ms against 5.72, to be looked at in part 3. Main's own runs are started. Part 2 begins.
- 2026-12-25T23:30Z Part 1 is on main (eec5b6069). Part 2 begun on main: every reader of the screen, its scale, room and refresh is told which screen. A trial build and unit tests are running (gh-51864552327, branch kit/t985-step-1-part-2-try).
- 2026-12-25T23:35Z Part 2 pushed to kit/t985-step-1-part-2 at 6df38f6ba (trial build, 365 unit tests and clippy passed, gh-51864552327). Now running: the whole desktop run (51865038762) and the frame timings before and after (gh-51865035992).
- 2026-12-25T23:54Z Part 2 sent to the coordinator to land: kit/t985-step-1-part-2 at 6df38f6ba. Desktop run 51865038762 all green, 6590 PASS and 0 FAIL on arm64 and on x86_64; frame timings as main's (gh-51865035992).
- 2026-12-25T23:55Z Part 2 (6df38f6ba) read whole and accepted: every reader of the screen, its scale, its room and its refresh is told which screen. Its desktop run 51865038762: 6,590 checks a type, none failed; frame times as before. It is in the joint tree kit/joint-u. Part 3 begins on top of that.
- 2026-12-26T00:26Z Step 1 part 3 is ready to land: kit/t985-step-1-part-3-done at 93ba965ed, on kit/joint-u (0bc692fd5).
  - Comp::output is gone; a screen's frames are told which screen; each backend keeps one screen's parts in its head.
  - Every commit builds without warnings, 367 unit tests and clippy pass. Desktop run 51868539841: 6598 PASS, 0 FAIL on each processor type, the same count as on the base.
  - Times, five rounds each by turns: every median within 0.04 ms. Part 1's 0.04 ms did not come back over ten rounds of five builds.
  - No new check, so no fault was put in.
- 2026-12-26T00:31Z Step 1, part 3 accepted: read whole, desktop run 51868539841 with 6,620 passes a processor type and none failed. It lands with the next build. Step 2 (a second screen without a monitor, that comes and goes) begins with a plan.
- 2026-12-26T00:32Z Step 2's plan is accepted, in four parts that land one by one:
  - what is right only with one screen;
  - a screen comes;
  - a screen goes, the main one and the last one too;
  - two screens paced so that neither makes the other late.
  - A screen that comes while the desktop is locked shows the cover from its first picture; that has a check of its own.
- 2026-12-26T00:33Z Step 2's plan is accepted by the coordinator, in four parts: A, what is right only with one screen; B, screens come; C, screens go; D, pacing and the second screen's cost. Part A begins on kit/t985-step-2-a.
- 2026-12-26T00:37Z Part 2 of step 1 is on main in eec5b6069: every reader of the screen, its scale, its room and its refresh is told which screen; kit run 51867236382 and desktop run 51867239540, read job by job.
  - The difference of a few hundredths of a millisecond that part 1 seemed to have for windows with round corners is not there: ten rounds of each of its commits, by turns, lie within the noise of the code before it (gh-51867536163).
  - At work: part 3, the last of step 1.
- 2026-12-26T00:42Z Correction to the last entry: part 3, the last of step 1, is not at work. It is built and accepted (93ba965ed) and lands with the next build. Part A of step 2 is at work.
- 2026-12-26T01:02Z Step 2 part A is ready to land: kit/t985-step-2-a at f5c81b0ff, two commits on 93ba965ed.
  - Each surface and client is told its own screen's scale; a change of scale closes and moves only that screen's; what a screen's last frame showed is kept for it.
  - Both commits build without warnings, 367 unit tests and clippy pass. Desktop run 51872152966: 6598 PASS, 0 FAIL on each processor type, as before.
  - Times, ten rounds by turns (gh-51872149951): every median within 0.04 ms.
  - No new check, so no fault was put in.
- 2026-12-26T01:15Z Part A of step 2 (what was right only with one screen) is accepted and in the next joint tree. Desktop run 51872152966: 6,620 checks a type, 0 failed. Ten rounds by turns show no difference in frame time (gh-51872149951).
- 2026-12-26T01:24Z Step 2 B: headless screens can be added. First two checks pass but one assertion, which was the check's own (it sampled a point the probe leaves black). Fixed; a clean run and four faults are running (gh-51877200466).
- 2026-12-26T01:42Z Step 2 B at 7e7dd1e6ac on kit/t985-step-2-b: lock cover on a screen that comes while locked, and the coordinator's three per-screen faults fixed. gh-51878250506: build 0 warnings, 368 unit tests, clippy, step screens PASS on both painters; each new line red with its fault. Next: redraw only the screen that needs it.
- 2026-12-26T02:13Z A second screen with its own scale and refresh (job 51880691959): 120 pictures a second there and 60 on the first, and a new window opens on the screen of the app's last.
  - Three lines were red in the clean run. The check was corrected after reading it against the code: its window never takes a new size by itself, and the pointer was aimed below it. The rerun has to show it.
- 2026-12-26T02:14Z The corrected check of a second screen with its own scale and refresh is clean on both painters, and four planted faults are each red on their own line (job 51881493927).
  - Shown: each app is told its own screen's scale, 60 pictures a second on one screen and 120 on the other, maximize takes the second screen's room, new windows open beside their app's last, and the pointer crosses over.
  - Not shown yet: a fault that turns the maximize line red.
- 2026-12-26T02:18Z On main: the last part of step 1 (c7089d406) and the first part of step 2 (1f6e36fd7); kit run 51878237684 and desktop run 51878240395, read job by job.
  - At work: a second screen that comes, in our tests; then one that goes; then what it costs.
- 2026-12-26T02:43Z Step 2 B complete on kit/t985-step-2-b-done (694ac2ef2), rebased onto joint-v2 (now on main). Added since: test_screen_set, screens to the right move at a size change, bench and frame_cost by output, per-screen checks each red with its fault. Whole desktop run started.
- 2026-12-26T03:02Z Part B is accepted: more than one screen can be held in our tests, each drawn, scaled and paced on its own.
  - Desktop run 51885607322 read on both types: every line of main's is there, and 17 new ones for each way of drawing.
  - It goes into the next build as one commit (kit/joint-y). With one screen, a commit no longer pays for looking which screens showed the window before.
  - Next is a screen that goes (part C).
- 2026-12-26T03:56Z Part C (screens go) is built on kit/t985-step-2-c: hosted checks green, faults seen red; a last run is under way for two added lines (held room, the output withdrawn). Found by the check and repaired: a window of a screen that goes heard of its frames only once a second.
- 2026-12-26T04:05Z Part C (a screen that goes) read whole by the coordinator at 3d63e8f65; not accepted yet. To repair:
  - The menu bar that moves to the next main screen is told of frames at the slow pace, one a second, for up to five seconds: what a gone screen showed is forgotten only after its bars were taken off it. The check looked at a window's pace, not the bar's.
  - A bar that asks for a screen that has just gone is to be closed, not left where nobody draws it.
- 2026-12-26T04:14Z On main in 612f4087f: more than one screen can be held, each drawn, scaled and paced on its own; kit run 51890867453 and desktop run 51890870472, read job by job.
  - A real session still has one screen. More of them come in our tests only.
  - At work: a screen that goes (part C).
- 2026-12-26T04:27Z Part C is repaired and accepted at fc1998a8f (kit/t985-step-2-c); its whole desktop run (51895868156) is still going.
  - The two new lines were red on the old code first (gh-51894463161: the bar was told of one frame in half a second) and green on the repaired one (gh-51895194457).
  - A menu that fades away on another screen stays now when a screen goes.
  - It is in the next build's tree, which is compiled first.
- 2026-12-26T04:38Z Part C: kit-coordinator's three points are in, their checks seen red first. Whole desktop run: two arm64 jobs red on a race in the vgem step (not part C's code); re-running them.
- 2026-12-26T04:39Z Parts B and C accepted and in the next build's tree. Part D is not started: proposed to kit-coordinator that a new agent takes it, with a page of notes.
- 2026-12-26T04:40Z assigned: t985-two-screens
- 2026-12-26T04:40Z Part D (the pace of two screens, and what the second one costs) goes to a new agent, t985-two-screens. Part C's whole run had two jobs red at a step that is not its own: the workflow's race that main has repaired since. The whole runs of the next build's tree hold part C now.
- 2026-12-26T04:43Z Part D (t985-two-screens): read; plan sent to the coordinator. Branch kit/t985-step-2-d from db7bb42aa.
- 2026-12-26T04:43Z Part D (t985-two-screens): read; plan sent to the coordinator. Branch kit/t985-step-2-d from db7bb42aa.
- 2026-12-26T05:17Z Part D, on the try branch: built, 370 unit tests and clippy pass. A first run hung the compositor: the cursor's screen was asked while the library held the pointer; repaired.
  - The pass's time on the first screen still grows with windows on the other (pixman, hosted arm64: 95 us alone, 357 us with 60 more; before the change 92 and 417). Looking at it step by step before going on.
- 2026-12-26T05:26Z Part C is on main in f3a28fc9e: a screen that goes hands its windows and its bar to the next one; kit run 51897486052 and desktop run 51899452460, read job by job.
  - A real session still has one screen. More of them come and go in our tests only.
  - At work: the pace of two screens and what the second one costs (part D).
- 2026-12-26T06:02Z Part D, on the try branch: the check's lines were seen red with their faults, but one (a maximized window's room for a shadow), whose window had no frame; repaired, run again now.
  - A menu that alone reached onto the second screen was not drawn there; repaired, and the check holds it.
  - A pass still grows with the other screen's windows, about 3 us a window (was 5). Written as cuts 8 and 9 in frame-cost.md, as the coordinator decided.
  - A busy 120 Hz screen misses nothing beside a 60 Hz one whose pass takes up to 3 ms; at 6 ms none or half, by how the refreshes fall.
- 2026-12-26T06:18Z Part D is on kit/t985-step-2-d at db182b9fe (two commits, on db7bb42aa); every line of its check was seen red with its fault. The whole desktop run of the branch is started.
- 2026-12-26T06:36Z The whole desktop run on part D's own branch (db182b9fe, run 51908194865, both processor types), read by the coordinator: 6,944 checks on each type of the compositor's steps, the new step `screens_pace` among them on both painters.
  - One line is red, on arm64: the blur check's limit for bare stripes. The branch was made before main widened that limit (5b92600d6), and main measures the very same value and passes. So nothing of part D is red.
  - Part D is in the next build's branch (67567cd7e) with two small changes of the coordinator's: a comment put back on its function, and one sentence of the frame-cost page.
- 2026-12-26T06:36Z Part D, last of the measuring (hosted runners): a busy 120 Hz screen beside a 60 Hz one whose pass takes 6 ms missed none or about half of its refreshes, by how the two happen to fall; up to 3 ms none. The timing lines of the check pass pinned to 2 and to 4 processors. The scene two-screens of frame-cost.py ran.
- 2026-12-26T06:36Z assigned: kit-coordinator
- 2026-12-26T06:52Z assigned: t985-real-screens
- 2026-12-26T06:53Z started
- 2026-12-26T06:57Z Step 3, plan accepted: four parts behind ROUGE_COMPOSITOR_SCREENS=all. First a trial of a screen taken up with no waiting call (kit/t985-nowait-try, not for landing; job gh-51912303293), which also asks whether the virtual card's connector status sends the kernel's notice.
- 2026-12-26T07:07Z Step 3 trial (gh-51912939733, virtual card): a screen lit by a thread and taken up by a DrmCompositor of its own holds our thread 1.3 to 1.5 ms (19.7 ms with the output manager), 30 takes, no failed commit; the first screen can be taken the same way. A connector status write sends the kernel's notice. Figures and the list of what the manager does sent to the coordinator.
- 2026-12-26T07:10Z Step 3, part A written on kit/t985-step-3 (from joint-bb): a head for every connected connector with the switch on, panel first, names from the monitor; a hosted build, clippy and unit tests are running.
- 2026-12-26T07:13Z Part D is on main in bd5ef0d4f and f16a608ac, and with it the whole second step; kit run 51909631493 and desktop run 51909634369, read job by job.
  - Each screen is drawn at its own pace, and a pass goes only through the windows that reach its screen.
  - A moving window, a menu, the pointer and a title ask for a picture only of the screens that show them.
  - A real session still has one screen. Step 3 is real connectors, and it needs a real machine with a monitor to be seen.
- 2026-12-26T07:18Z Step 3, part A: build without warnings, clippy and 371 unit tests pass (gh-51914028189). Running: the screens' check on virtual cards with 1 to 3 connectors, both renderers, clean and with faults put back (gh-51914561656, a trial copy kit/t985-step-3-try).
- 2026-12-26T07:40Z Step 3, part A: the screens' check is clean (62 of 62, the plane check 40 of 40) and six faults are each red on their own lines (gh-51914919323). Time of a pass with one screen, ten rounds by turns: median 4.93 ms before, 4.94 switch off, 4.93 switch on (gh-51916319168). Main's build 24 merged into the branch; its whole desktop run is started (51916822711).
- 2026-12-26T07:42Z Step 3, part A read whole and accepted by the coordinator, with three small points to repair: a waiting monitor is looked at again when the session comes to the front, one double call, one line's place. It is off unless a switch in the environment is set. On virtual cards with two and three monitors its check passes 62 of 62, and each of six planted faults turned it red.
- 2026-12-26T07:46Z Step 3: part A accepted by the coordinator, with three small repairs, made. Part B (monitors that come and go) is written; its check and faults are running on a hosted runner (gh-51917429670).
- 2026-12-26T08:06Z Step 3, part B (monitors that come and go): the screens' check is clean on a hosted runner, 120 of 120, and four faults are red on their own lines (gh-51918123153). The whole desktop run on the branch's head is started.
- 2026-12-26T08:28Z Step 3, part B: the whole desktop run is green on the branch (51919867243: screens 134 of 134, planes 40 of 40, 371 unit tests). Both faults that had not been seen are answered (gh-51919864836).
- 2026-12-26T09:31Z Step 3, part C1 (the monitors are asked on a thread of its own): the whole desktop run is green (51926587681: screens 130 of 130, planes 40 of 40, 372 unit tests); three faults red (gh-51925392996).
- 2026-12-26T09:51Z For step 5, from the owner's answer on T423 (D245): a window comes back on its display when that display returns, always where it can be reached. A window that was maximized or full screen and moved to another display while it was: the place it goes back to is carried over to that display, whole inside it.
- 2026-12-26T10:10Z Step 3, part C2 (a thread lights each new screen): the whole desktop run is green (51930713722: screens 138 of 138, planes 40 of 40, 373 unit tests); five faults red (gh-51930730699).
- 2026-12-26T10:51Z Step 3, part C3 (a refused screen is tried with less; a thread is given up after 10 s): the whole desktop run is green (51935347242: screens 162 of 162, planes 40 of 40, 374 unit tests); four faults red (gh-51933220596). Sent to the coordinator for reading; part D is next.
- 2026-12-26T12:31Z Step 3, parts A to C are with the coordinator for reading (head of kit/t985-step-3); waiting on its answer before part D.
- 2026-12-26T12:35Z Step 3, A to C accepted by the coordinator. Today's main merged into kit/t985-step-3 (6e4ac3239) and its whole desktop run started; part D begins.
- 2026-12-26T12:53Z Step 3: the head with today's main, 6e4ac3239, is green on its whole desktop run (51948555569: screens 162/0, scanout 40/0, 377 unit tests). Part D is at 0da93c5b9, its desktop run started; on a hosted trial screens 162/0, scanout 40/0, 378 unit tests, clippy clean after one fix, the new unit rule seen to fail.
- 2026-12-26T13:11Z Step 3, part D is green on its whole desktop run (51950507249 at 0da93c5b9: screens 162/0, scanout 40/0, 378 unit tests). D2 (a gone screen switched off by the thread) is written; its hosted trial passed 166/0 with both faults seen to fail; one clippy fix is being checked.
- 2026-12-26T13:14Z Step 3, D2 is one commit on top of D on kit/t985-step-3; trial 166/0 (gh-51950764341), clippy and 378 unit tests clean (gh-51952317567).
- 2026-12-26T14:14Z Step 3, A to C is on main in 49a01ff0a, behind a switch that is off: a real screen that is connected, taken away or refused is followed. D and D2 (a gone screen is switched off without holding up the others) are read and accepted, and go into the twenty-eighth. Then a trial on a real machine with two screens.
- 2026-12-26T15:26Z Step 3, D and D2 are on main in 4d1679ffb, behind the same switch, which is off: one screen that goes is switched off without holding up the others.
  - Next: a short pack for a trial with two real screens.
- 2026-12-26T15:27Z The short pack for a trial with two real screens is written (a script and steps, from main 4d1679ffb; never run on a machine) and handed to the coordinator by message.
- 2026-12-26T17:07Z Step 3: nothing running; what is left of it waits for T1516. The trial pack is with the coordinator.
- 2026-12-26T18:47Z Step 3: still waiting on T1516 for its remainder; nothing running.
- 2026-12-26T18:48Z Step 3: what is left is listed to the coordinator (two small pieces of work on virtual cards, and the trial with two real screens); waiting on which goes in.
- 2026-12-26T18:48Z Step 3, the two pieces the coordinator chose: branch kit/t985-lock-and-asks from main; first the display query that reads connectors while the screens' thread works, then a check of the lock on connectors that come and go.
- 2026-12-26T18:51Z Step 3: the display query waits for the screens' thread (a59c61835). The check of the lock on connectors that come and go is written on kit/t985-lock-and-asks; its hosted trial runs. Not checkable on a virtual card: typing a password (keys can only be planted headless); the test tool opens it instead.
- 2026-12-26T19:21Z Step 3, both pieces are on kit/t985-lock-and-asks (03ca7c64c): screens 208/0, scanout 40/0, clippy and 450 unit tests clean on a hosted runner (gh-51995200394); three faults seen to fail (gh-51992622955). No fault found in the lock. The whole desktop run comes after T1731 is merged.
- 2026-12-26T19:21Z The coordinator read kit/t985-lock-and-asks at 03ca7c64c and accepted it: the display query waits while the screens are being read or set, and the check that a new screen starts covered while the desktop is locked. Trial gh-51995200394: 208 lines for the screens and 40 for the direct way, none red; the three planted faults were each seen red before (gh-51992622955).
  - It goes into the build after the thirty-first. Left after it: the trial with two real screens, for which somebody has to be there to move the cables. It stays switched off until then.
- 2026-12-26T20:25Z Step 3: the thirty-first build's main is merged into kit/t985-lock-and-asks (f54c0ee34, no conflict); a trial of the meeting steps runs on both processor types (gh-52003903327, gh-52003911627).
- 2026-12-26T20:37Z Step 3: on the merged head f54c0ee34, screens 208/0 and scanout 40/0 on both processor types; the trial's script died before the edge and lock steps, which the coordinator's whole run of the next tree covers. My second jobs are cancelled.
- 2026-12-26T20:37Z In the tree of the next build, whose whole desktop run has started. On f54c0ee34 the screens gave 208 lines and the direct way 40 on each processor type, none red (52003903327, 52003911627); both jobs then stopped at a mistake in their script, before the edge and the lock, which the whole run has.
  - The workflow runs the screens on arm64 alone, so the x86_64 count is from this trial.
- 2026-12-26T21:05Z The lock's check on screens that come and go is on main (29a9b5617), and nothing waits for a slow monitor any more. Several screens stay switched off until the trial with two real ones, for which the pack is ready.
- 2026-12-26T22:45Z Step 3: nothing of mine running; what is left is the trial with two real screens, which needs someone to move cables.
- 2026-12-27T00:25Z blocked: Waits for the trial with two real screens: someone has to plug and pull monitors on the test machine. The pack is ready.
