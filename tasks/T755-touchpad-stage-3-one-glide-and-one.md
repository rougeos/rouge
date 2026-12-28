---
id: T755
title: Touchpad, stage 3: one glide and one scroll distance in every app
status: in-progress
owner: t369-scroll
area: kit
created: 2026-12-23
updated: 2026-12-28T02:40Z
blocked: Waits for the owner's trial on the laptop, the one open item. Everything else is on main; no agent is working on it.
---

## Goal

Stage 3 of the touchpad (D222; the design is desktop/compositor/docs/proposals/touchpad.md, section 10.1): the first stage a person feels.

The owner, 2026-12-23, answering T479: "Yes, build both".

- **One glide in every app.** After a flick the compositor glides for apps of other toolkits as it does for ours, and a finger put down stops it.
- **One distance.** A preset for each toolkit, kept in the compositor and applied to the touchpad only, so that the same movement of the fingers scrolls the same distance everywhere. The mouse wheel is not touched.

How a caught glide ends, as measured in T479: the stop at once, then the event that says fingers rest on the touchpad. GTK 3 ignores that event, so for its apps alone the stop is said 300 ms after the last movement. The page itself stands still at the touch in every app.

The engine takes its input from one small type, so that our own reading of the touchpad (stage 5) can feed it later without a change.

## Done when

- [x] The design's section 7.4 says what stage 2 found, in place of the ending it had
- [x] One place in the compositor says which toolkit a window belongs to and its preset, without a list of app names; an unknown one gets no correction, and that is said in the README
- [x] Headless checks: a glide in each toolkit's window follows ours and adds none of its own, a touch stops it, a key press ends it, and each toolkit's distance is within 5% of ours where it has one factor (Qt Widgets and GTK 3 as close as measured)
- [x] Our own apps scroll and glide exactly as before, by the checks that exist
- [ ] Tried on the laptop by the owner, and with one app installed from a store

## Log

- 2026-12-23T11:13Z started
- 2026-12-23T11:13Z Started. First the design's section 7.4 with what stage 2 found, on kit/t479-toolkits, then a proposal to the coordinator of how a window's toolkit is known without a list of app names. No code before their yes.
- 2026-12-23T11:18Z Section 7.4 is rewritten, not committed yet: writing it showed a gap in stage 2's result.
  - The check had recognized Chromium by its program's path, which holds the app's name, not by a library. Chromium's engine is linked into the program, so there is no library to go by, and every Electron app names that program differently. What was recognized for Electron was not recorded.
  - So 'the toolkit is known from its libraries' holds for GTK, Qt and Firefox, and is not shown for Chromium and Electron, whose distance is the furthest off (12).
  - One remote job now lists what each program has mapped, with Electron's program renamed. It also tries what 7.4 left open: a glide ended by a key or by the pointer moving, one that runs out in GTK 3 and Electron, and GTK 3's factor at four window heights.
- 2026-12-23T11:42Z Section 7.4 and the write-up are on kit/t479-toolkits (46f5114fa, [skip ci]), ready to land, with new measurements from the arm64 build machine. No product code yet: how a toolkit is known is proposed to the coordinator.
  - Chromium and Electron map the engine's own data file (chrome_100_percent.pak), also with Electron's program renamed. So no app's name is needed. This corrects stage 2, whose check had matched Chromium's program by its path.
  - Our glide ended by a key: with the stop at once every toolkit but Qt glides on by itself; with the stop after 300 ms none does (4 tries each).
  - Ended by the pointer moving during those 300 ms: Chromium and Electron still glide (4 of 4), the others do not. Open for a mouse.
  - A glide that runs out: GTK 3 and Electron add nothing to speak of (18 points at most).
  - GTK 3's factor follows the height of what scrolls: 3.4, 5.0, 6.3 and 7.9 at 200, 350, 500 and 700 points.
  - Not run on the remote machine: it had 14 GB free and a run needs 15.
- 2026-12-23T11:45Z The coordinator said yes to how a toolkit is known, with conditions; the code starts on kit/t755-one-scroll.
  - The files a client's process has mapped are read once, on a thread of its own, at its first window. That window's first configure waits 100 ms at most; a late answer means unknown for good. The mark is a file's name, never its folder.
  - To show: what this costs the first window of our own apps against today, and one app in a sandbox whose files are under other paths. Beside the rule: an app can only lie about itself, and only its own scrolling changes.
  - An unknown toolkit, and an app with both Qt libraries, stay exactly as today.
  - GTK 3's factor by the window's height, held between the two ends measured (3.4 and 7.9).
  - A glide ends as at a touch when the touchpad itself moves the pointer. For a mouse, endings are tried on Chromium first.
