---
id: T2219
title: Lock: what works while the screen is locked
status: in-progress
owner: t2219-lock-works
area: kit
created: 2026-12-27
updated: 2026-12-29T04:31Z
blocked: The owner's look at the locked screen's menus: all of it is on main.
parent: T1276
preview: canvas kit/t2219-network: The networks that it knows; The network could not be joined; The question before a restart; No restart: apps are still open
---

## Goal

Step 7 of the design page (section 8): what a person can do at a locked screen without the password. The volume and brightness keys with their pill, Play and Pause, a look at the battery, joining a network that the computer knows, and the power menu.

It needs the lock program first.

## Done when

- [x] Each row of the page's table "While locked" has a line in the check: volume, brightness, media keys with their pill, battery, network, keyboard layout, sleep, restart, shut down
- [x] Nothing of the session is shown: no notification, no title of the music, no name of an app
- [x] Restart and Shut Down go by the leave service; Sign Out is not offered

## Log

- 2026-12-27T22:47Z First question for this task, from T2218: which key goes from the password's field to the bar without costing the password anything?
  - A menu that opens only by a pointer shuts out a person who has none. T2218 builds no menu in the program, so nothing is lost before this task.
- 2026-12-28T14:33Z assigned: t2219-lock-works
- 2026-12-28T14:34Z started
- 2026-12-28T14:38Z Plan, before anything is built. What the page's table "While locked" asks, and what is there today.
  - Volume, brightness, keyboard light, media keys: they act today. The compositor keeps them from every app and tells the desktop's program, locked or not. Missing: the pill on the locked screen, and any check of it.
  - Battery, network, keyboard layout: the locked screen's bar shows them as signs (T2218), the network without its name. They open nothing.
  - Sleep, Restart, Shut Down: not there. The parts are: the leave service, and the system menu's way to it.
  - Joining a network that the computer knows: not there.
  - Notifications, title of the music, names of apps: nothing of them reaches the locked screen's program today. No check says so yet.
  - Order, each piece landing alone:
  - 1. The keys with their pill. The desktop's program stays the only one that acts. What its bar would show (volume, brightness or keyboard light, how far, muted) it also says to the compositor, which passes it to the locked screen's program: only while locked and not at rest, and only right after such a key that the compositor itself saw. So a volume that an app changes shows nothing.
  - 2. The bar's items can be reached and open a small menu: battery and network, no name in it. On top of T2223's battery source.
  - 3. Sleep, Restart, Shut Down through the leave service. Sign Out is not offered. What a locked screen can start is one list in the compositor.
  - 4. Joining a known network, from the same list.
  - 5. The keyboard layout's menu.
  - With the locked screen's program dead or hanging: the keys act without a pill, the cover stands, the password opens. Each piece has a line for that.
  - Checks: one line for each row of the table, each seen to fail once.
- 2026-12-28T14:38Z Kit coordinator decided: Tab leads from the password's field to the bar and Shift+Tab back; the first character typed in the bar goes to the field, and the person is in the field again, so the next Return sends the password.
- 2026-12-28T14:40Z Decided by the Kit coordinator, for piece 2 (the first question above): Tab goes from the field to the bar, Shift+Tab back.
  - The first character typed in the bar takes the person back to the field and is typed there, so the Return after it sends the password. Return acts on an item only while nothing was typed since the Tab. Escape goes to the field and does not empty it.
  - It gets its own check: Tab, a letter, Return sends the password and opens nothing.
  - Piece 1 is being built as planned.
- 2026-12-28T14:46Z Piece 1 is written, on the branch kit/t2219-lock-works (626c7c3ce). Two hosted jobs run: the compositor's checks (gh-52318550674) and the framework's (gh-52318582776).
  - The desktop's program says how a level stands only while the compositor asks for it, which is behind the lock. The compositor passes it on after a key for that level alone.
  - The pill is one component now, which the bar and the locked screen both draw.
  - On the Mac: types, and the plain tests of the feed, the lock's line and the component rules pass.
- 2026-12-28T15:01Z The framework's side of piece 1 passes (gh-52318582776): types, the plain tests, the parts lock 19, menubar 62, and shell-feed, desktop-program and shell-menus 69 lines, none failed.
  - The pill was looked at in the pictures of the real program on our compositor: the bar's own shape, above the time.
  - The compositor's checks still run (gh-52318550674). The planted faults of the framework's side run (gh-52321223406).
- 2026-12-28T15:17Z The compositor's side of piece 1 passes (gh-52318550674): 557 unit tests, clippy, the new step lock_levels with 18 lines, and 14 steps beside it with 1103 lines, none failed.
  - Eight planted faults, each seen by the line meant for it (gh-52321538362): a level passed on at any time, at rest, under the cover; not asked for while locked, asked for while open; the keys lost behind the lock; a level over the whole; the key's name told to the locked screen.
  - Found on the way by the agent of T2398: at the sign-in screen Escape three times left the plain cover for good. Repaired in a commit of its own (4f49c26b9), its check runs (gh-52323027609).
