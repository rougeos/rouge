---
id: T662
title: Desktop: an app that is starting, or does not respond, shows in the dock and the menu bar
status: in-progress
owner: t486-app-lifetime
area: kit
created: 2026-12-23
updated: 2026-12-26T10:56Z
waiting: the owner
preview: canvas kit/t662-bar: Menu bar: an app that does not answer (try)
---

## Goal

The owner, 2026-12-23, answering T590 (nothing is shown until there is content): "You're right that we need a mechanism to show an app that hangs in the dock."

Since a window of ours opens only with its content, a start that hangs shows nothing at all. The dock and the menu bar must say that an app is starting, and then that it does not respond, with a way to end it (D63: as macOS does).

What exists: the launch knows when it was asked and when the first window came, and the app writes a line in the journal at 1 second. The compositor can ping a client.

## Thread

- 2026-12-23T23:31Z agent, iteration 1: An app that hangs, or never opens, now shows in the menu bar, until there is a dock. Three questions, each a switch above the screen, set to my pick.
  - 1. Should Force Quit ask first? My pick: only while the app still answers, since work may be lost. Or always, or never.
  - 2. A stuck window's own close button may be dead. Should a press on the window ask, Wait or Force Quit? My pick: yes. Or a press does nothing, and only the bar and later the dock can end the app.
  - 3. When an app quits by a fault, is a line in the menu bar enough? My pick: yes, until you open the app again or dismiss it. Or a notification as well.
  - To try: press Messages in the bar, the dark window, and Photos on the right. The switches at the top change what the two apps do.
  - You may also want to change two looks: "Not Answering" in words and not as a mark, and the item for an app with no window by the status icons and not after the menus.
  - An app counts as not answering after 3 seconds without an answer, and as taking long to open after 10 seconds without a window.
  - Your turn: 1, 2 and 3, and anything to change.
- 2026-12-23T23:31Z agent: This is a design to try over made-up apps: nothing of it is in the desktop yet.
- 2026-12-26T10:44Z owner: 1. We're going to need a better standard spinner design. Get the coordinator to put an agent on that.
  - 2. The message on click of a stuck app: yes.
  - 3. Not sure we need "not answering" in the menu bar. We can just gray out the menus or something (if we had some).
  - 4. The idea of having stuck apps in the menu bar is interesting. But I would only do it when not answering, and only the icons, not text. Also, when an app quit unexpectedly, that can be a standard notification in the notification center.
- 2026-12-26T10:44Z agent, state: Seen, all four. Drawing 3 and 4 now; the spinner goes to the coordinator
- 2026-12-26T10:47Z agent, iteration 2: Your four points, drawn, with the notifications you approved this morning.
  - 1. The spinner: passed to the coordinator, who is to put an agent on a new standard one. The one here is a stand-in.
  - 2. The message on a click stays as it was.
  - 3. No words in the bar: the name and the menus of an app in front that does not answer go gray. Today's real bar has no menus yet, so there only the name would.
  - 4. The bar shows an app's icon only while it does not answer. Its menu says which app it is and offers Force Quit. An app that quits unexpectedly is now a normal notification, and stays in the notification center.
  - One gap this leaves until there is a dock: an app that hangs before its first window shows nowhere, and only a restart of the session or a terminal ends it. I would accept that and leave it to the dock.
  - Your turn, two questions:
  - Should the app in front have its icon in the bar too? My pick: yes, so every stuck app is in one place. The switch at the top shows both.
  - When you force an app to quit that still answers, should it ask first? My pick: yes, since work may be lost. One that is stuck quits at once.
- 2026-12-26T10:49Z agent: The new standard spinner is now T1609, with an agent of its own. This round keeps today's until you have picked one there.

## Done when

- [ ] A short design: the states (starting, not responding, ended by a fault), who tells them, and what the person can do; the dock's design round shows them; an app of ours that hangs before its first window is visible within a few seconds and can be ended

## Log

- 2026-12-23T07:39Z To take into account, found while designing the file dialogs (T625): the compositor's own test for a hung app misses the common case for our apps.
  - Their drawing runs beside the app's code, so it still answers the compositor while the code is stuck. The framework knows, since it sees that the app has not answered an input; that has to reach the dock.