- 2026-12-23T12:41Z The distance half and the glide are written on kit/t755-one-scroll, not pushed yet; the checks on real toolkits are next.
  - The toolkit is known from the files the app's process has mapped, before its first window opens. Checked with stand-ins on both renderers: each toolkit's scroll is divided by its factor, a mouse wheel is untouched, and an unknown app gets what it got before.
  - What that costs a window's opening: 0.1 ms becomes 0.3 ms for a small program and 0.8 ms for one with 300 libraries (medians of 100, on a loaded arm64 build machine). A program that cannot be read holds its own window back 100 ms and nobody else's.
  - The glide's curve and the rule for which lifts glide are a small crate of plain arithmetic, desktop/touchpad/glide. It passes the framework's own recorded cases: 80 lifts and 22 flicks.
- 2026-12-23T14:17Z Both halves are written and pushed: kit/t755-one-scroll at 21f318ecb, on top of T609's branch, which lands first.
  - Headless, on both renderers: a flick glides 681.4 points in GTK 4, GTK 3, Firefox and Chromium stand-ins, against 681.5 in our own apps. A touch, a key, the pointer and a window that opens over it each end it with nothing added. 0 failed; 211 unit tests.
  - On the real toolkits (arm64): a stroke for 100 points moves 100 in GTK 4, GTK 3 at four window heights, Qt Widgets, Firefox, Chromium and Electron. After a flick they glide as far as ours, and none adds a glide of its own.
  - Qt Quick moves 88 of 100, because it drops the first three frames of each stroke. That is outside the 5% asked for, so the third item stays open.
  - Known in a sandbox made with bwrap, as Flatpak's are: all seven. Flatpak itself was not run.
  - Changed on the way: Firefox glided on by itself in 2 of 9 tries when a touch ended the glide at once, so it now gets the 300 ms wait that GTK 3 has: none in 24.
  - Left: the framework's own scroll checks in a workflow run, then the laptop.
- 2026-12-23T14:17Z checked: The design's section 7.4 says what stage 2 found, in place of the ending it had
- 2026-12-23T14:17Z checked: One place in the compositor says which toolkit a window belongs to and its preset, without a list of app names; an unknown one gets no correction, and that is said in the README
- 2026-12-23T14:25Z The coordinator read 21f318ecb whole and accepted it; both workflow runs are on it.
  - Qt Quick's 88 of 100 is accepted, to be said in the table with its reason. A mouse that moves over the window goes on ending nothing.
  - Two fingers stop a glide in every app, as the owner tried and found right in our own. In our apps, read in the renderer's source: exactly two resting fingers stop it, and so does a button, a wheel or a key that scrolls. One finger does not, resting or moving the pointer, nor do three.
  - So the ending for a touchpad that moves the pointer goes away again. It is written, not pushed while the runs go, and is being tried on the seven toolkits first.
- 2026-12-23T14:31Z Read by the coordinator: desktop run 51354134611 on 21f318ecb, 3,173 lines, 0 failed. The framework's run 51354142111 is going. It lands after T609.
- 2026-12-23T14:51Z On it again after the sessions were stopped. The two-finger ending is written and checked but for one toolkit, Electron, which runs again now.
  - Nothing is pushed while the framework's run is being read.
- 2026-12-23T14:55Z The two-finger ending is committed on kit/t755-one-scroll (de5d81b7f), not pushed: it goes in with the next head, once T609 is on main.
  - Tried on the seven toolkits, 4 tries each: one finger that rests, and one that then moves the pointer over the window, leave the whole glide; two fingers stop it. None adds a glide of its own.
  - Headless, on both renderers: a line each for a mouse, for one finger that rests and moves the pointer, and for three fingers. glides, holds and scrolling: 0 failed.
  - In our own apps: that one resting finger lets the glide go on is checked by the framework's run (hold.one). That it also goes on when the finger then moves the pointer is read in the renderer's source, not run.
  - The framework's run 51354142111 on 21f318ecb: every scroll, flick, hold and lift line passed. Two lines failed, both about a window's first content (first-content, gpu); the coordinator has them looked at.
  - The third and fourth items stay open until the next head's runs are read.
- 2026-12-23T16:18Z T609 is on main, so main (46d500b7d) is merged into kit/t755-one-scroll, on this machine only so far.
  - The branch adds the same lines over main as it did over T609. The two conflicts were the list of steps in the headless check and one renamed function.
  - It is being built, with the unit tests and the headless steps it touches; then it is pushed for both workflow runs.
- 2026-12-23T16:25Z Pushed: kit/t755-one-scroll at f352aa3d1, with main (46d500b7d) and the two-finger ending in it. It waits for both workflow runs, which the coordinator starts.
  - Checked on the merged tree: clippy clean, 238 unit tests, and the 13 headless steps it touches on both renderers, 561 lines, 0 failed.
  - Left: the runs' readings for the third and fourth items, then the laptop.