- 2026-12-28T15:58Z Piece 1 is proven, at c835e025e on kit/t2219-lock-works.
  - Seven planted faults of the framework's side are each seen by the line meant for it. Two were not at first: the check of the pill that nobody sees looked too late. It now looks while the pill would still be there (gh-52321223406, gh-52327005217, with 5 clean runs of the part lock, 19 lines each).
  - The repair at the sign-in screen is proven too: Escape three times puts the program aside until a sleep or a change of session, and both lines fail without it (gh-52324976105).
  - The parts a change of the compositor needs ran once (gh-52321549590). One line is red, launcher.right-at-another-scale, which T2396 has. Six lines of the prototypes' motion were not judged on the hosted machine.
- 2026-12-28T16:00Z Decided by the Kit coordinator (15:59Z), for Restart and Shut Down behind the lock. The desktop's program does it, on the compositor's word, with the same checks of the press as the rest.
  - The locked screen asks once before anything is closed: "Restart? Open apps will be closed.", with Restart and Cancel. Escape, and 10 s without a key, are Cancel.
  - Work under way by an app's own line: nothing is closed, and the screen says that apps have unsaved work and to unlock first. No count, no name.
  - Else the windows are asked to close. If one is still there after 5 s the order is taken back, and the sentence also says that some apps may have been closed.
  - Others signed in, a line of the system's, or a failure: a sentence without names, and nothing happens.
  - Piece 1 is with the outside readers. The sign-in screen's repair is in the 64th by itself.
  - Next: the compositor's half of piece 2, Tab from the field to the bar.
- 2026-12-28T16:07Z Both readings of piece 1 are received and judged; one round of repairs.
- 2026-12-28T16:27Z Piece 1's round of repairs is on kit/t2219-levels, a branch without piece 2, so that it can be joined by itself. Its jobs run: the compositor's steps, the faults, and the framework's parts.
- 2026-12-28T17:26Z Piece 1's branch has main in it (84115adaa). The pill now and then comes a second late: with the kept drawing programs removed it is drawn 1.29 s after the key in five starts of six, with them kept 0.29 s in six of six (gh-52344639475).
  - The processor time of the program is the same both ways, so it waits for something and does not compile for that second. What it waits for is being read from what it and the compositor say to each other.
  - The kit half of the bar's menu and of the leaving is on its own branch; a menu there now sees an arrow and Return that come in one go.
- 2026-12-28T17:35Z The late pill is explained, and the last entry was wrong about it: the program does compile in that second. Its own lines show one frame of 1.55 s, the first with the pill's blurred content, and none like it with the kept programs there (gh-52347293430).
  - That is T577, which the bar's own pill has too: the graphics driver makes the blur's programs at their first use. With a graphics card it is less than a tenth of a second.
  - The check now tells it apart: a pill during which the driver kept new programs, and that was never whole, is said as known, and the next one is judged. Any other missing pill is red as before.
- 2026-12-28T18:01Z Piece 1 is merged once with the joint 65th (8021011e9): the level is read in T2316's reader, and told after the newest state.
  - The kit job on it (gh-52350896922): lock, sign-in and between 63 of 63, pictures 122 and 200, plain tests of the lock 12.
  - Red in it, and not from this piece: two rule tests of packages/components, which the joint branch has repaired since, and menubar.passes-presses-under-the-bar, where a line added to the test window moved its button from under the bar's surface. The coordinator is told.
  - The compositor's job and the faults on that commit still run.
- 2026-12-28T18:01Z Pieces 2 and 3 (kit/t2219-bar, a8f43fdc2): the cause of the red line of the menu by the pointer is found. The locked screen's surface lets the pointer through everywhere but where an element says that it takes it, and the bar, its open menu and the question did not say so.
  - Repaired, with plain tests; the button for somebody else is the bar's first stop, and the sign-in screen has no power menu. The hosted jobs on it run.
- 2026-12-28T18:19Z Piece 1's head is 689b108ac on kit/t2219-levels, accepted by the coordinator once its last runs are green.
  - Two repairs of its checks since the merge, none of the product:
  - The line for the pill behind another session judges the first pictures at the return (lock.no-pill-as-it-is-seen-again). Behind, nothing is composed any more (T2314), so its old form would have turned red in the joint tree.
  - The sign-in screen's line for a volume key had not been seen to fail: the fault was put where the key does not come. With the fault at both guards it is seen (gh-52355411918).
  - On 8021011e9: the compositor's steps 23 of 23 and 718 of 718, 566 unit tests, clippy (gh-52350877357); lock, sign-in and between 63 of 63 three times (gh-52350896922, gh-52350915739).
  - Running: the same on the joint tree with T2314, as a trial.