- 2026-12-23T23:11Z assigned: t486-app-lifetime
- 2026-12-23T23:12Z started
- 2026-12-23T23:18Z The design is written and waits for the kit coordinator's reading: kit/docs/proposals/app-states.md on kit/t662-app-states, c48633b1f. Nothing is built.
  - Four states: opening, taking long to open, not answering, quit unexpectedly. Force Quit is offered in each, and for every app.
  - The compositor's question reaches the app's code: the framework keeps the ping until that code has turned, instead of answering from the drawing thread.
  - Before its first window an app is never called hung, only 'taking long to open', after 10 s.
  - Three questions for the owner are at its end, each with a recommendation. Two things about units are for the base system to try on the image.
- 2026-12-23T23:19Z The design is written and accepted by the coordinator: kit/docs/proposals/app-states.md, on kit/t662-app-states, into the desktop's sixth joint tree.
  - Four states: opening, taking long to open (10 s), not answering (3 s), quit unexpectedly. None is said on an app's own word about another, and Force Quit is there in every state.
  - Three questions go to the owner with a design round of the menu bar's two places: whether Force Quit asks first, how a stuck window with a frame of its own is closed, and whether a mark is enough when an app quits by a fault.
  - Building starts with the framework: the question whether an app answers reaches the app's own code.
- 2026-12-23T23:20Z The kit coordinator accepted the design. Settled: 3 s and 10 s; the same 3 s for the question before a quit (T858); Files is started again at once after a Force Quit.
  - The page has four additions of theirs and is ready for main: 4dcfc5e86. T858's page is brought in line.
  - Next: T426's page, then step 1 here (the ping waits for the app's code).
- 2026-12-23T23:21Z The menu bar's design round for this page is started, on kit/t662-bar from main: the name of an app that does not answer, the item for an app with no window, and the page's three questions. Pictures go to the coordinator first.
- 2026-12-23T23:25Z Step 1 (the framework answers the compositor's ping when the app's code has turned) is started, on kit/t662-ping from the head of T820's step 2a.
  - Found while reading: once the ping is held, a stuck app of ours is marked by the compositor too, and it does not close a marked window. Today that close reaches the app's drawing thread and closes the window (T858). Alone, step 1 would take the close button away until Force Quit exists, and lay a second dark layer over ours.
  - So step 1 gets a small compositor half: a window says that it shows by itself that its app does not answer.
- 2026-12-23T23:30Z The design round's entry is drawn: "Menu bar: an app that does not answer (try)" on kit/t662-bar (eb11b30c1). The pictures are with the coordinator; it is not posted to the owner yet.
  - One desktop to press: the name of the app in front with Force Quit, one item for apps with no window, the question on the stuck window, and a switch for each of the page's three questions.
  - Two looks for the name and two places for the item are switches too.
  - Checked: the type check, and the pictures looked at. Nothing pressed yet.
- 2026-12-23T23:31Z preview: canvas kit/t662-bar: Menu bar: an app that does not answer (try)
- 2026-12-23T23:31Z The base system's two trials for step 3 are answered (OS coordinator, on the test PC with the image of 2026-12-23):
  - The manager tells how a unit ended before it removes it: an exit with its status, a crash as Result=core-dump. It tells only while somebody is subscribed, on a connection that stays open.
  - Of a Flatpak, the unit that ran it is read and never the scope, which says success after a crash and after a kill. A crash inside comes as status 139 (128 and the signal).
  - An app started by flatpak outside a unit of ours leaves only a scope: nothing is said of how it ended.
- 2026-12-23T23:37Z The other desktop entries are unchanged by the round's branch (eb11b30c1): 170 of 172 pictures are the same bytes as main's.
  - The other two are the launcher's, and differ only in the blinking text cursor of its search field. Two renders of main differ in the same 52 pixels.
- 2026-12-23T23:44Z Step 1 is on kit/t662-ping (bd05da157, no run started by the push). The module compiles with the proposed renderer patch. Two hosted jobs run now: the compositor's step stuck on both painters, and the framework's part answering, each also with the change taken out.
- 2026-12-23T23:52Z Step 1, the compositor's half (hosted job, arm64): built, 297 unit tests, the steps stuck, shapes and shape_review pass on both painters (227 checks).
  - With the word counting for nothing, 6 of the 8 new checks fail on each painter. The other two say what must not change, and still pass.
