---
id: T858
title: Windows: one that stays while work is under way, and a question before the app quits
status: in-progress
owner: t486-app-lifetime
area: kit
created: 2026-12-23
updated: 2026-12-28T01:38Z
blocked: T2200: at a sign-out, a restart or a shutdown today nobody is asked. The system menu closes the windows first, as the red button does, and names an app that does not answer; it is with the owner.
---

## Goal

An app with work under way stays visible until the work is done or stopped, and says so before it quits.

The owner on Files' transfers (T799, 2026-12-23): "We will not kill the Files app on last window close, it's a special app. So it keeps on running. But we need the transfers to be visible somehwhere. So I think if the user collapsed the transfer into the standard window, and the last window gets closed, it restored the dedicated, unclosable transfer window."

What the framework owes an app:

- A window that cannot be closed while the app says so. Its close control shows it, and closing from outside (the title bar, the dock, a key) does the same as the control.
- A request to quit that the app hears before anything is torn down. It can finish first, stop safely, or ask the person.
- The same question before the person signs out, restarts or shuts down. The session asks, and names the app and its work. The base ends every app with SIGTERM today and asks nothing; its side is a task of the OS area.

An app can never hold the person: force quitting always works, and signing out can always go on.

It needs no second window at once (T820): the transfer window opens as the last browser window closes, which an app can do today.

## Done when

- [x] The interface is agreed with the apps coordinator (Files) and the OS coordinator (the session's end) before any code
- [x] A window that cannot be closed looks and behaves so on Linux and on a Mac; it can again as soon as the app says so
- [ ] The app is asked before it quits, on every way out but a forced one, and an app that does not answer in time is named to the person
- [x] The checks see each way to close and to quit, and each is seen to fail once

## Log

- 2026-12-23T14:50Z started
- 2026-12-23T14:50Z Begun, on the interface only: a short proposal for the apps coordinator (Files) and the OS coordinator, before any code.
- 2026-12-23T14:55Z The interface is proposed, nothing built: kit/docs/proposals/work-under-way.md on kit/t858-work-under-way, cc6f4581e.
  - An app says that its window cannot be closed, and that it has unfinished work; a quit then asks the app first, and the same word reaches the login service's list.
  - Sent to the apps coordinator and the OS coordinator, five points each. Code waits for their agreement.
- 2026-12-23T14:57Z The apps coordinator agrees to the interface, with one correction: closing the last browser window must leave no moment without a window on screen.
  - The rest as proposed: one value for the whole queue; 200 ms at the session's end is enough; the transfer window refuses both close and minimize; Files has no Quit in its menus; the text names no file, folder or disk.
  - The kit coordinator has cleared steps 1 and 2 without waiting for the OS side. Begun: step 1, a window that cannot be closed or minimized.
- 2026-12-23T15:09Z Step 1 is written and pushed (82a92531a), its first hosted run started with macOS.
  - The refusal is in the app's process, before the app is told anything. A Mac's two buttons are set by a call of our own, no renderer patch.
  - An app that is stuck cannot hold its window: a refused close asks it whether it is there, and past the busy limit the next close closes it.
- 2026-12-23T15:16Z Step 2 is written on a branch of its own (kit/t858-quit-question), not yet compiled; it goes to a run when step 1's has passed.
  - The handover, as the apps asked: no window is gone between the browser and the transfers, with one window an app and nothing new to call.
  - While work is set, the close of the last window is held: onClose is called and the window stays on screen, at most half a second.
  - If the app's commit renders another <Window>, its content is drawn in that same window. If it renders none, the window goes then.
- 2026-12-23T15:22Z On the hosted Mac, step 1 passed with real presses: close and minimize are off and do nothing, zoom works, and once the app says so close ends it. Its behaviour parts on Linux are still running.
  - Step 2 is pushed on kit/t858-quit-question, with main merged, and its first run is started with macOS.
- 2026-12-23T15:25Z The job that takes each rule of steps 1 and 2 out, to see its check fail, is written: eight in the backend, five in JavaScript. It waits for room on the build machine (14 GB free, a run needs 15).
  - Both hosted runs are still going: step 1's Linux behaviour parts, step 2's build.
- 2026-12-23T15:30Z Step 1's run has one failure so far: assistive.tree.controls, the stored accessibility tree of the test page.
  - The whole difference is the second window frame that this change adds to that page. A screen reader is given its Close and Minimize as not enabled, with no action, which is what is wanted.
  - The stored tree is brought up to date from what the run read, committed and not pushed: the run is still going. Step 2's run will show the same failure.
  - The next run compares the whole tree again.
- 2026-12-23T15:37Z Step 1's first run has ended, with five failed checks and one cause that is ours.
  - Three in lifetime (stays, stays.plain, stays.stuck): the window stayed and the app was not told, as wanted, but the line that says a close was refused was not valid JSON, so the check did not see it. Fixed in the backend. What follows the refusal (freed, then closed) has not run yet.
  - One in Tasks: its check names every field of the window's report, and there are three new ones.
  - One in the accessibility tree, as logged before.
  - Passed: the drawn frame's disabled controls, an app whose thread has ended, and all other parts.
  - All repaired, main merged, and a new run is started with x86_64 and macOS. Step 2's branch has the same repairs, not pushed while its run goes on.
- 2026-12-23T15:38Z Step 2 compiles on arm64 and macOS, and its macOS job has passed. Its Linux parts are running.
- 2026-12-23T15:44Z The job that takes the rules out will run as five hosted jobs side by side (T886), in place of one on the build machine. They start when step 2's run has ended, since the branch needs main's new workflow file first.
- 2026-12-23T15:53Z Step 2's first run has ended. Its ten checks on Linux all passed the first time:
  - Quit with work asks once a Quit and the app goes on, with a window or without. With no work it ends at once. A stop signal does not ask.
  - The close of an app's only window asks too, and the window stays.
  - An app that is stuck ends at the next close, 2.7 s after it stopped answering.
  - The handover: the window on screen is the same one the whole time, with the transfers in it. With no other window, or no answer, it goes.
  - Its only failures are the five of step 1's first run, repaired since. The repairs and main are pushed, a new run is started with x86_64 and macOS, and the rules are taken out in five hosted jobs.
- 2026-12-23T15:54Z Step 3, a change proposed to the kit coordinator: our compositor only draws close and minimize disabled, and still sends the close, which the app refuses.
  - If the compositor kept the press to itself, an app that hangs with a window that has to stay would never be found stuck, and its window could not be closed at all.
- 2026-12-23T15:59Z Steps 1 and 2: with nothing taken out all 14 checks on Linux pass, those of step 1 whole for the first time (refused, then freed, then closed).
  - Rules taken out, on hosted jobs:
  - Five in JavaScript: each fails its own check.
  - Seen to fail in the backend: a close that has to be refused, the word of a stuck app and of one whose thread has ended, the 2 s, the half second, a refused close as something to answer.
  - A plain app's close that does not ask: the script stopped there, the app being gone, and gave no verdict of that name. The checks now go on in that case (on step 3's branch).
  - Two are repeated alone, since their script stopped before them: Quit that does not ask, and a close that is not held.
