---
id: T868
title: Desktop: an app keeps the screen on while its window is seen, and the menu bar says which
status: in-progress
owner: t2315-between-people
area: kit
created: 2026-12-23
updated: 2026-12-29T04:31Z
blocked: The laptop: a browser playing a video keeps the screen on, and it turns off after the video ends. Everything else of the task is on main.
preview: canvas kit/t868-sign: Control Center: screen kept on (to try); Control Center: screen kept on
---

## Goal

An app may keep the screen on while its window can be seen, and the person sees which app does it and can stop it.

The owner, 2026-12-23, on T764: "Yes, while the app's window can be seen. The menu bar shows which app does it, with a way to stop it." (D241)

- **The compositor, first.** The request is offered to every app, sandboxed too. It counts only while the app's window is really on a screen: not covered whole, not minimized, not behind the lock screen.
- **Who.** The session is told the app by the name the system knows it by, never by the app's own word. The person can stop one app's requests; they stay stopped until the person allows them again or the app has quit. A program started in a terminal counts as the terminal.
- **The menu bar.** A small sign while an app holds the screen on, with the app's name and "Let the screen turn off". A design round with the owner first. It has its place beside the camera and microphone signs (D87).
- **Every way to ask.** A sandboxed app may also ask through the desktop's portal; that way gets the same rule and the same sign.

A closed lid, or choosing Sleep, always wins.

## Thread

- 2026-12-23T15:29Z agent, iteration 1: New: the menu bar's sign that an app keeps the screen on, over made-up apps. Two choices to make: the sign, and its menu.
  - Sign 1 is a cup alone. Sign 2 is the cup with the app's name, or \"2 apps\" when there are several.
  - Menu A has a check mark for each app, and one \"Let the Screen Turn Off\" for all of them.
  - Menu B has a line for each app that says what it does, with its own \"Don't Allow\" or \"Allow Again\" under it.
  - The same in all of them: no cup when no app asks. A faint cup when you stopped every app that asks, so you can allow it again.
  - An app you stopped stays stopped until you allow it again or it quits.
  - The first page shows every case side by side. On the second, \"to try\", the menus work.
  - My pick is 1 with A: the bar stays quiet, and one app or three take the same two presses. But you said the menu bar shows which app does it: with 1 the name is one press away, with 2 it is in the bar.
  - Your turn: \"1A\", another pair, or what to change.
- 2026-12-23T15:29Z agent: In short, with one correction (the stray marks in the message above are a slip of mine, not part of the design).
  - The sign: 1, a cup alone; 2, a cup with the app's name.
  - Its menu: A, a check mark for each app and one “Let the Screen Turn Off”; B, a line and an action for each app.
  - Correction: in menu B, a single app's action reads “Let the Screen Turn Off”; “Don't Allow” is used when there are several.
  - Your turn: 1A (my pick), another pair, or what to change.
- 2026-12-26T08:54Z owner: I'm not sure I'm a fan of this being always visible. Can we explore this as a tile in control center instead?
- 2026-12-26T08:54Z agent, state: Seen. Working on it as a tile in Control Center.
- 2026-12-26T08:58Z agent, iteration 2: The sign is out of the menu bar and is now a tile in Control Center. Two ways to do it, over made-up apps.
  - 1: the Keep Awake tile that is already there names the app ("Cinema", or "2 apps").
  - 2: a tile of its own, "Screen Kept On", under the volume. It is there only while an app asks, and has room for every app's name.
  - In both, a press on the tile lets the screen turn off, and another press allows it again. With several apps, the chevron lists them, each with its own check mark.
  - The first page shows the cases side by side. On the second, "to try", the tiles work; the sliders icon before the clock opens and closes the column.
  - My pick is 1: nothing comes and goes, and one tile answers "why does my screen stay on?".
  - What changes with either: the bar no longer tells you, so you see which app it is only when you open Control Center.
  - Control Center itself is only a drawing so far. Until it is built, nothing on the real desktop would show the app or let you stop it.
  - Your turn: 1, 2, or what to change.