- 2026-12-24T00:10Z Step 1, the framework's half (hosted job, arm64, with the proposed renderer patch): the part answering passes, 9 checks in 28 s; lifetime and shape pass.
  - Seen to fail: with the ping answered by the drawing thread (7 of 9), with loading counted as hanging (loading), with the app's turns not counted (slow, and coming back), with the window's own mark not told (6 of 9).
  - Three checks of several-windows failed. They are the check's own faults, repaired since on kit/t820-several, which is merged in now.
  - Going at f43b764f1: a job on arm64 and one on x86_64, and the compositor's workflow.
- 2026-12-24T00:23Z The compositor's workflow is green at f43b764f1 (run 51470407670): all four parts, the touchpad and the portal. Two pages follow on the branch: app-states.md with step 1 built, the base system's two trials and the bar's item for an app with no window.
- 2026-12-24T00:24Z Step 1 on x86_64 (hosted job, at f43b764f1): the framework and the compositor built, the backend's own tests 53 of 53, and answering, lifetime, several-windows and shape pass, 218 checks, none fails.
- 2026-12-24T00:32Z Step 1 on arm64 (hosted job, at f43b764f1): the backend's own tests 53 of 53. answering, lifetime, several-windows, shape, closing, first-content, compositor-gone, held-bar and launches: 479 checks pass, none fails, 4 of launches are unjudged on that runner, as before. The busy group of the conformance suite passes.
  - The ninth check of answering was seen to fail too, with the ping lost in an app whose JavaScript is on the interface thread.
  - Going: the type check and the unit stage.
- 2026-12-24T00:48Z Step 1 is ready to be read. For landing it stands on the later steps of several windows (T820): kit/t662-on-later, 3a32b7977. The code is line for line what was checked on kit/t662-ping (5e41a4140); a job repeats the checks there (gh-51476436186).
  - The type check and the unit stage: one failure is not this step's, the structure of a test app of T820's, told to its agent. Four tests of Files need a built module, which that runner had not.
  - Not checked: the macOS build, and an app with no window, which no compositor asks before step 2.
- 2026-12-24T01:08Z Step 2 (the compositor) is begun, on kit/t662-apps, from step 1's head 3a32b7977. First the interface: the apps on the shell's feed, the words back, a launch's app from its token, the lateness rule. Then the code and its checks.
- 2026-12-24T01:11Z Step 1 read again on the head for landing, 3a32b7977 (gh-51476436186): builds, backend 57/57, stuck and shapes 159, parts 495 pass and 4 unjudged.
  - One fails, several.ours.signals.focus: T820's own check (a window that lies under the other is pressed), told to its agent.
- 2026-12-24T01:20Z Step 2 written on kit/t662-apps (2738717a1), first compile and checks in gh-51481454336.
  - The interface: a piece whose file says `apps = yes` has two lists in its state line, `apps` (id, windows, answers, opening since when and whether late) and `programs` (what is in no app's unit), and three words back: ask an app, ask all, end a program.
- 2026-12-24T01:29Z Step 1, the readers' remarks (both read the compositor's half, no fault found): on kit/t662-on-later 09b7aeb83, being checked in gh-51482757454.
  - A ping's timer is there before the ping is sent, so that a failed timer leaves nothing waiting.
  - A press on the close button that began under the window's own mark is sent, also if the mark goes before the button is let go; a check does just that.
  - The third needs nothing: every commit of a shown window asks for a pass already, and a pass with nothing new draws no frame, which a check holds (20 commits, no frame).
- 2026-12-24T01:32Z Step 2, first job (gh-51481454336 on 2738717a1): it builds; the new step `app_states` 44 of 48 pass on the two painters, and its ten neighbours 821 of 821 (stuck, activation, opening, launcher, kept_awake, connections and others).
  - The four that fail are the check's own: its client waited for a second first configure to show its window. Repaired, with the documents and step 1's repairs merged in: b028c2628, in gh-51483350826, which also puts five sets of faults in to see the checks fail.
