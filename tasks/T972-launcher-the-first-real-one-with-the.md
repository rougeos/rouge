---
id: T972
title: Launcher: the first real one, with the installed apps
status: in-progress
owner: t616-emoji-picker
area: kit
created: 2026-12-23
updated: 2026-12-29T23:51Z
blocked: Left: one reading of the launcher's times on a real computer, with a current image, together with the other readings on the test PC.
---

## Goal

The launcher the owner chose in the canvas (D99) as a part of the desktop's one program, with the real installed apps.

First step of T143, and the first of the desktop's pieces that opens apps. One panel: the apps as a grid with the large search field on top; typing finds an app by its name; Return or a click starts it.

It has what it needs on main: the list of installed apps with names and icons (T869), starting one by its id (T850, T773), menus and panels in surfaces of their own (T879). Several surfaces in one program (T808, step 2) is about to land.

Files, arithmetic, conversions and an app's menu items come after it, in T143 and T741.

The key is Command-Space for now, as on a Mac (D63). The owner has not chosen it, and is asked with the launcher in hand.

## Done when

- [x] One page on how it is built: the part, the surface, the key and who hears it, where it stands with and without a dock, what is kept warm, and how the time from the key to the picture is measured. Read by the coordinator before code
- [x] The key opens the panel with the field ready to type; Escape, the key again and a press outside close it
- [x] The grid and the results show the real installed apps, and an app installed or removed while it is open appears or goes
- [x] Return and a click start the app with the press's token, so that its window comes forward, and an app that cannot start says so
- [x] A list on the screen never changes under a selection the person has moved (D175)
- [ ] Measured on the CPU painter and on a GPU: from the key to the first picture, and from a letter to its results, with 40 and with 500 apps
- [x] Checks under our compositor, each seen to fail first

## Log

- 2026-12-23T18:43Z started: The page first (kit/docs/proposals/launcher.md), nothing built. Branch kit/t972-launcher from main.
- 2026-12-23T18:48Z The page is written and with the coordinator: kit/docs/proposals/launcher.md on kit/t972-launcher. Nothing is built.
  - It proposes a surface that is always drawn and that the compositor shows itself at the key.
  - Next, while it is read: a trial that measures it against the shell mounting the panel at the key.
- 2026-12-23T18:50Z A trial runs on a hosted runner (gh-51411483945): the prototype's launcher in one program with a bar, under our compositor.
  - It measures both ways from the key to the refresh that shows the panel, what becomes of letters typed at once, and what happens while the shell is busy.