- 2026-12-26T09:01Z agent, state: Moving both ways onto the Control Center you approved this morning
- 2026-12-26T09:04Z agent, iteration 3: The pages now show the Control Center you approved this morning; the two ways are the same as in iteration 2.
  - The chevron opens a menu under the tile, with a check mark for each app that keeps the screen on. A press on an app stops it, or allows it again.
  - On the second page, "to try", the clock opens and closes the column. The sliders icon I wrote about is gone.
  - If the preview was open, close it and press Open Preview again.
  - Your turn: 1 (my pick, the Keep Awake tile names the app), 2 (a tile of its own, only while an app asks), or what to change.
- 2026-12-27T01:32Z owner: Yeah let's go with 1.
- 2026-12-27T01:32Z agent: Thank you: 1 it is. The Keep Awake tile names the app, and nothing shows in the menu bar. It reaches the real desktop with the Control Center, which is T1599.

## Done when

- [x] A covered, minimized or locked-away window does not hold the screen; the checks see each of them, and see the time start again when it is covered
- [x] The session knows which app holds it, and can stop that app alone
- [x] The Control Center's Keep Awake tile names the app that keeps the screen on, as the owner chose in the design round in place of a sign in the menu bar (D241), and is checked
- [x] The portal's request follows the same rule
- [ ] A browser playing a video, tried on the laptop: the screen stays on, and turns off after the video is stopped or stopped by the person

## Log

- 2026-12-23T14:33Z started
- 2026-12-23T14:33Z The names between the compositor and the menu bar, before any code. One word everywhere: awake.
  - The piece's file: `awake = yes`, which needs `feed = yes`. One piece has it, the first that asks, as with `keys = system`. Only that piece's side of the feed stays open for writing.
  - On the feed's state line, for that piece only: `"awake":[{"id":"org.example.Video","stopped":false}]`. The whole list at each change; an empty list when no app does it. The feed's version stays 1.
  - In the list: an app whose request counts now, and a stopped app whose request would count if it were not stopped (`"stopped":true`).
  - Back from the bar, one line each: `{"awake":"stop","id":"…"}` and `{"awake":"allow","id":"…"}`. There is no reply: the next state line shows what is true.
  - No display name in the list, unlike what I wrote in message 6414: the compositor knows the id only. The bar finds the name and the icon from the id, as it does for the app in front.
- 2026-12-23T14:33Z Who an app is, and when its request counts:
  - In a sandbox: the id its sandbox gave when it started the app. Outside one: the id in the name of the process's unit (app-ID.service, app-ID-N.scope and the forms with a launcher's name), read when it first asks, and only if the image has a desktop entry of that id. Otherwise the request is not counted.
  - It counts only while a piece with `awake = yes` runs with its feed open, or is between two starts. So no app holds the screen on where nothing can show it: an older bar, or none. The compositor's half can then land before the sign, with nothing changed for anyone.
  - A stop goes by id and holds until the bar allows the app again, or the app has quit: its sandbox has ended, or its unit is gone. Closing the window or the connection does not end it. A bar that starts again reads the stops in its first line.
  - After a stop, the time until the screen turns off starts from that moment.
  - At most 64 surfaces of one app may ask at once; one more is not counted, in one line of the log.
  - The shell's own pieces may ask as today and are not in the list: they are the desktop. None asks now.
- 2026-12-23T14:33Z What the line back can do, for the outside readers: take away what an app asked for, or give that back. It cannot keep the screen on by itself.
  - A line for an id that asks for nothing now is ignored: the app may just have gone.
  - A line that is no such line, or longer than 512 bytes, ends the piece's writing side, in one line of the log. The piece goes on and still reads its feed, but its stops are over until it starts again; those made before stay.
  - Two limits, known and not hidden:
  - The name is certain for an app in a sandbox. A program the person runs outside one can put itself in a group named after another app (D183), and is then shown and stopped under that name.
  - A window counts as seen if any part of it is on the screen, one point included. The sign is what protects the person there.
  - Not covered by this: the desktop portal's request. The image has the portal's front but no program of ours behind it that would receive the request, so that item needs such a program first.