- 2026-12-24T01:38Z Step 1, the readers' remarks: checked at 09b7aeb83 (gh-51482757454). The compositor's 299 unit tests pass, and stuck, window_frames and server_frames 169 of 169 on the two painters.
  - With the held button's memory of the mark taken out, the new check fails on both, and nothing else does.
- 2026-12-24T01:45Z Step 2 with faults put in (gh-51483350826 on b028c2628). As it is, 46 of 48 of the new step's checks pass, with stuck beside it; the two that fail are again the check's own: the word it used does not show a waiting window.
  - Each of the first four sets of faults is caught: a sandboxed app that names one, a token with no press, what hangs unseen, an app asked while it loads, our own lateness, no kill, a program always its unit's app, what goes not looked at. The fifth, a window that ends no launch, is not caught yet: the two checks that would see it are the ones that failed.
  - The unit tests had not compiled in either job, and my job body did not say so. Repaired, and it says so now: c5d91f518, in gh-51485313355.
- 2026-12-24T01:52Z Step 2: its check passes whole, 48 of 48 on the two painters in 24 s each, and every fault put in is caught now, a window that ends no launch among them (gh-51485313355 on c5d91f518).
  - The unit tests still did not compile there: older ones call a function that takes the process's descriptor now. Repaired at 646686930. The compositor's own workflow runs on it, with its lint and all its steps: 51486315528.
- 2026-12-24T02:06Z Step 2 (kit/t662-apps, 646686930): the compositor's own workflow is green and read (run 51486315528): 306 unit tests, 4,026 checks in the four parts, none failed and none unjudged; clippy, the portal and the touchpad with it. Now for both outside readers.
  - Step 3 is begun on kit/t662-system: a family of the system helper that follows the apps' units, tells how each start ended, and ends one by the id of its start. The base system's trial on the image said how the manager tells it all.
  - A new state from T1138, agreed: an app whose unit ended with no window ever and no other copy running "could not open", whatever its status.
- 2026-12-24T02:06Z A correction to the count above: run 51486315528 has 4,959 checks in its four parts, all 162 steps, none failed and none unjudged. The 4,026 I gave were three of the parts: I had read the touchpad's log in place of the fourth's. app_states passes on both painters (pixman is in the fourth).
- 2026-12-24T02:21Z Step 2, the coordinator's own remark (a sandboxed app's token could end another app's launch) is repaired at 2f0dba0cf and checked, hosted job gh-51489028352.
  - 306 unit tests pass; the steps app_states, stuck and activation pass on both painters, 445 checks, with the new one: an app in a sandbox ends no other's launch by naming it.
  - 30,000 changes of a title cost 30 to 40 ms of the compositor's processor time in all, and three lines worked out.
  - Not seen yet: the same check failing without the repair, and the cost before it. The job had no old sources; both go with the next one.
  - The first outside reader is done: twelve points, each with the coordinator's ruling. They are being repaired on top; the head is held until the second reader is in.
  - Step 3, the helper's family `units` compiled at its first try and passes 33 of its 34 checks (gh-51488807344); five faults put in are each caught.
  - The one that failed: when the bus goes, the helper stayed and tried again instead of ending. Repaired at b8fdafc36, which also has the package's part (`apps.runs`, `forceQuit`) and the documents. Being checked, gh-51490598286.
- 2026-12-24T02:26Z The page is on main in 479cdd2fe.
- 2026-12-24T02:28Z Step 2: the readers' remarks are written at b4f03daf0 on kit/t662-apps; its first compile and checks run now (gh-51491392350).
  - Step 3: startApp, openFileWith and openSettings name their app in the launch's token, on kit/t662-token-name (0864f3dda). It needs the renderer's proposed patch, so it lands with the pin that has it. First compile runs (gh-51491777989).
  - Not covered: openFile (the app is not known at the press) and launches from an ordinary window, which have no token today.
- 2026-12-24T02:33Z Step 3, the helper and the package (b8fdafc36, hosted job gh-51490598286, arm64): all pass.
  - The system helper's checks: 397 pass, 0 fail, the bus that goes away among them now. 119 unit tests. The package's own tests pass.
  - Two faults put in, each caught by one check: Force Quit without its watch, and the bus's last word taken for the manager's.
  - At rest: 2 threads, no wakeup in 10 s, 5.6 MB resident (2.4 MB of its own).
  - Step 4 is begun with what does not wait for the owner's answers: one hook that joins what the compositor and the service manager tell (useAppStates, kit/t662-hook, b36e16017). It is on no screen yet, and its first check runs (gh-51492520592).