- 2026-12-23T16:35Z Waiting for both workflow runs on f352aa3d1, which the coordinator has started. Nothing is pushed meanwhile.
- 2026-12-23T16:53Z Desktop run 51382604386 on f352aa3d1: green, the coordinator reads it. The framework's run on the same head is still going, so nothing is pushed yet.
  - Tonight's batch (main at 829a6291c) is merged on this machine and is being built and checked. One thing changed in it: main now keeps each client's process itself (T511), so the branch's own copy of that number is gone and the toolkit is read by main's.
- 2026-12-23T17:00Z Tonight's batch is merged and committed (c7dcb22cd), not pushed: the framework's run on f352aa3d1 is still going.
  - Checked on the merged tree: clippy clean, 258 unit tests, and 14 headless steps on both renderers, 667 lines, 0 failed.
- 2026-12-23T17:05Z checked: Headless checks: a glide in each toolkit's window follows ours and adds none of its own, a touch stops it, a key press ends it, and each toolkit's distance is within 5% of ours where it has one factor (Qt Widgets and GTK 3 as close as measured)
- 2026-12-23T17:05Z checked: Our own apps scroll and glide exactly as before, by the checks that exist
- 2026-12-23T17:05Z The coordinator read both runs on f352aa3d1: desktop 51382604386 and the framework's 51382598022, 0 failed. In our own apps two resting fingers stop a glide within 2 frames, one leaves it going, and a short flick goes as far as before.
  - Pushed with tonight's main merged: c7dcb22cd. The coordinator lands it with the next joint tree. Left: the laptop.
- 2026-12-23T17:18Z A program with GTK 3 only for its title bar was taken for a GTK 3 app: SDL's programs load libdecor, which maps it (seen in ScummVM's list by the agent of T876). Its scroll would have been divided by 3.4 to 7.9.
  - GTK 3 no longer counts beside libdecor or SDL: such a program is unknown and its scroll is sent as it is. 18a3ac1a3, one commit on c7dcb22cd, for the next joint tree.
  - Checked: clippy clean, 259 unit tests with a new one for this, and the scrolling and toolkits steps on both renderers, 145 lines, 0 failed. No SDL program was scrolled.
- 2026-12-23T17:22Z Correction: the framework's run 51382598022 has not ended. Its arm64 and macOS jobs are green and were read by the coordinator; four x86_64 jobs (behaviour 1 to 3, unit-pictures) began at 17:10 UTC and still go. I wait for them.
- 2026-12-23T17:26Z The framework's run 51382598022 has ended: 0 failed, x86_64 included (3,845 lines passed there, read line by line).
  - On x86_64 the touchpad's own parts (hold, flick, scroll-points) were not judged: that run builds our compositor for arm64 only. So "our own apps glide as before" is shown on arm64, and on x86_64 by nothing yet.
- 2026-12-23T18:08Z Landed on main in 171946f81's train. What the open items name is left.
- 2026-12-23T19:48Z blocked: Waits for the owner's trial on the laptop, the one open item. Everything else is on main; no agent is working on it.
- 2026-12-24T04:57Z The coordinator asks why KCalc counts as unknown, so that its finger scrolling is not divided: one app, or all of KDE's.
  - One hosted job reads what eleven Qt apps from Flathub have open, and how far a finger moves their content. It answers a question for T251 too.
- 2026-12-24T05:23Z KDE's apps read as "unknown": it is a kind, not KCalc alone (hosted job gh-51514729584, arm64)
  - KDE's Breeze style links Qt Quick itself, so a plain widgets app has both libraries open: KCalc, Kate, Okular, Gwenview; Dolphin has QuickWidgets too
  - QML apps (Filelight, KClock, Elisa) have libQt6QuickControls2.so as well; the widgets apps do not
  - proposed rule, no code yet: widgets and quick without QuickControls2 and without QuickWidgets count as Qt Widgets; the rest stays unknown
  - not measured: how far a finger moves these apps. The job ran without the compositor's test input, so no scroll reached any app; a second job is asked for
- 2026-12-24T05:23Z The coordinator accepts the reading and asks for the number: one more hosted job
  - the finger's distance in Kate or Okular, Dolphin, one QML app and one plain widgets app beside them
  - the rule for KDE's widgets apps is written on kit/t755-breeze, and Kate or Okular measured again with it; dropped if the number says otherwise
- 2026-12-24T05:27Z The rule is written on kit/t755-breeze, not committed yet; the job that measures it runs (gh-51517779805, arm64)
  - eight real apps, from pictures, with today's program and with the rule built in
  - beside them a small Qt probe that says its own scroll position, in Qt's plain style and in KDE's, so that the picture method has something to be checked against