- 2026-12-28T18:29Z Piece 1 (689b108ac) is in the joint tree of the 65th, after the repair of the lock's check for a session behind (ba8b80425).
  - As it is joined: lock, sign-in and between 64 of 64, plain tests and pictures green (gh-52356571419); the compositor's steps 23 of 23 and 733 of 733 (gh-52355276327). Each of its faults is seen.
  - Open, and first now by the coordinator's word: lock.rests-while-open was red once in about 30 runs. The lock's program woke 102 times in 5 s with the desktop open, where it is 2 else. The cause is not known. Jobs that start it again and again and ask it what fires run on the trial tree and on main as it is.
  - Pieces 2 and 3 (kit/t2219-bar, e5e1847c4), for the 66th: at the sign-in screen the compositor refuses a start, and Tab goes nowhere; both faults seen (gh-52357245367). Only a press that opened a menu counts again as it is let go; its fault is seen (gh-52355470232), and all of the bar's (gh-52355478625).
- 2026-12-28T19:09Z One line of piece 1's check could turn red by chance in the joint tree, and is repaired (712b6b498 on kit/t2219-levels): lock.no-pill-as-it-is-seen-again did not wait for the program to have drawn its rest.
  - Cause proven: with the program held, so that it gets the two states together, the old form is red 37 times of 40. The new form is clean 160 times of 160 (gh-52361322369, gh-52363000632). It is the check and not the product.
  - The joint tree with it: lock, sign-in and between 64 of 64 (gh-52361332095).
  - Pieces 2 and 3 (kit/t2219-bar, cbbb8d5f4): of the kit's faults two were not seen in gh-52355460745. One shows that the full-size layer under an open menu has another reason than its comment said: a press beside the menu does nothing else, on the button for Return either. Comment and check say that now, and the job runs again.
  - The wake-ups of the lock's program (lock.rests-while-open): the search goes on, by thread. No repeat yet in 180 starts.
- 2026-12-28T19:27Z Pieces 2 and 3, kit/t2219-bar: the lock parts are green twice (29 of 29) with the faults old-highlight, no-pointer and no-outside seen (gh-52364263326). ed04fea08 only makes the check say which thread woke.
  - Search for lock.rests-while-open (red once in about 30 runs, 102 wakes in 5 s): 340 more starts on hosted runners, 110 of them on main as it is, without a repeat.
  - Three more jobs run now, each start in a session of its own (gh-52368199790, gh-52368213062, gh-52368225728).