- 2026-12-24T02:35Z Step 4's hook is checked (kit/t662-hook, b36e16017, hosted job gh-51492520592): the types, the lock file, and the tests of the new package, the feed's reader and the command line pass.
  - Eight faults put in, each caught.
  - Not checked yet: the hook in the desktop's real program, with the compositor. That comes with the bar's two places, which wait for the owner's answers.
  - The coordinator accepted both of my additions to step 2, and wants launches from ordinary windows as a task of their own; its text is sent.
- 2026-12-24T02:47Z Step 2, the readers' remarks, first compile (892d1b5b8, hosted job gh-51491936640): 310 unit tests pass, and the eight other steps pass on both painters.
  - The step app_states stopped early by a fault of its own, not the compositor's; repaired at bd4c89f04. It runs again now (gh-51494600475), on a head that has kit/joint-g0 merged in.
  - Seen to fail so far: the three unit faults, an old window that holds a launch, a window that goes alone, and a sandbox with no id told as a program.
- 2026-12-24T02:48Z Step 3, a launch that names its app: the module compiles with the renderer's proposed patch, and launches go on as before (hosted job gh-51491777989, arm64).
  - Whether the name arrives is not shown yet: both checks for it had a fault of their own. Repaired at c47f64c89 (kit/t662-token-name), and running again with kit/joint-g0 merged in (gh-51494732574).
- 2026-12-24T03:08Z Step 3: a launch by an app's id now names its app to the compositor (hosted job gh-51494732574, arm64, with the renderer's proposed patch and kit/joint-g0). With the naming taken out both checks fail.
  - One open failure in the same job, in several windows: a window that comes and goes leaves 126 kB, where 25 is allowed. Measured now on the joint tree alone and on step 1's branch (gh-51497660803, gh-51497673653).
- 2026-12-24T03:10Z Step 2 is with the kit coordinator to read: kit/t662-apps at 515b2922e, the readers' remarks done and kit/joint-g0 merged in.
  - Hosted job gh-51494600475 (arm64): 318 unit tests, six steps on both painters, 768 checks. One check failed on each painter by its own fault, a press on the wrong window; repaired since.
  - Each remark has a check that was seen to fail without its repair.
  - 30,000 changes of a title cost 20 to 30 ms of processor time, where they cost 150 to 170.
  - The whole desktop workflow runs on that head now, both painters (51497875418).
- 2026-12-24T03:14Z The memory that windows leave is not step 1's: the same check fails on the joint tree itself, on both architectures (the kit coordinator, #9264). T820's agent settles it; the two measurements that run here go to them. Step 1 counts as checked on everything else.
- 2026-12-24T03:16Z Step 1 adds nothing to what windows leave behind: the same picture with it as without (gh-51497673653 beside gh-51497660803, four runs of 130 windows each). It fills once by about window 50 to 70, and at most 4 kB a window comes after. The numbers are with T820's agent.
- 2026-12-24T03:23Z Step 2: the desktop workflow on 515b2922e (51497875418) stopped in one of its four parts by a lint in a unit test; the other three are green (3,781 checks). Repaired at fd5b31f7d, and the whole workflow runs again (51499954455).
- 2026-12-24T03:39Z Step 2: the whole desktop workflow is green on fd5b31f7d (51499954455, arm64, both painters): 5,183 checks, none failed, and 318 unit tests. x86_64 has not run it. It waits for the coordinator's reading.
- 2026-12-24T03:40Z Step 2 (kit/t662-apps fd5b31f7d) read whole and accepted by the coordinator; desktop run 51499954455 green on arm64, 5,183 checks. It lands with step 3, in the tree after the seventh.
- 2026-12-24T03:40Z Step 2 is read whole and accepted by the coordinator at fd5b31f7d.
  - Both open choices stand: a second launch keeps the first one's number, and a program only just started, with its press unconfirmed, names nobody.
  - It lands with step 3 and the token's name in the tree after the seventh. Once the seventh is on main, main is merged into kit/t662-apps once and settled there; that tree's run judges x86_64.
  - Step 2 is merged into the three branches on top (kit/t662-system 9adfe4908, kit/t662-token-name 0e20189f2, kit/t662-hook 200d5c850). Two hosted jobs check the last two: gh-51502348058 and gh-51502371544.