- 2026-12-23T15:59Z Step 3 is written on kit/t858-compositor and is being compiled for the first time. The kit coordinator agreed to the change: the compositor only draws the buttons disabled.
  - It is version 3 of rouge_window_shape_v1, on top of version 2 (T812), whose branch is merged in.
  - A window with the compositor's own frame is covered too. Such an app makes its shape object only once it says that a button does nothing, so that no start is slower for it.
- 2026-12-23T16:06Z The two repeated breaks: without the hold, the window on screen goes and another opens in its place, and the handover check fails. Without the question, Quit ends the app and the script stops there. So every rule of steps 1 and 2 taken out has been caught.
  - Step 3 did not compile the first time: a set of bits in the protocol needs a crate that neither side has. It is a plain sum now. Its kit run and the compositor's own run are started.
  - The order of landing is settled with the kit coordinator: kit/corners-and-dark first, then steps 1 and 2 with the merge that is already made.
- 2026-12-23T16:20Z The landing with T812 is on main, so steps 1 and 2 come over: main is merged into kit/t858-quit-question (a2b2787eb, not pushed yet: that branch's run at 130f5162e is still on its x86_64 part).
  - The nine conflicts resolve as they did in the merge tried before, line for line.
  - Step 3 (the compositor draws the two buttons disabled), at 9fc7e24c6: the compositor's own run passed whole, its new checks on both painters. The kit run has built and is at its tests.
  - Two hosted jobs now take out each rule of step 3 in turn, to see its check fail.
- 2026-12-23T16:24Z Step 4 is written: while an app has work under way, the framework keeps its line in the login service's list (Linux).
  - Kind shutdown, mode block-weak, with the app's id and its summary; a new summary replaces the line within a second, with no moment without one.
  - The line goes with the work, with the app when it ends or crashes, and when the app's JavaScript thread ends. A sandboxed app has none (T341).
  - Its checks run against a stand-in for the login service; the real one is the image's check (T859).
  - Branch kit/t858-session-line, d33291277. It holds steps 1 and 2 and today's main, not step 3, so its one full run (arm64, x86_64, macOS), started now, reads all that is meant to land first.
- 2026-12-23T16:25Z Step 1's second run (2adcc2ccb) has passed whole: arm64, x86_64 and macOS, all 14 minutes-long parts. The five failures of the first run are gone.
- 2026-12-23T16:25Z checked: The interface is agreed with the apps coordinator (Files) and the OS coordinator (the session's end) before any code
- 2026-12-23T16:28Z Step 3, the compositor's six rules taken out one at a time in a hosted job: each fails the check meant for it, and with nothing taken out all 34 pass.
  - Taken out: the drawn look; live while the app does not answer; the same in the compositor's own frame; a press still sent to the app; an unknown button refused; nothing before the commit.
  - The framework's five are in a second job, still running.
- 2026-12-23T16:34Z Step 3, the framework's rules: the job that takes them out showed a fault of the check instead. Its two cases with a hidden title bar stopped, with nothing taken out too, because the test app says no place for the window's buttons.
  - The app has that place now, and the check says what it saw instead of stopping. The kit run at 9fc7e24c6 will fail there for the same reason; the job is run again on the next head.
- 2026-12-23T16:45Z GitHub's shared budget of calls is spent, so the runs' state is not known for a few minutes. The runs themselves go on.
  - Before that: step 3's kit run at 9fc7e24c6 failed only by the check's own fault logged above; the repaired head 98be15778 is pushed, and its kit run (x86_64 and macOS too) and its compositor run are started.
  - The apps coordinator found, with a host made to fail, that a summary whose telling fails once is not told again. It cannot happen with the real host. The order is turned round all the same, with a unit case (a7c3b2a70, not run yet).
- 2026-12-23T16:55Z Step 4, the login service's line: with nothing taken out its seven checks pass (d33291277, a hosted job). Each rule taken out fails the check meant for it:
  - more than one line a second; the old line let go before the new one is there;
  - the end of the work not told; the end of the app's thread not told;
  - a refusal said each time; no second try after a refusal; a sandboxed app that asks.
  - Main (T714, T625, tonight's batch) is merged into the candidate, a327c7cc1, not pushed until its run ends: one arm64 part is left, macOS and the others have passed.
  - Not seen by a run yet: the last two commits (the order of telling and remembering; a refused summary leaves the line there was).
- 2026-12-23T17:06Z Step 3, a fault found in the framework, not in the check: in a window with the compositor's own frame, the compositor was never told that a button is off.
  - The call after each drawn frame, which does the telling, was only there for a window that draws its own title bar. It is there for every window on Linux now; for the others it returns at once.
  - With the app's own title bar both cases pass, and three rules taken out fail their checks (told once and never taken back; a stuck app that keeps its word; the first telling).
  - Pushed with main merged; both its runs are started again.
  - A trial branch with the Mac's two rules taken out is on a hosted Mac now (kit/t858-mac-faults, never to land).
- 2026-12-23T17:08Z The head that is in the landing tree (a327c7cc1) is read in a hosted job: lifetime 58 passed, launches 191, react 121, commands 39, the core's tests and the types, none failed. The two late commits are covered.
  - Not judged there: the part under our compositor, as that job has none. The landing tree's own run has it.
  - Step 3 has the landing tree merged (d53202e55); both its runs are going.
- 2026-12-23T17:08Z The Mac's two rules taken out, on a hosted Mac: all three of its checks fail, as they should.
  - The buttons never set: they stay live, and a press on minimize takes the window off the screen.
  - A Quit that does not ask: the app ends with its work under way.
  - So every rule of steps 1, 2 and 4 has now been seen to fail its check. The trial's run is stopped; its branch, kit/t858-mac-faults, never lands and may be deleted.
- 2026-12-23T17:19Z Step 3 with the landing tree merged:
  - The compositor's own run passed whole (d53202e55), with its new neighbours: the toolkits, the glides, the popups that fade out, the screen kept awake.
  - The framework's run did not compile: the landing tree itself lacked a field in two places. It is repaired there; merged, pushed (eb9938dc3), and the run is started again.
- 2026-12-23T17:25Z Steps 1, 2 and 4: the full run has passed on arm64, x86_64 and the Mac (at d33291277, before main was merged; the hosted job covers what came after).
  - Step 3: the job that takes its rules out, one at a time, is going on the merged head. The two cases in the compositor's own frame can be judged now.
- 2026-12-23T17:42Z Step 3 on the merged head, its rules taken out one at a time in a hosted job. As it is, 6 of 6 pass. Each rule taken out fails the check meant for it:
  - a window in the compositor's frame told nothing, told without the buttons, or without the call after each frame: the two framed cases;
  - told once and never taken back: all four;
  - no frame asked for when the word changes: the case with the app's own title bar;
  - a stuck app that keeps its word: the two stuck cases.
  - The kit run has one red line so far, not of this change: a check of another task sits in a shard that has no compositor. The landing tree has it too; told to the coordinator with the repair.
- 2026-12-23T17:49Z Step 3 is with the coordinator for its two outside readings (kit/t858-compositor, eb9938dc3).
  - On arm64 and the Mac everything of it passed, the part under our compositor included. The one red line is the other task's check, which sits in the wrong shard.
  - Not seen yet: x86_64, which does not start while an arm64 check is red. It comes with the run after the readings.
- 2026-12-23T18:02Z The first outside reading of step 3 is in: six findings, all to be handled, as the coordinator ruled.
  - Real: the first word that a button is off is lost if it comes while the window is drawn busy.
  - Real, and in every app today: an answer that comes just as the framework decides that the app is stuck leaves the window drawn busy. A commit of its own.
  - A window in the compositor's frame is told after its frame, not with it.
  - Three smaller ones: a new app thread's word, a window that opens after one whose shape could not be told, and what is kept as told for an older compositor.
  - Each gets its check first, seen to fail, then the repair. Main, with steps 1, 2 and 4 on it, is merged.
- 2026-12-23T18:08Z Landed on main in 171946f81's train. What the open items name is left.
- 2026-12-23T18:24Z Both outside readings of step 3 are handled, in code; the full run and the job that takes each repair out are going (c9fa47edb).
  - Seven repairs in the framework, each with a check that forces its order. Two of them are commits of their own, as they are of every app today: an answer that comes as the wait is judged too long, and a pong that answers some events (it begins the wait anew for the others; docs/threads.md says so).
  - The second reading's own finding: a window that turned busy and back around one frame could keep a live button for good. A change of busy now asks for a frame that is drawn even with nothing changed.
  - The compositor's run passed, with two checks more: the button's look after the client answers again, and a window that goes from the compositor's frame to its own title bar with the shape still there (the page says what it gets).
  - The first head of these did not compile (one line of mine); nothing was taken from it.
- 2026-12-23T18:46Z Step 3, rules taken out one at a time on a hosted runner, at c9fa47edb: as it is, 13 pass and none fail.
  - Six of the seven repairs are shown: with each one taken out its own check fails (the word read through the busy state, the wait not read again, told after the frame, given up for good, kept as told for an older compositor, a pong that leaves the wait).
  - One is NOT shown: with the frame asked for after busy came and went taken out, every check still passes. Read in the renderer at our pin: only its GPU painter may drop a frame whose picture did not change, in a resting window; the checks run on the software painter, which never does.
  - Next: the same check on the GPU painter, with and without the repair. If it still passes without it, the check goes and the repair is said to be a precaution.
- 2026-12-23T18:48Z Step 3 is on a new branch from tree D's base: kit/d-disabled-controls at ee140d03f, one signed commit. Its difference is the one both readers saw, but for one comment that lists the test hooks.
  - The full run on the old branch (c9fa47edb): all arm64 parts and macOS pass, behaviour-2 with the new checks among them. One red line, in the test of the tool that reads GitHub's runs, not of this task; because of it x86_64 did not run.
  - A hosted job now compiles the new branch and runs its own parts: types, the compositor's step shapes on both painters, lifetime, shape, and the unproven repair on the GPU painter.
- 2026-12-23T19:03Z Step 3 on tree D's base, hosted job gh-51410967772 at ee140d03f: it compiles; types and clippy clean; the compositor's step shapes passes on both painters, the six new checks with it; lifetime 91 pass, shape 61 pass, none fails.
  - The unproven repair: the check still passes without it, six times with the GPU painter asked for too. So the check and its hook are out (0beed95aa); the frame it was about stays, and its comment says that nothing shows the case.
  - The step shapes takes 12 and 13 s now, and the check's table says so.
  - A second job compiles 0beed95aa and runs lifetime again. It also reads the plain test of the hooks' names, whose result the first job did not print.
- 2026-12-23T19:15Z Step 3 is ready to land: kit/d-disabled-controls at 0beed95aa, two signed commits, for tree D.
  - Hosted job gh-51414066184 at that commit, arm64: types, the test of the hooks' names (3 of 3), the compositor and the framework compile, lifetime 90 pass and none fails.
  - The step shapes, shape and clippy passed one commit earlier; since then only test code, a comment and one number changed.
  - Not seen since the outside readings: x86_64. Tree D's own run shows it.
- 2026-12-23T19:21Z A correction: a workflow run cannot show step 3 on x86_64. Our compositor is built for arm64 only there, so its checks print UNJUDGED on x86_64.
  - A hosted x86_64 job at 0beed95aa builds the compositor itself and runs the step shapes, lifetime and shape.
- 2026-12-23T19:34Z On x86_64 all of step 3's checks pass (hosted job gh-51417653519). One other line is red there, seen once: lifetime.sway.memory, 61.4 MB of private memory for an app kept without a window; the bound is 48.
  - Main had 30.0 MB on x86_64 at ccb7327f2. So it came with tree D's base or with step 3, or it is rare. Next: the figure several times on both, on the same machine.
- 2026-12-23T19:49Z The memory line on x86_64 (hosted job gh-51420374047): 12 readings with step 3 and 12 without its Rust, on one machine, all between 29.9 and 30.0 MB. Neither step 3 nor tree D's base doubles it.
  - The single 61.4 MB is still open. Suspected: the check counted the native module's own file, linked seconds before and not yet written to the disk. A second job tests exactly that: gh-51423298938.
- 2026-12-23T20:00Z The 61.4 MB on x86_64 is explained: the check misread, the app did not grow (hosted job gh-51423298938).
  - The kernel counts a mapped file as private until it is on the disk, and the native module had been linked seconds before.
  - A new copy not yet on the disk reads 61.4 to 61.6 MB, six times of six, 32 MB of it the module's file. The same copy written to the disk first reads 29.9 to 30.1 MB, six of six.
  - Proposed to the coordinator: one line in the script that starts the checks, so that a check right after a build is not fooled.
- 2026-12-23T20:09Z Step 3 is on main in 4b1e0e6f8: the compositor draws a close or a minimize that cannot be used as such (rouge_window_shape_v1, version 3). Read by both outside readers. Next is the sign-out dialog (T933).
- 2026-12-23T20:09Z checked: A window that cannot be closed looks and behaves so on Linux and on a Mac; it can again as soon as the app says so
- 2026-12-23T20:09Z checked: The checks see each way to close and to quit, and each is seen to fail once
- 2026-12-23T20:09Z Step 3 is on main (tree D, 8297f3d5e), whole: every line of it is there.
  - Read in tree D's runs on arm64: lifetime 90 and shape 61 pass, none fails (kit 51420238207); the compositor's step shapes passes on both painters (desktop 51420244117). A kept app holds 31.1 MB.
  - Items 2 and 4 are ticked. Item 2: Linux by these runs, the Mac by the checks of steps 1 and 2. Item 4: each rule of steps 1 to 4 was taken out once and failed its check; one repair, the frame asked for after busy came and went, has no check and is a precaution.
  - Item 3 stays open for its second half: an app that does not answer is not yet named to the person (T662).
  - The x86_64 half of tree D's run is still going; it has no compositor, so of these it can only show lifetime on sway.
- 2026-12-28T01:38Z blocked: T2200: at a sign-out, a restart or a shutdown today nobody is asked. The system menu closes the windows first, as the red button does, and names an app that does not answer; it is with the owner.