- 2026-12-23T18:54Z The coordinator has read the page and ruled (#7765), and the page has it:
  - The surface that the compositor keeps back: yes, if the trial shows it clearly better.
  - Ending the program when no panel comes: once, and not again until a panel has been shown since.
  - The panel comes back for an app that could not start only within T455's hold. A later failure waits for the next opening.
- 2026-12-23T18:54Z checked: One page on how it is built: the part, the surface, the key and who hears it, where it stands with and without a dock, what is kept warm, and how the time from the key to the picture is measured. Read by the coordinator before code
- 2026-12-23T19:03Z The first trial of the two ways gave no figure, by a fault of the trial's own driver: a piece of the shell is started with a cleared environment, so the variables the trial needs never reached the program. The compositor's part of it compiles and the program starts. Repaired, and running again (gh-51414032524).
- 2026-12-23T19:19Z The trial's figures (gh-51414032524; a stand-in panel, headless, a hosted runner, 30 openings a round; from the key to the refresh that shows it). The panel that is always drawn is clearly better, so it is built:
  - Opening, median: mounted at the key 63 to 64 ms (worst 69), always drawn 17 ms, the next refresh.
  - The first opening: 158 to 726 ms against 17 ms.
  - Two letters typed at once: lost 24 times of 24 against kept 24 of 24.
  - The shell busy for 1.5 s: 1,463 ms against 17 ms.
  - Always drawn, the panel is ready 369 to 434 ms after the program's start. A key before that is remembered.
  - Not measured yet: a real screen, and the real panel with its icons.
- 2026-12-23T19:41Z Step 1, the compositor, is ready for both outside readers: branch kit/t972-compositor, 0a4aabc46.
  - Green on hosted run gh-51419695775 before the merge of kit/base-d3: build, 280 unit tests, clippy, 12 steps of the headless check with both renderers.
  - From the key to the screen: 17.2 and 17.3 ms at the median of 7, without a graphics card.
  - Not run: the other steps, x86_64, a real screen. The merge itself is in a run now, with T455's first landing on top.
- 2026-12-23T19:56Z The launcher's part had its first run (gh-51421731741): the compositor, the native module and the program built; the panel was never there, because the check's own data folder hid the graphics driver's files. Repaired in the check; the second run is going.
  - It now holds the panel that comes back for an app that did not open, and a script for the times with 40 and 500 apps.
- 2026-12-23T20:04Z Both outside readings of step 1 are in, with the coordinator's rulings on them: eleven repairs, a check for most of them, then one run of every step on both renderers. Started.
- 2026-12-23T20:24Z Step 1, the repairs after the two outside readings: written, with a check step of its own (`launcher_edges`) and first run on a hosted machine.
  - Found by the new check: every popup of a layer surface (the bar's menus too) was in the compositor's list twice, once from before it had its parent. So it was told twice that it is over, and one that was refused on the hidden panel came into the list all the same. Repaired in the same change.
  - Also seen: the 33 ms from the key to the screen with the real panel came from the check's rhythm. It pressed the key while the frame of the closing was still going to the screen. Measured again after a pause.
- 2026-12-23T20:37Z Step 1 with the repairs: kit/t972-compositor b1a60c025. Nine steps of the compositor's check pass on both renderers (gh-51430091232), and each repair that has a check was seen to fail without it.
  - The whole check, every step on both renderers, runs now (gh-51432525300).
  - From the key to the screen: 17 ms at the median, once the key does not come in the closing's own frame. That was the reason for the 33 ms, in the compositor's check at least; the real panel is measured again in its next run.
- 2026-12-23T20:57Z The launcher's part under our compositor, with the repairs: all five parts pass (gh-51432755619).
  - From the key to the screen 17 ms at the median and 18 at the most, with 40 and with 500 apps, without a graphics card. The first letter 44 and 52 ms, a later one 18 ms.
  - The panel is ready at the same time as the bar, 2.6 to 3.0 s after the compositor's start there.
- 2026-12-23T21:23Z Step 1 is in the fifth joint tree, as 963d87491 (the coordinator, 21:19Z). The whole check passed before that on both renderers (gh-51432525300).
  - Next: T455's first landing on top of it, then the launcher's part itself.
- 2026-12-23T21:32Z The launcher itself is ready to be read: kit/t972-framework 3f4ac9a6b, on T455's first landing and the fifth tree. Its five parts pass under our compositor (gh-51440409332).
  - Open: the image still builds the bar alone, so it has no launcher until its element builds the desktop's program; the panel's background is opaque for now; the first letter takes three frames without a graphics card.
- 2026-12-23T22:21Z On the hold's new head: the four small things of the reading, and the order of the first pictures.
  - The app's name has the cell's whole width.
  - The word that asks for the panel back names the opening that the app was started at.
  - The panel is made only once the bar's first frame is on the screen, as one thread draws both. A line in the part `launcher` holds it.
  - The five parts, the pictures and the order turned round run now.
- 2026-12-23T22:36Z Pushed on the hold's head: kit/t972-framework, with the launcher's five parts green on a hosted arm64 runner (gh-51452173486).
  - From the key to the screen: 17 ms at the median, 18 at the most, with 40 and with 500 apps.
  - "Task Manager" is whole in the pictures.
  - The bar's first frame is out before the panel is made; with the order turned round, that line fails.
  - It waits for the full run of the compositor's check on the head below it (T455).
- 2026-12-23T22:44Z Step 1, the compositor's half, is on main in d54e8c869.
- 2026-12-23T23:10Z On that head, one thing more, as the coordinator asked: a double click on an app in the launcher.
  - The second press falls on the window behind today, since the panel has gone. It takes the keyboard there, and the app opens behind. Now it reaches nothing, by the rule that a bar's double press has: half a second, and less than 4 points away. A press farther off or later counts as always.
  - Its checks run now.
- 2026-12-23T23:20Z Two rules are written and proven on a hosted runner, each a commit of its own.
  - The second press of a double click on an app in the launcher reaches nothing, nor does its release (gh-51460552815).
  - Escape is no typing: a dialog asked for right after it has the keyboard (gh-51460898120).
  - They are pushed once two repairs where T455 and T664 meet are in the head below.
- 2026-12-23T23:29Z Pushed: ee09c6e93 on kit/t972-framework, on T455's last head, with the double click and Escape.
  - The one full desktop run on it is under way (51463737468), and the launcher's five parts with its pictures.
- 2026-12-23T23:37Z The launcher's five parts pass on ee09c6e93 (gh-51463758999), and its pictures are the same as before.
  - From the key to the screen: 17 ms at the median, 18 at the most, with 40 and with 500 apps. The first letter's results are there after 39 and 40 ms, a later letter's after 14 and 15.
- 2026-12-23T23:42Z The full desktop run on ee09c6e93 is green: 158 of 158 steps, 0 failed (51463737468). With it T455, T1059, the double click and Escape are ready to land.
  - Above it are two small commits, a sentence on a page and a measured time.
- 2026-12-24T01:22Z Waiting for the coordinator to land it; nothing is left to do on this side. The tested head is ee09c6e93.
  - A trial merge onto today's main, on no branch: one conflict, in the list of changes, where both sides stay.
  - Main changed nothing in the compositor since the fifth tree. It did change the framework's window code (T820), and the launcher's five parts have not run with that yet.
- 2026-12-24T01:24Z In the sixth joint tree already, so nothing is to be merged from its own branch. The entry before this one had missed that.
- 2026-12-24T02:26Z The first real launcher is on main in 75fefd574: the desktop's own panel, opened by a key. From the key to the screen 17 to 18 ms with 40 and with 500 apps, without a card; kit run 51486420154 and desktop run 51480052883, read job by job (Linux arm64 and macOS). It reaches an image with the next pin.
- 2026-12-24T02:26Z checked: The key opens the panel with the field ready to type; Escape, the key again and a press outside close it
- 2026-12-24T02:26Z checked: The grid and the results show the real installed apps, and an app installed or removed while it is open appears or goes
- 2026-12-24T02:26Z checked: Return and a click start the app with the press's token, so that its window comes forward, and an app that cannot start says so
- 2026-12-24T02:26Z checked: A list on the screen never changes under a selection the person has moved (D175)
- 2026-12-24T02:26Z checked: Checks under our compositor, each seen to fail first
- 2026-12-24T02:26Z On main (f05e85419), with the same files as the trees that were tested.
  - One item is open: the times with a graphics card, with 40 and with 500 apps. They need the test PC, which is the coordinator's to run; asked.
- 2026-12-24T02:26Z Corrected: the times on the test PC are the base system's coordinator's to run, by the launcher's page. The kit coordinator is asked who sends the request.
- 2026-12-24T02:35Z The coordinator asked for one script that measures the launcher with a graphics card, with 40 and with 500 apps, in a session of the image. Writing it.
- 2026-12-24T02:40Z The script for a real screen is written: `kit/tests/bench/launcher_lab.py`, b2cdde1d8 on kit/t972-lab.
  - One command as root, one table for 40 and 500 apps. It presses a keyboard of its own, and takes away the apps it puts there.
  - Its trial runs on a hosted runner, under a compositor with no screen: a whole run, a signal, a kill, its own time limit, and apps that are not listed.
  - What that trial cannot reach is the kernel's keyboard and a real screen.
- 2026-12-24T02:52Z The first trial of the script for a real screen (gh-51493581902): a whole run takes 88 s, and its figures agree with those before.
  - One fault, in the script: ended by a signal in the middle of an answer, it took its apps away but left the panel open. Repaired in 62f05397c.
  - The second trial ends it at twelve different moments.
- 2026-12-24T03:05Z The second trial (gh-51495253646) found one more moment: ended while Command-Space was still down, the script could not close the panel. Repaired.
  - The next trial ends the script right before and right after each key that it presses or lets go, so that no moment is left to luck.
- 2026-12-24T03:22Z The script for a real screen is ready and with the coordinator: ae3087044 on kit/t972-lab.
  - Its third trial passed whole (gh-51497208325). It leaves nothing behind wherever it is ended: right before and after each of 22 key events, at 6 other moments, and at its own time limit.
  - Not tried anywhere yet: its keyboard, the change from root to the signed-in user, and a real screen.
  - Next: the base system's coordinator runs it on the test PC, and the figures go in the launcher's page.
- 2026-12-24T03:22Z blocked: the run of kit/tests/bench/launcher_lab.py on the test PC, by the base system's coordinator (the kit coordinator asks for it)
- 2026-12-24T06:36Z Read on the laptop's graphics card (desktop b6fe0bf4, 60 Hz, a frame is 16.7 ms), median / 95th percentile / most, with 40 and with 500 apps:
  - from the key to the panel on the screen: 26.3 / 31.5 / 31.7 and 25.1 / 33.1 / 35.3 ms;
  - from the first letter to its last change on the screen: 72.6 / 154.2 / 154.2 and 138.8 / 156.7 / 156.7;
  - from a later letter: 33.1 / 67.2 / 132.1 and 31.8 / 148.6 / 149.3;
  - the desktop's program at rest: 124 and 134 MB.
  - The opening is two frames. What still changes some 150 ms after a letter is not known: to be found, whether it is the results or something beside them.
- 2026-12-24T06:36Z Looking into what is drawn so late after a letter on a real screen: the results, their icons, or something beside them.
- 2026-12-24T06:37Z Read on the test PC's graphics card too (desktop b6fe0bf4, 2560 x 1440 at 60 Hz), median / 95th percentile / most, with 40 and with 500 apps. (That machine's times were taken out here on 2026-12-24: they are kept with its readings, not on the board.)
  - The first line is not to be used yet. A key comes at any moment of a frame of 16.7 ms, so the middle value should be 8 ms or more: the time that this card's driver gives for a refresh has to be looked at first. The letters say the same as on the laptop: something changes some 100 to 150 ms after them.
- 2026-12-24T06:39Z First answers on the figures from the two real screens, from the code and the figures; not proven yet.
  - What changes late after a letter is the results' icons. They are drawn at 22 points and the grid's at 48, so each is decoded again the first time its app is found, two at a time. The names are there before.
  - On the test PC the opening's time does not end at a refresh: that driver answers a page flip about 1 ms after the drawing. So no opening time is named for that machine.
  - Next: both are tried, the icons with a stand-in for the decoding helper, the flips with a short probe.
- 2026-12-24T06:39Z The late change after a letter is most likely the results' icons, not the results: the names are there first, and the icons at the results' size are decoded two at a time the first time an app is found. From the code and both outputs; to be proven on a hosted runner.
  - Two ways are compared: the grid's larger picture, scaled, until the right one is there; and the icons decoded ahead at rest.
  - On the test PC the time from the key to the panel does not end at a refresh of the screen: its graphics driver answers sooner after a pause. No opening time is named for that machine. Whether it does so for every frame is looked at next.
- 2026-12-24T06:46Z unblocked
- 2026-12-24T06:46Z Both real screens have been read, so nothing is waited for there any more. Two trials run on hosted runners:
  - what changes late after a letter, with four ways to draw a result's icon;
  - the probe for the page flips.
- 2026-12-24T06:52Z The probe for the page flips is ready and with the coordinator: it tells whether a screen's driver answers early only after a pause, or each time.
  - Tried whole on a hosted runner without a screen (gh-51529101840), and ended at four moments: it leaves nothing behind. Not tried yet: a real screen.
  - The trial of the results' icons is still running.
- 2026-12-24T07:05Z Why the test PC's opening time looked too good is settled, by a probe there. After a pause its driver answers the first change at once and not at the screen's refresh. From the second change on every answer keeps to the refresh, 59.9 a second.
  - So the compositor draws no more than the screen shows: nothing to repair there.
  - The panel is on the screen at the next refresh after the answer. That is within about 22 ms of the key, far inside the 100 ms asked for.
- 2026-12-24T07:05Z The probe ran on the test PC: its driver answers a page flip at once only after a pause. From the second change on, the answers keep to the refresh, 59.9 a second, none early.
  - So the compositor draws no more than the screen shows, and there is no task for it.
  - Each opening of the launcher is a first change after a pause. The time read is to the driver's answer; the refresh that shows it comes 1 to 16 ms later. So about 10 ms in the middle and 22 at the most, worked out and not measured.
  - The script for a real screen says it by itself now, and gives the results a time apart from their icons.
- 2026-12-24T07:09Z Proven on a hosted runner (gh-51530335653): what changes late after a letter is the icons alone. The names change once, 37 to 47 ms after the first letter; the icons go on until 155 to 203 ms with 500 apps.
  - The grid's picture, scaled, until the right one is there: helps 1 letter in 10, as the grid decodes only the page that is shown. It looks right at scale 1 and 2.
  - All icons decoded at rest: nothing is left to wait for, 48 ms instead of 177, with 500 apps.
  - Proposed to the coordinator: one size for the grid and the results, decoded at rest, up to the 16 MB that the store keeps. Waiting for the word before it is built.
- 2026-12-24T07:09Z The script for a real screen passed its whole trial again (gh-51530565023, 2e85a18f6 on kit/t972-lab): it gives the results and the last icon a time each, and says when a driver answers before a refresh can come. A run takes 124 s.
- 2026-12-24T07:09Z Decided on the late icons: each app's icon is decoded once, at the grid's size, while the desktop is at rest, and the results draw the same picture. In the trial the last change after a first letter came at 48 ms instead of 177 (500 apps), and no letter showed a stand-in. It costs at most 16 MB. It goes into the tree after the next one.
- 2026-12-24T07:11Z The coordinator's word: build "one size". Every icon is decoded once at the grid's 48 points, at rest, and the results draw the same picture; 16 MB at most.
  - Built on the next joint tree, on kit/t972-icons.
  - Measured with it: the processor's time of the real helper for 40 and 500 apps.
  - A new check: with 60 apps, the first picture of a letter's results has every icon.
- 2026-12-24T07:20Z The icons are read ahead, at one size: written on kit/t972-icons (9dedc2caa), not landed.
  - The store reads them while nothing shown waits, two at a time, each once, and stops at 16 MB. 19 unit tests pass; each of 13 rules taken away makes one fail.
  - The base's picture helper cannot run on a hosted runner: user namespaces are refused there (gh-51533687913). The launcher's check has a stand-in in its place. The real one's processor time becomes a row of the lab script's table.
  - Two hosted jobs run now: the launcher's check with five faults put in, and the lab script with a search for the cause of the late single times.
- 2026-12-24T07:23Z What reading all icons ahead costs, with the base's own picture helper: one run on the test PC (24 processors, idle), by the OS coordinator.
  - 40 apps: 0.28 s of one processor for PNGs, 0.45 s for SVGs. The limit set for this was 2 s.
  - 500 apps: 4.4 s, over 2.0 s by the clock.
  - Not measured on the laptop, whose processor is slower.
- 2026-12-24T07:35Z The launcher's check of its icons, on a hosted runner (gh-51534890473, arm64): it passes, four times of four, with 60 apps and a stand-in for the picture helper that takes 100 ms.
  - At rest each icon is read once, the shown page's first, two at a time; then nothing runs.
  - The first picture of a letter's results has every icon, for 22 results that no page had shown.
  - A new app has only its own icon read. While the panel is open nothing is read for what it does not show.
  - With the reading ahead taken out it fails: none of the 22 has its icon. Three other faults are seen too.
  - The run ended as failed because one fault of mine was not put in (its text is there twice). That one runs again now, with a sixth.
- 2026-12-24T07:46Z A gap in the launcher's check, found by the fault that was put in a second time (gh-51537257908): it did not see icons being read for apps that are not shown while the panel is open.
  - The cause: the panel was opened before that reading had begun, so there was nothing to stop. The product's own code was right.
  - Repaired (9a3d36e5f): the panel is opened twice, before the reading and in the middle of it. It runs now with three faults.
  - The lab script's own trial passes whole (gh-51534908206). The search for the late single times did not run in that job, by a mistake in my script; it runs again in two jobs.
- 2026-12-24T07:59Z The launcher's check, sharper by one more step (9957484ed).
  - It now sees icons read for apps that are not shown while the panel is open (gh-51538963683; four of four pass without the fault).
  - A second fault there, the reading that begins although the panel was opened, was missed: the check pressed the key before the program knew of the new scale. Repaired, and running again.
  - The late single times, at scale 2: one of 217 ms fell 0.13 s after a minute's start, which is the bar's clock. One of 384 ms did not. What I think of that one, not shown yet: at scale 2 only some 455 icons fit in the 16 MB, so with 500 apps the last ones by name are read when they are first found. A job that notes each reading runs now.
- 2026-12-24T08:08Z Two results, both on hosted runners.
  - The launcher's check of its icons is whole (gh-51540955091, at 9957484ed): four of four pass, and all three faults of the panel being open are seen. With the four of the first run, seven faults in all.
  - The bar's clock does make a letter look late (gh-51538178710, scale 1): typed 50 ms before a minute's start, its last change comes after 104 to 108 ms, four of four, against 57. Beside that no letter was late, of more than a thousand, with 40 and with 500 apps.
  - Still open: the one of 384 ms at scale 2 with 500 apps. The job that notes each reading is running.
- 2026-12-24T08:12Z The late times are explained, and the full run is started (kit run 51543074606, on 750536f49, with the base merged in).
  - Two causes are shown: the bar's clock at a minute's start, and the 16 MB limit. At scale 2 with 500 apps 455 icons fit; the first letter that found eight of the others ended at 454 ms, against 133 at the median, once (gh-51540827245). With 440 apps none is left out.
  - Not explained: four letters of 166 to 182 ms within 3 s of each other, in one pass of seven at scale 2 with 500 apps.
  - Which cause made the two single times of the earlier trial cannot be said: it kept no time of day.
  - Next: read the run, then hand the branch over.
- 2026-12-24T08:17Z The icons read ahead are read by the coordinator at 750536f49 and accepted, and merged into the ninth build. The limit of 16 MB stays: more than 455 apps at scale 2 is rare, and only the first look at the last ones is late.
  - Lands when the branch's own run and the build's run are read.
- 2026-12-24T08:35Z The icons read ahead are ready to be taken: kit/t972-icons at 750536f49.
  - Kit run 51543074606 on that head: every arm64 job and macOS pass. The x86_64 build was still running and is not read.
  - The launcher's part ran whole there, 73 s, the five checks of its icons included.
  - Two things are the coordinator's to accept: the reading begins after a wait of one second and not at a signal, and at scale 2 the 16 MB hold 455 icons.
  - Not measured yet: both real machines with this in the image, by one run each of the lab script.
- 2026-12-24T08:35Z Accepted by the coordinator as well: the reading begins one second after the apps are known. It decides only when it starts, and what is shown goes first at any time.
  - After it is on an image: launcher_lab.py once on the test PC and once on the laptop, by their coordinators.
- 2026-12-24T08:49Z Every app's icon is there in the launcher's first pictures: on main in a48d6d30f; kit run 51544126181 (arm64 and macOS) and desktop run 51544130785 (both processors), read job by job.
  - Left: launcher_lab.py once on the test PC and once on the laptop, when it is in an image.
- 2026-12-24T10:29Z blocked: The icons read ahead of the first picture are on main. What is left is one reading of the launcher's times on each machine, which needs an image with the tenth build (T1335 of the OS side).
- 2026-12-24T10:29Z blocked: Waits for an image with the tenth build (T1335 of the OS side): one reading of the launcher's times on each machine is left.
- 2026-12-24T10:29Z The x86_64 jobs of kit run 51543074606 have ended since: all pass, so the run is green whole, on both architectures and macOS. The branch is in the coordinator's next joint tree (kit/joint-i0).
- 2026-12-24T21:14Z The launcher was read once more on the test PC, by the OS coordinator, with the icons read ahead in the image. The figures go by message and stay out of the repository.
  - What the change was for is seen there: no letter waits for its icons any more, and 500 apps are no slower than 40.
  - The page keeps the laptop's times alone: kit/t972-page at 36e6d6ebb, not landed.
  - Left: one run of the lab script on the laptop.
- 2026-12-24T21:15Z The page with the laptop's times alone is taken into the coordinator's fourteenth tree.
  - What each frame after a letter changes becomes a task of its own, for a new agent.
  - Left here: one run of the lab script on the laptop, once it has an image with this.
- 2026-12-29T23:51Z blocked: Left: one reading of the launcher's times on a real computer, with a current image, together with the other readings on the test PC.