- 2026-12-23T14:50Z On it again after the pause: the compositor's half is being written on kit/t868-awake. The new module, src/awake.rs (who asks, when it counts, stops), is there and not built yet; the feed's way back, the piece's file and the check follow.
- 2026-12-23T14:56Z preview: canvas kit/t868-sign: Screen kept on: what to choose; Screen kept on: to try
- 2026-12-23T14:56Z The sign's design round (menu bar's agent): branch kit/t868-sign, over made-up apps; nothing of the compositor's half is needed for it.
  - Two choices are drawn: the sign (the cup alone, or with the app's name) and its menu (check marks, or a line and an action for each app).
  - With several apps, "Let the screen turn off" on one app's row would be false: the others still hold the screen. So in the first menu it is one row for all of them, and each app has its own check mark.
  - The pictures were looked at off-screen, light and dark. No window was opened.
- 2026-12-23T14:57Z The compositor's half is written: 41229fc3b on kit/t868-awake, not built before this push. A first job on the build machine is running (build, lint, unit tests, the new step kept_awake and the five steps the change touches, both renderers).
  - Three points are stricter or clearer than what I wrote here before the code:
  - The unit of a program outside a sandbox is read when it connects, not when it first asks: only then is it certain which process it is.
  - If the bar says a line that is not known, it is not heard any more, and from then on no app keeps the screen on until the bar starts again. Before, I had written that only its stops would be over. But then an app would hold the screen on with nobody able to stop it, which D241 does not allow.
  - A stop also holds for what the app starts while it runs: a second window of it from another unit or sandbox is stopped too.
  - The compositor has no minimize yet, so the check hides a window instead; there is no lock screen yet either, and a surface over the whole display stands in for it.
- 2026-12-23T15:03Z The first small Linux run built the test page wrong and pressed nothing; sent again, 15th in line. The iteration is posted once the presses have been seen to work.
- 2026-12-23T15:07Z The sign's menu needs what the framework cannot do yet: a menu that opens out of the bar. T535 opens menus from a window only, not from a surface of the desktop. The design round does not need it; the sign on the desktop does.
- 2026-12-23T15:21Z First job on the build machine read (41229fc3b): it builds, all 223 unit tests pass, and so do the new step kept_awake (6 s for each renderer) and the five steps the change touches, both renderers.
  - Lint failed on one unused import. Fixed in 90aa1fdf1.
  - Running now on 90aa1fdf1: lint, then 11 breaks, each of which the check must see fail.
- 2026-12-23T15:23Z Main is merged and one rule is stricter; head ad1654ecb. Hosted desktop run 51367761400 is started on it.
  - An app now keeps the screen on only while the bar runs and is heard, and no longer between two of its starts. That gap was 100 ms, and a bar that kept ending was given up. Since T809 it is started again for ever, with up to 30 s between: an app could have held the screen on with nobody able to see or stop it. A short gap only makes the screen's time start again.
  - Lint is not yet seen green: it stopped on one unused import on 41229fc3b, and the hosted run is the first to read it since.
  - The 12 breaks have not run. The build machine refused the job for space (14 GB free, 15 needed); it is tried again every ten minutes.
- 2026-12-23T15:30Z The build machine has room again: the 12 breaks are queued there on ad1654ecb (job 20261223-152949-2c43), behind other agents' jobs. The hosted run 51367761400 is still going.
- 2026-12-23T15:35Z Hosted desktop run 51367761400 on ad1654ecb read: green in all four compositor parts and the touchpad part, 3,554 lines pass and none fails, lint included.
  - kept_awake takes 6.5 s with each renderer there; 48 lines of the run are this task's.
  - The coordinator has read awake.rs and started the two outside readers on ad1654ecb. The code stays as it is until their answers, except for what the 12 breaks show (still queued on the build machine).
- 2026-12-23T15:53Z Both outside readers have answered on ad1654ecb; the coordinator's rulings are built on kit/t868-awake, head 4c8f14805 (main merged).
  - A stop has one rule for its end: no program of the app connected, no sandbox of its open, nothing running in the units it was seen in.
  - The bar counts as told once it has read its first state, and no more when it leaves its feed unread for 5 s.
  - The step kept_awake has new checks for each, and the older ones that could pass for nothing are corrected.
  - First compile and checks run on a hosted runner now; the breaks are written again for this head.
- 2026-12-23T16:17Z Head d424ab116: hosted desktop run 51376409943 is green: 3,572 lines of the checks pass and none fails (66 of them this task's), 227 unit tests of the compositor, lint clean. kept_awake takes 12.4 s with each renderer.
  - 29 faults put in on purpose (hosted jobs gh-51376367183, gh-51376381222, gh-51376400867): 28 are found by the line meant for them.
  - One was not: that a unit the app started later is remembered. A connected program now holds the stop by itself, so the old check could pass without it.
  - Head 68684824b: the check has a unit started later that runs with nobody connected; that fault is being run again. The README says when a unit has ended.
- 2026-12-23T16:22Z Head 68684824b: the 29th fault is found too (hosted job gh-51379616392), so each of the 29 is. kept_awake passes there on both renderers.
  - Sent to the coordinator to read; then one outside reader looks at the end of a stop. The desktop run to land on comes after that, with main merged.
- 2026-12-23T16:35Z The coordinator's ruling after a third reading: a stop ends when the last connection of the app to the desktop has gone. Units and slices are no longer looked at for it. An app that closes everything and comes back is in the menu bar again, with its Stop.
- 2026-12-23T16:37Z The coordinator questioned the rule for a stop's end after its third review and made a new one: a stop ends when the app's last connection to the desktop has gone. Nothing else is looked at.
  - Built at b1107ddd1, with main merged: units, control-group numbers and the sandbox's state are out of it; a stop is an id, and one walk over the connections after some have gone decides.
  - The checks: a stop outlives a new window, a second connection and the first one's going; it ends with the last; another app's going changes nothing. A state awaited between two checks is now a failure when it does not come.
  - First compile and checks run on a hosted runner; then the faults again and the desktop run.
- 2026-12-23T16:46Z The sign in the menu bar, written late (these did not reach this file when they happened):
  - 15:29Z: its menus pressed on Linux, on e3b9bb1f5, over made-up apps: stop one app, allow it again, stop all; one app and three; both menus. Each press changed the sign as it should.
  - 15:29Z: the design round is posted in the thread, iteration 1. It waits for the owner's answer.
  - 16:22Z, for when the sign is connected to the feed (kit/t868-awake): the first state always says that no app keeps the screen on, and a list follows within about a tenth of a second.
  - A bar that leaves its feed unread for 5 s does not count until it has read all of it.
  - A line back that is not one of the two agreed, or over 512 bytes, ends what the bar can say until it starts again.
- 2026-12-23T16:53Z Head 3465ebef1 for the joint tree of tonight's batch: main merged at 829a6291c, both sides of three conflicts kept.
  - A short hosted job checks this head, and 24 faults run on the head before it. The coordinator starts the full run on the joint tree.
- 2026-12-23T17:06Z Head 3465ebef1 is ready for the joint tree. Hosted job gh-51387230085 on it passes: build, lint, 257 unit tests, and the steps kept_awake, sandboxed, connections, activation, pieces and focus_feed on both renderers.
  - 24 faults put in on purpose on the head before the merge (a92c9601d) are each found (hosted jobs gh-51386520852, gh-51386531552, gh-51386549384).
  - Not done: a full desktop run of the new rule. The coordinator starts it on the joint tree.
- 2026-12-23T18:08Z Landed on main in 171946f81's train. What the open items name is left.
- 2026-12-26T08:54Z The owner on the first design round of the sign, 2026-12-26, in the thread: "I'm not sure I'm a fan of this being always visible. Can we explore this as a tile in control center instead?"
  - So the cup in the menu bar is not the way. Next iteration: the same facts and choices as a tile in Control Center, nothing in the bar.
- 2026-12-26T08:58Z preview: canvas kit/t868-sign: Control Center: screen kept on (to choose); Control Center: screen kept on (to try)
- 2026-12-26T08:58Z Iteration 2 of the sign's round is posted: a tile in Control Center, nothing in the menu bar (kit/t868-sign, e179c3edb).
  - Two ways: the Keep Awake tile names the app (my pick), or a tile of its own that is there only while an app asks.
  - Checked: the type check, and off-screen pictures of both pages in light and dark, with three more settings of the second page. Not checked: the presses, which nobody has tried live.
  - The first round's sign stays on the branch until the owner has settled; it goes before anything lands.
  - Two things for the coordinator: D241 says the menu bar shows the app, so a tile changes that line; and Control Center exists only as a prototype, so the tile needs it built first.
  - Waits for the owner: 1, 2, or what to change.
- 2026-12-26T09:01Z The owner's remark of 08:54Z: no sign that is always visible in the menu bar; explore a tile in the Control Center. The Control Center on the real desktop is a task of its own now (T1599), so the sign comes with it. When the owner settles, D241's line on the menu bar is refined.
- 2026-12-26T09:04Z preview: canvas kit/t868-sign: Control Center: screen kept on (to choose); Control Center: screen kept on (to try)
- 2026-12-26T09:04Z Iteration 3 is posted: both ways are now on the Control Center the owner approved this morning (kit/t203-round3 merged; b305ca2e8).
  - The list of apps is the menu under the tile's chevron, with a check mark for each app that keeps the screen on. The clock opens the column.
  - Checked: the type check, and off-screen pictures of both pages, the menus open.
  - A hosted job now presses the tiles and the menu's rows (gh-51925632578). An earlier try on the build machine did not build its test app, so it pressed nothing.
  - Waits for the owner: 1, 2, or what to change.
- 2026-12-26T09:11Z The presses of both ways are tried and work: hosted job gh-51926039146 on b305ca2e8, 32 readings, none failed.
  - It covers no app, one app and two apps: a press on the tile stops every app and the next allows them again, a menu row stops or allows one app, and "For 1 hour" goes on and off beside them.
  - The job before it (gh-51925632578) reported 14 failures. They were the check's own: it read the wrong word for a tile that is on.
  - Not tried: the clock opening and closing the column on the second page, and the keyboard.
  - Waits for the owner: 1, 2, or what to change.
- 2026-12-27T01:32Z The design is settled. The owner, in the thread after iteration 3: "Yeah let's go with 1."
  - What that is: the Keep Awake tile in the Control Center names the app that keeps the screen on, or says "2 apps". Nothing shows in the menu bar.
  - The entry: "Control Center: screen kept on (to try)" and "(to choose)", group Prototypes/Desktop, kit/t868-sign at b305ca2e8, the first of the two ways.
  - The values: the tile is on while an app or the person's own hour keeps the screen on. A press stops every app and ends the hour; the next press allows the apps again. The chevron, there only while an app asks, opens a menu: For 1 hour, each app with a check mark while it keeps the screen on, Display Settings.
  - Next: the second way and the first round's sign go from the branch, and the checks are written.
- 2026-12-27T01:34Z preview: canvas kit/t868-sign: Control Center: screen kept on (to try); Control Center: screen kept on
- 2026-12-27T01:34Z The branch holds only the chosen design now: kit/t868-sign, 402a3074f.
  - The second way and the first round's sign in the menu bar are removed. The entries are "Control Center: screen kept on" (each case) and "Control Center: screen kept on (to try)".
  - Checked: the type check passes, and the pictures of both entries were looked at. The press check was not run again: it was green on the same tile before the removal (gh-51926039146).
  - Waiting for the coordinator's word on building the real tile in the Control Center that is on main.
- 2026-12-27T01:36Z assigned: t868-tile
- 2026-12-27T01:36Z The coordinator's order: the tile is built now on the Control Center that is on main, with the hour in the same landing. D241 has the owner's choice as a refinement.
- 2026-12-27T01:36Z t868-tile starts the tile for the real desktop on kit/t868-tile (from origin/main d5cee99cd): the Keep Awake tile over the compositor's awake list, and "For 1 hour" kept by the compositor.
- 2026-12-27T01:44Z Both halves written on kit/t868-tile (c00b81735): the compositor keeps the person's hour and no log line names an app; the tile over the feed. A first hosted job is running: gh-52039710680.
- 2026-12-27T02:47Z The tile and the hour are on kit/t868-tile, head 74fed1e99, and wait for the thirty-seventh build.
  - Compositor faults: 5 of 5 seen by the check meant for them (gh-52040438627).
  - Column check: 0 failures, then 7 of 7 faults seen (gh-52043583553).
  - Pictures taken (gh-52045538770). No right-to-left language exists yet, so the mirrored layout was not looked at.
  - Apps of ours cannot ask to keep the screen on yet: the framework has no call for it.
- 2026-12-27T02:57Z A tile's menu now ends where the tile ends (54abeea63, gh-52046671489: column check 0 failures, the fault seen). The head waits for the thirty-sixth build to be on main.
- 2026-12-27T03:41Z main (2446c6049) merged into kit/t868-tile, head 0f46ddbbd; post-merge checks pass (gh-52050958349). Handed in for the thirty-seventh build.
- 2026-12-27T06:07Z checked: The session knows which app holds it, and can stop that app alone
- 2026-12-27T06:07Z checked: The portal's request follows the same rule
- 2026-12-27T06:07Z reworded item 3 of 'Done when'; it was: The sign in the menu bar, seen by the owner in a design round, then checked
- 2026-12-27T06:07Z checked: The Control Center's Keep Awake tile names the app that keeps the screen on, as the owner chose in the design round in place of a sign in the menu bar (D241), and is checked
- 2026-12-27T06:07Z On main since the thirty-seventh (4f569dfb7), both types green (52063484842, 52063482435). Open: the check for a minimized window and one behind the lock, and a browser's video on the laptop.
- 2026-12-28T02:39Z Back in the queue: nobody works on it. Left are the check for a minimized and a locked-away window, and a browser's video on the laptop.
- 2026-12-28T22:07Z assigned: t2315-between-people
- 2026-12-28T22:08Z started
- 2026-12-28T22:10Z The two last checks of ours are taken up on kit/t868-unseen, from kit/joint-67: a minimized window, one behind the locked screen, and one of a session that is behind another person's.
  - Read so far: a request ends only where a frame was drawn without the window. The last screen that goes draws no frame any more, so a film on it may hold the lock and the sleep back. The check is written first, and run on the code as it is.
- 2026-12-28T22:28Z kit/t868-unseen, first hosted job read (gh-52396757301, on 7993b99644): the new step awake_unseen passes, 21 lines with the software renderer and 4 with the card's; 621 unit tests, clippy both ways, and twelve steps near it (493 lines) are green.
  - Its part on the code before the change judged nothing: the runner does not have that commit, and the new code ran twice. It runs again with the faults (gh-52399217552).
  - What the step has, for both ways of asking: minimized, behind the locked screen, behind a lock that no screen shows yet, in a session behind another, with the last screen gone; and a dark screen. In each the screen's time starts again as the window goes, and the login service hears that nobody is there.
- 2026-12-28T22:52Z gh-52399217552 on 2bc916f14d: with the code before, the new step is red where it was wrong: an app's request behind a lock that no screen shows yet, in a session behind another, with the last screen gone, and on a dark screen. A minimized window, and one behind the shown locked screen, held nothing before either.
  - What was wrong: a request ended only as a frame was drawn without its window. With no screen to draw on, the screen's time, the automatic lock and the sleep were held back for as long as the app asked.
  - Nine faults put in, one at a time: each caught by the line for it, and by no other case. The whole desktop run is next.
- 2026-12-28T22:52Z A correction to the entry before: seven of the nine faults are red in their own case alone. The look as the lock moves, taken out, is red in two (the lock that no screen shows, and the session behind another), and the time that does not start again is red in all five, as it should be.
- 2026-12-28T23:12Z The whole desktop run 52402936551 on 2bc916f14d is read by its lines: 8 of 8 parts green on both processors, 22,465 lines passed, 0 failed, 621 unit tests each. The new step's 25 lines are there on both.
  - One gap in the task's first item: for a covered window the check saw that it holds nothing, but not that the time starts again. The step has that case now (5548884e36, the check alone); gh-52406068699 runs it, clean and with the fault.
- 2026-12-28T23:18Z gh-52406068699 on 5548884e36: the covered window's case is green for both ways of asking (it holds nothing, the time starts again after 568 ms, the login service hears that nobody is there), and red with the time's fault put back (104 ms). The step: 25 lines, 30.6 s in pixman; 4 lines, 5.1 s in gles.
  - Left on this task is the browser's video on the laptop, which is not this piece.
- 2026-12-28T23:18Z checked: A covered, minimized or locked-away window does not hold the screen; the checks see each of them, and see the time start again when it is covered
- 2026-12-29T00:58Z blocked: The laptop: a browser playing a video keeps the screen on, and it turns off after the video ends. Everything else of the task is on main.
- 2026-12-29T04:31Z Nobody works on it at the moment: what is left waits for the owner, an image or a later build, and the coordinator holds it.