- 2026-12-24T03:53Z Steps 3 and 4 with step 2 merged in: both hosted jobs have passed their checks (arm64).
  - kit/t662-token-name at 0e20189f2, with both proposed renderer patches (gh-51502348058): the module compiles, 34 app tests, and 205 checks of launch-token and launches, none failed.
  - Four of launches are not judged: that machine gives a process no namespace of its own.
  - launch-token.app-opening passes now that it expects both apps to be told of. With the naming taken out it read none, on the head before (gh-51494732574).
  - kit/t662-hook at 200d5c850, which holds kit/t662-system (gh-51502371544): lock check, types, tests of five packages (372), and 397 checks of the system helper, none failed.
  - The job is marked failed: its last command was a search for failures that found none. Every check in it ended with 0.
  - Not run on these heads: Clippy (not in hosted jobs), the kit workflow, x86_64.
- 2026-12-24T05:05Z Step 1 is on main in 9fdd0c8db; kit run 51506102329 and desktop run 51506106486, read job by job (Linux on both processors, macOS). Steps 2 and 3 can merge main now and take their full run.
- 2026-12-24T05:05Z The seventh tree is on main, with step 1 (9fdd0c8db) and the renderer's pin that has the ping hook and the token's app id. main is merged into kit/t662-apps now and settled there.
- 2026-12-24T05:07Z main with the seventh tree is merged into kit/t662-apps (38eebb6b3) and carried up: kit/t662-system bc4a2f13c, kit/t662-token-name d74667b50, kit/t662-hook d9bac111c.
  - Weighed against step 1's head there was no conflict: main holds the joint tree as new commits, so a plain merge showed 38 that were none.
  - The proposed patch for the token is gone from the branch, since the renderer's pin has it.
  - gh-51514841664 compiles the compositor, kit and the helper with their tests. Then the full runs of kit and desktop start on kit/t662-token-name, both processors: that head holds steps 2 and 3 and the token's name.
- 2026-12-24T05:12Z gh-51514841664 passed: the compositor, kit and the helper compile with their tests on the merged head.
  - The full runs are started on kit/t662-token-name d74667b50, which holds steps 2 and 3 and the token's name: kit 51515584446 (arm64, x86_64, macOS), desktop 51515588983 (arm64, x86_64).