- 2026-12-28T19:41Z Decided by kit-coordinator for the piece that joins a network (#17000):
  - Names only after a press, only of saved networks in reach and the joined one. One whose saved password failed is left out. The list closes with the menu, and the lock's program does not keep it.
  - It goes by the compositor's list: the id is checked for its form alone, and one word comes back. The README says plainly what that list does not hold. The time between two joins has a floor.
  - Restart and Shut Down at the sign-in screen are a piece of their own after it.
  - The order: the head of pieces 2 and 3 first.
- 2026-12-28T19:56Z On main with the 65th build (3d698d72c). The locked screen's volume and brightness keys show their pill. Left: battery, network, keyboard layout, sleep, restart and shut down on it.
- 2026-12-28T20:01Z Pieces 2 and 3 (kit/t2219-bar): both outside readings received and judged by the coordinator; one round of repairs, for the 67th.
- 2026-12-28T20:02Z Pieces 2 and 3: both outside readings received, judged; one round.
  - They go into the 67th joint branch, with heads at 09:00Z. The merge with main is made (482078805e). The piece that joins a network stands on kit/t2219-network and waits for it.
- 2026-12-28T20:24Z The one round of repairs is built on kit/t2219-bar (b86d255a9); it compiles, 580 unit tests and clippy are green, its steps and faults run now. The network's piece has the round merged in (kit/t2219-network), with its texts, plain tests and documents; its first compile runs.
- 2026-12-28T20:50Z The round: 16 faults of the compositor's part put back, 14 seen by their named lines so far, two checks repaired and running again. One more fault found by the new check and repaired: a menu that was open as the screen was left stood in the first picture afterwards (bed1ee672). The wakes of the lock's program after its start are a task of their own now (T2471). The network's piece: compositor and Kit lines green, 9 faults of 10 seen.
- 2026-12-28T20:56Z Pieces 2 and 3 are ready for the 67th: kit/t2219-bar, da618e856. Compositor 1206/0 on arm64 and 586/0 on x86_64, lock with sign-in and between 75/0 on both. 16 of 16 faults of the compositor's part seen.
- 2026-12-28T20:58Z The bar and what it starts (kit/t2219-bar da618e856): the changed parts are read by the coordinator and right. Joined for the 66th build of the desktop. The network's piece follows with the 67th.
- 2026-12-28T21:35Z The deciding run of the 66th build stopped once in this piece's check, at the line that a forbidden word ends the program: the check itself could not bear that its stand-in was ended while it was being asked. The desktop did as it should. Repaired in the check, and the window system's checks run again.
- 2026-12-28T21:37Z Piece 4, joining a saved network, is ready for the outside readers: kit/t2219-network, 8ace02b28.
  - Compositor 1223/0 on arm64 and 603/0 on x86_64; lock with sign-in and between 77/0 on both. All 15 faults put back were seen.
  - One plain test of packages/system is red in the x86_64 job, on the branch below this one too: it reads the job's own library folder.
- 2026-12-28T21:39Z preview: canvas kit/t2219-network: The networks that it knows; The network could not be joined; The question before a restart; No restart: apps are still open
- 2026-12-28T21:40Z Merged with the 66th's joint tree (kit/t2219-network, f50da2c14); the whole runs on both processors go. The preview shows the open menu of networks and the three sentences.
  - The keyboard layout's row waits for several layouts in the compositor (T1797, first item).
- 2026-12-28T21:49Z The network menu at the lock: both outside readings are received and with the author. Decided meanwhile: a saved network without a password is offered at the lock only while the computer is connected to nothing.
- 2026-12-28T22:06Z Network at the lock: both outside readings received, judged; one round, 1923a373b0. The whole runs of the merge before it (f50da2c14b) are green on both processors.
  - Now running at 1923a373b0: the compositor and the Kit parts on both processors, and the round's faults (gh-52395537725, gh-52395548678, gh-52395559541, gh-52395572761, gh-52395588562, gh-52395600121).
- 2026-12-28T22:49Z On main with the desktop's sixty-sixth build (a936014a4), 2026-12-28.
- 2026-12-28T22:57Z Piece 4, a known network joined at the lock, is handed in: kit/t2219-network, b5844f5cd8.
  - Both outside readings received, judged; one round.
  - Compositor at the head: gh-52400356401 (arm64) and gh-52400366558 (x86_64), no FAIL.
  - Kit at 1923a373b0: gh-52395559541 (arm64) and gh-52395572761 (x86_64), no FAIL. Since then only one of Kit's checks changed, and the lock's parts ran again: gh-52398039829 and gh-52398053371.
  - Not proven: real keys, a real sleep or restart from the lock, both programs real in one run, a real radio.
- 2026-12-28T23:04Z checked: Nothing of the session is shown: no notification, no title of the music, no name of an app
- 2026-12-28T23:04Z checked: Restart and Shut Down go by the leave service; Sign Out is not offered
- 2026-12-28T23:04Z Two of the three items are ticked, by the runs of the piece that is in kit/joint-67.
  - Nothing of the session: every line to the locked screen's program holds the lock's state, a level or a word of its own list, and nothing else (steps `lock_levels` and `lock_leave`, gh-52400356401).
  - Restart and Shut Down go by the leave service, and Sign Out ends the program's connection (step `lock_leave`, the same run).
  - Left besides the owner's look: the row of the keyboard's layout. It is T2485's third piece.
- 2026-12-29T00:14Z The table's last row, the keyboard layout, is handed in with T2485 (kit/t2485-lock, 2b1daf333b). After it is joined, what is left here is the owner's look.
- 2026-12-29T01:54Z blocked: The row for the keyboard's layout is in the desktop's 68th build; ticked when that is on main. Then only the owner's look is left.
- 2026-12-29T01:56Z The last row, the keyboard layout (T2485), is read and joined into kit/joint-68: it lands with the 68th. Its own parts are green on both processors, and each of its faults was seen.
  - Nothing else of the table is left to build. When it is on main, what stays is the owner's look.
- 2026-12-29T03:19Z checked: Each row of the page's table "While locked" has a line in the check: volume, brightness, media keys with their pill, battery, network, keyboard layout, sleep, restart, shut down
- 2026-12-29T03:19Z blocked: The owner's look at the locked screen's menus: all of it is on main.
- 2026-12-29T04:18Z checked: Each row of the page's table "While locked" has a line in the check: volume, brightness, media keys with their pill, battery, network, keyboard layout, sleep, restart, shut down
- 2026-12-29T04:18Z The keyboard layout's row is on main with the desktop's 68th build, so each row of the table has its line in the check. Of this task only the owner's look at the locked screen is left.
  - Restart and Shut Down at the sign-in screen are a task of their own, T2455.
- 2026-12-29T04:31Z Nobody works on it at the moment: what is left waits for the owner, an image or a later build, and the coordinator holds it.