- 2026-12-24T05:42Z Measured: how far 100 points of a finger move the content of KDE's apps (hosted job gh-51517779805, arm64, Flathub, KDE's runtime 6.11)
  - today: Kate 420, Okular 1200, Gwenview 1260, Dolphin 839, Elisa (written in QML) 600; Ark, which we already divide, 90
  - with the rule built in: Kate 70, Okular 200, Gwenview 209; the others as before
  - a plain Qt scroll area in KDE's style, which says its own position: 600 today, 100 with the rule. The pictures gave the same numbers as it did
  - no number for KClock: its page of time zones did not open, and nothing else in it scrolls
  - the rule stays; next: its texts, the commit and a full run of the head
- 2026-12-24T05:43Z The rule is committed on kit/t755-breeze (5e73230fb), with unit tests, the headless check's cases and the numbers in docs/toolkits.md
  - the full run of the compositor's checks is started on that head: 51520037534
- 2026-12-24T05:57Z kit/t755-breeze is ready for the coordinator's reading (5e73230fb)
  - the full run of the compositor's checks on it is green: 51520037534, arm64, 5,482 pass, 0 fail
  - Dolphin goes 8 times too far and could be told by its files; Elisa, written in QML, goes 6 times too far. Neither is built
  - not tested: a flick in these apps, which now get the compositor's glide; a real touchpad; x86_64
- 2026-12-24T05:58Z Read whole by the coordinator with run 51520037534 (arm64: 5,482 pass, 0 fail; x86_64 not run) and merged into the next batch: KDE's apps of widgets are known although their style opens Quick's library too. For 100 points of a finger Kate goes 70 (420 before), Okular 200 (1,200), Gwenview 209 (1,260). Next, in one job: a flick in Kate and Okular, and Dolphin (839 today).
- 2026-12-24T05:59Z 5e73230fb is accepted and goes into the next tree. The coordinator asks for one more job:
  - a flick in Kate and Okular with our glide, against Ark and the plain probe: how far, how it ends, and whether the app coasts on its own after ours
  - a rule for Dolphin (Quick inside widgets, but no Quick controls and no web engine), measured beside a browser of widgets that shows Qt's web pages
  - Kirigami's apps get a task of their own
- 2026-12-24T06:03Z The job for the flick, Dolphin's rule and Qt's web pages runs (gh-51523046694, arm64)
  - where a page is during the glide is read from pictures, placed on a map of the page's own rows
  - compared with our glide's own curve: how far, when it ends, a step back, anything after it
- 2026-12-24T06:19Z Measured: a flick in KDE's apps with our glide, and Dolphin's rule (hosted job gh-51523046694, arm64)
  - the same flick moves our apps' content 1,042 points; the plain probe 1,041, Ark 936, Kate 728, Dolphin 1,460, Okular 2,083, Gwenview 2,185: each its own distance times the glide
  - all six end as the glide does, with no step back, and none coasts on its own after it, nor when two fingers catch it
  - Dolphin with the rule: 139 for 100 points, 839 before
  - Qt's web pages (Falkon, a browser of widgets) go 600 for 100 today and would go 100 with the 6; they are told from Dolphin by the web engine's library
  - next: the texts, the commit, a full run of the head
- 2026-12-24T06:19Z Dolphin's rule and the flick's numbers are committed on kit/t755-breeze (76124e4c2); the full run of the compositor's checks is started on it: 51525470831
- 2026-12-24T06:34Z kit/t755-breeze is ready for the coordinator's reading again (76124e4c2)
  - the full run of the compositor's checks on it is green: 51525470831, arm64, 5,482 pass, 0 fail
  - open, for the coordinator: whether Qt's web pages get the 6 as well, after a flick is tried in one
- 2026-12-24T06:36Z Dolphin's rule is accepted at 76124e4c2 and in the next tree (00f37ad95). The flick is right in Kate and Okular as it is: one glide, no jump.
  - Qt's web pages (a sixth of the distance, with our glide) are a later step, with the KDE apps written in QML: T1267.
- 2026-12-24T06:36Z 76124e4c2 is read and merged by the coordinator. Qt's web pages go to T1267 with the QML apps. Nothing of this part is open.
- 2026-12-24T07:44Z KDE's apps of widgets and Dolphin are on main in 6fda0017b and 67e50127c; kit run 51534947132 and desktop run 51534951840, read job by job. Left: the owner's trial on the laptop.
- 2026-12-28T02:40Z From the Mac work: slow and exact movements of the pointer may feel faster here than on a Mac. To be compared by hand when the touchpad is next tried on the laptop.