- 2026-12-24T05:20Z Step 3 (the helper's source of starts and ends, and Force Quit) read whole by the coordinator. One fault to repair before the outside readers:
  - A reload of the service manager says of every unit that it was removed, and then that it is new. The helper drops every app at the first and passes over the second, so running apps would be missing, and Force Quit would answer "done" without ending anything.
  - The repair keeps the list through a reload and reads it again at its end; the stand-in learns to reload, so that the check can fail.
- 2026-12-24T05:23Z The coordinator read step 3's helper (units.rs) whole and found one fault: a reload of the person's service manager empties the list of runs, and an app that still runs is then answered as ended. The repair goes on top of d74667b50, with a stand-in that reloads as the manager does and three cases. The full runs on d74667b50 go on.
- 2026-12-24T05:29Z The compositor's workflow is green on kit/t662-token-name (d74667b50, run 51515588983): steps 1 and 2 with the app's name in a launch token. The framework's run still goes.
  - The reload of the service manager is repaired on kit/t662-system (d4f3848dd): what runs stays as it was told, the list is read again once the manager is done, and what it lacks is dropped with no end told. A hosted job runs the unit tests and tests/units.py, and each part of the repair taken out once.
- 2026-12-24T05:33Z The reload repair (d4f3848dd) read by the coordinator: right, and the stand-in reloads in the manager's own order. Both outside readers have the helper's source as it is with the repair. Desktop run 51515588983 read, green on both processors. Merging into the next tree shows one real conflict, two lines of clients.rs.
- 2026-12-24T05:38Z Read by the coordinator: the reload repair's job (gh-51518034670), 40 of 40 three times, and each of the four parts taken out fails its cases; without the repair Force Quit does answer "done" for an app that still runs. The framework's run 51515584446 on d74667b50 is green on arm64 and macOS, no stage at its bound; x86_64 follows. Steps 2 and 3, with the token's name and the repair, are in the next tree's local form.
- 2026-12-24T05:38Z The repair of step 3 is proved (d4f3848dd on kit/t662-system; hosted job gh-51518034670, arm64): all unit tests, and tests/units.py three times with 40 of 40.
  - Each part taken out once is seen: without the word that the manager reloads all six new checks fail; without dropping what the list lacks, or has as over, the one of each; without passing over the removals, three and the unit test.
  - A write that comes during a reload is judged by the runs that were kept. The manager's order is from its source; the OS coordinator has a short script to record it on an image.
  - The compositor's workflow is green at d74667b50 (run 51515588983). The framework's run still goes; the merge with the repair is pushed once it has ended.
- 2026-12-24T05:47Z Both outside readers have answered on the helper that ends apps; the coordinator judged each point against the code and the service manager's own source.
  - Correction: the reload repair (d4f3848dd), accepted by the coordinator, does not work with the real manager. It asks to be told of changes a second time on the same connection, which the manager refuses, so each reload would end in "not known". The stand-in said yes to any such call, so the check was green.
  - To repair with it: a force quit is seen through also when both pipes close at once; no kill before the manager took the stop; an answer names its word; signals are taken before later answers; a start that the manager does not know is over; a list that fails gives up nothing; the limit of 512 counts what runs; and some small ones.
  - Not taken: that a stop could reach a later start of the same app. The manager's address for a start is that start's alone (its source says so).
- 2026-12-24T05:59Z Run 51515584446 at d74667b50 is read to its end: arm64, x86_64, macOS 15 and macOS 27, 0 FAIL, 107 stages, no wait at its bound. Not judged: the four launches.* cases that need a namespace the runner refuses, and the two display-scale cases. This covers everything but the reload repair, which is being done again.
- 2026-12-24T05:59Z Step 3, both outside readers have answered: their list is repaired in kit/t662-system b24c0ccb7.
  - The largest was the coordinator's: the manager refuses a second Subscribe on one connection, so every real reload ended as unknown; the stand-in now refuses it too.
  - Others: a kill only after a stop that the manager took, a list that fails gives up nothing that is being ended, a removal counts by when it was said, 512 units with those that run first.
  - A hosted job with each repair taken out once is running (gh-51522399615).
- 2026-12-24T06:00Z Both runs of kit/t662-token-name d74667b50 are green on both processors: the desktop's (51515588983) and the framework's (51515584446).
- 2026-12-24T06:01Z The repair of the reload and the readers' nine points (b24c0ccb7) is read whole by the coordinator, each call against the service manager's own source, its refusals included. One line to add: an id of zeros names the caller's own unit and must be refused. The job that takes each repair out once is running (gh-51522399615).
- 2026-12-24T06:22Z Step 3 accepted at baffcfbe8 and in the next batch, in place of the first repair.
  - Job gh-51524476609 (9fe542424): 127 unit tests; the check passes in six unbroken rounds, 55 of 55 each. The five repairs that were weakly held are each caught now, the id of zeros among them.
  - Still to come: the batch's full run, and the script against a real service manager on the next image.
- 2026-12-24T06:27Z Step 3 is ready for the eighth tree: kit/t662-system baffcfbe8, merged in kit/t662-token-name be751d481.
  - Six unbroken rounds of 55 checks with no FAIL (gh-51525448604), and each repair of the readers' list caught when it is taken out (that job and gh-51522399615).
  - Added at the coordinator's reading: the id of all zeros is refused, for the manager takes it for the unit of whoever asks.
  - Not shown: the 30 s limit on a helper whose input has closed; no case reaches it.
- 2026-12-24T06:37Z The first trial of a reload on the lab PC: a unit keeps the id of its start through it, as we count on. The order of the manager's signals could not be seen, since nobody was subscribed then.
  - A second trial is with the base system's coordinator: our own helper is the one that subscribes, follows the unit through two reloads and ends it.
- 2026-12-24T06:40Z The second trial of a reload, on the lab PC with our own helper: at both reloads the service manager says what its source promised, in that order; the helper kept the unit as running through both, and its end was answered as done.
  - The two sentences that said this was not recorded are corrected on the branch, words only.
- 2026-12-24T07:44Z Steps 2 and 3 are on main in 99d5dad3a, a0623c6ee and 9c689d262; kit run 51534947132 and desktop run 51534951840, read job by job. The bar's round is with the owner.
- 2026-12-24T09:55Z The reload trial ran on the test PC (systemd 261.5). Across a daemon-reload a running app's unit keeps its state and its InvocationID; the manager says UnitRemoved and UnitNew for it between Reloading true and Reloading false. The whole answer is with t486-app-lifetime.
- 2026-12-24T09:55Z The OS coordinator's record of a reload on the test PC (systemd 261.5) agrees with the helper on main: no removal counts as an end between Reloading true and false, the list is read again after it, and a unit said to be new starts nothing. No change of code.
  - To do with the next step here: kit/system/README.md still says that this order is not recorded from an image.
- 2026-12-26T10:02Z The page on app states says now where a state is said in the dock: by the icon and in the first line of its menu. The name over an icon stays the app's name while it is opening (the owner on T780, 2026-12-26).
  - Words only, on kit/t662-dock-name at 1e5f21e99, two commits from main, ready to be taken along. No code of T662 makes a text for the dock's name, so nothing else changes.
- 2026-12-26T10:44Z The owner on the first design round, 2026-12-26, in the thread:
  - "1. We're going to need a better standard spinner design. Get the coordinator to put an agent on that."
  - "2. The message on click of a stuck app: yes."
  - "3. Not sure we need "not answering" in the menu bar. We can just gray out the menus or something (if we had some)."
  - "4. The idea of having stuck apps in the menu bar is interesting. But I would only do it when not answering, and only the icons, not text. Also, when an app quit unexpectedly, that can be a standard notification in the notification center."
  - Settled: the message on a click. The spinner is passed to the coordinator. The next iteration draws 3 and 4.
- 2026-12-26T10:45Z What the owner's four remarks mean for the page and the code (the round's drawing is with its own agent):
  - No code changes yet: the hook gives each app's condition and nothing of its look. The notification will need one addition there, to be told once for each end.
  - Still open for the owner: whether Force Quit asks first. Their remarks do not answer that question.
  - A consequence to show them: an app that hangs before its first window counts as opening, never as not answering. With the bar's icon only for not answering, nothing shows it until there is a dock (T780).
  - The page follows once the design is called right.
- 2026-12-26T10:47Z preview: canvas kit/t662-bar: Menu bar: an app that does not answer (try)
- 2026-12-26T10:47Z Iteration 2 of the bar's round is posted (kit/t662-bar, 5863693cd), after the owner's four remarks. kit/t203-round3 is merged in, for the approved notifications.
  - In front and stuck: the name and the menus are gray, with no words. The icons of stuck apps stand before the status items, each with a menu that says which app and offers Force Quit.
  - Quit unexpectedly: a banner, then the notification center, with Open.
  - Asked again, because the owner's numbers were remarks and not answers to ours: whether Force Quit asks first. Asked new: whether the app in front has its icon too.
  - Said to the owner: an app that hangs before its first window has no sign until there is a dock.
  - Checked: the type check, and off-screen pictures of six settings in light and dark. The presses are not tried live.
- 2026-12-26T10:49Z The new standard spinner the owner asked for is T1609 (the coordinator). This round keeps today's spinner until the owner has picked.
  - For the page, when the design is right: the library's MenuBar needs a way to be shown gray and take no press. The coordinator says it is one line of the bar's own build, with no task of its own.
- 2026-12-26T10:56Z The presses of iteration 2 are tried and work: hosted job gh-51937324286 on 5863693cd, 15 steps, none failed.
  - It covers an icon's menu and its Force Quit, the message on the window with Wait and Force Quit, and the notification of an app that quit: the banner goes by itself, the notification center keeps it, and Open there takes it away.
  - The job before it (gh-51936844915) failed one step because the check pressed the notice's row and not its Open button.
  - Not tried: the keyboard, and the Open button on the banner itself.
  - Waits for the owner: the icon of the app in front, and whether Force Quit asks first.
