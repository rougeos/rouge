---
id: T2200
title: Desktop: the system menu at the bar's start
status: in-progress
owner: t2200-system-menu
area: kit
created: 2026-12-27
updated: 2026-12-28T22:30Z
blocked: Waits for the trial on the image with the 64th build (tonight), and for the owner's look at the menu.
preview: canvas kit/t2200-menu: System menu and the end of a session
---

## Goal

The owner, 2026-12-22, on the menu bar (T430): "We'll need an equivalent of the Apple menu all the way to the left."

The mark for it is in the bar since then and opens nothing. So today nobody can restart, shut down, sleep or sign out from the desktop.

What it stands on is on `main`: a menu that opens out of the menu bar (T879), and the base's one call to sign out, restart and shut down (T878, `os/services/leave`).

What the menu holds was asked in T430 and is still open (D210, "Still open"). It is asked in one design round, with real rows:
- the menu itself;
- the question before a session ends, when an app has unfinished work or another person is signed in (T933, D422);
- the key that opens the first menu from anywhere (T1790).

A row that does nothing yet is not drawn.

## Choice

**The menu behind the mark at the far left, and what happens when you restart.** Today the mark opens nothing, and nobody can restart, shut down or sign out from the desktop.

Open Preview shows a small desktop with the menu in its bar. The buttons under it change what is going on: nothing unfinished, one app at work, several, somebody else signed in. Then choose Restart, Shut Down or Sign Out in the menu.

**The menu:** About This Computer, Settings, Lock Screen, Sleep, Restart, Shut Down, Sign Out. A row whose window does not exist yet is left out until it does.

**When it asks.** With nothing unfinished, it acts at once, with no question. It asks only when an app is in the middle of something, such as copying photos: Wait lets the computer restart by itself once the app is done, and the bar shows that it is waiting. With somebody else signed in it asks for an administrator, as you decided, and says no more than "Marie is signed in".

**How apps end.** The desktop first closes every window, as if you had pressed its close button. So an app of another maker can still ask whether to save a letter. Today such an app is simply ended, and the letter is lost.

**The key.** Control-Escape opens this menu from anywhere, also over a full screen app. The arrows go through it, and Escape puts the cursor back where it was. Two other keys would do: Control-F2, which macOS uses for this, or a tap on the Command (Windows) key alone, which people from Windows know from their Start menu. I picked Control-Escape because it opened the Start menu before there was a Windows key, it is on every keyboard, and nothing opens by accident.

On this Mac the preview may not get Control-Escape; Control and the period do the same there.

1. Yes, as drawn
2. Yes, but always ask before Restart and Shut Down
3. Yes, but another key (say which)
4. Not yet, see my note

Lean: 1

## Answer

- 2026-12-28T06:00Z option 4: Not yet, see my note

## Thread

- 2026-12-28T06:00Z owner: Let's match the macOS order (Lock Screen with sign out, Sleep with Restart/Shut down).
- 2026-12-28T06:01Z agent, iteration 1: The menu is in macOS's order: Sleep with Restart and Shut Down, Lock Screen with Sign Out
  - Open the menu at the left: three groups. About and Settings stay together at the top (macOS has a line between them; say if you want it too)
  - your turn: yes, or what to change, also for the question before a session ends and for the key
- 2026-12-28T06:02Z agent: To see the new order, close the preview and press Open Preview again
- 2026-12-28T06:18Z owner: Good. Ship it!
- 2026-12-28T06:18Z agent: Thank you: the design is settled as it stands. Making it work on a real computer and checking it comes next; the coordinator decides when it lands

## Done when

- [x] The desktop's program can sign out, restart, shut down, sleep and lock, each by one call of ours, with a stand-in for the checks; every answer of the base's service has its own case
- [x] The owner has said yes to what the menu holds, to the question before a session ends (T933) and to the key that opens it (T1790)
- [x] On an image: each row of the menu does what it says, by the pointer and by the keyboard alone, and a screen reader hears each by its name

## Log

- 2026-12-27T21:25Z assigned: t2200-system-menu
- 2026-12-27T21:27Z started
- 2026-12-27T21:27Z Read the brief, the three tasks, the leave service's page and the code around the bar. Writing the plan for the coordinator.
- 2026-12-27T21:27Z Plan sent to the coordinator. Found: no Settings or Task Manager window exists yet, so the menu draws no row for them; the compositor does not yet lock before a sleep.
- 2026-12-27T21:28Z Plan accepted by the coordinator, with changes. Step 1 begins, step 2 beside it.
  - Sleep is a request of the system helper's to the login service, not a started program. It locks first, and sleeps after 3 s even if the lock has not said so.
  - The unfinished-work list is read by the helper; an app is told by its process.
  - Two findings:
  - No Settings, Task Manager or Software window exists on main yet, so a built menu draws no row for them.
  - Today nothing asks an app to close politely before the session ends: an app that cannot say it has unsaved work (a sandboxed or foreign one) is ended with SIGTERM. Step 2 draws the answer: ask its windows to close first.
  - The compositor does not yet lock before a sleep (a lid closed wakes unlocked). That is a piece of its own, which the coordinator starts.
- 2026-12-27T21:36Z Step 1 is written on kit/t2200-leave (5dbf7d619): the calls that end a session, sleep (locked first), the order to lock, and the unfinished-work list read by the helper.
  - Local: the node tests pass; 7 faults put back, each caught.
  - Hosted job gh-52175071129 runs the Rust, the helper's checks, the types and 6 faults in the helper.
- 2026-12-27T21:42Z Step 2 is drawn on kit/t2200-menu: the menu, the question and the wait, over a desktop with two windows.
  - Pictures come from a hosted job (gh-52175500421), looked at in light and dark; the wording was then made plainer.
  - No checks for the look before the owner's yes.
- 2026-12-27T21:49Z Step 1 is ready for review: kit/t2200-leave at a9cbe015e.
  - Hosted job gh-52175071129: 350 node tests, the types, the Rust tests and the session checks pass; five of six helper faults caught.
  - The sixth, another account's work counted, was not: a check was added, and gh-52176191296 shows it red with the fault and all green without.
  - Step 2 is drawn on kit/t2200-menu at 8c6ff3d92 and waits for the coordinator's look.
- 2026-12-27T21:49Z Found on the way (T2213): the image builds the framework's module without the part that lets a menu open out of the menu bar. The base's coordinator is asked to switch it on; the menu's look on an image waits for that build.
- 2026-12-27T21:58Z Looked at the drawing's 24 pictures. The menu, the waiting item in the bar and the cover stand.
  - Sent back before the owner's round: with someone else signed in the question asks for an administrator's password, as D422 says; apps with their own icons; titles that say what is so where nothing can be answered; what "Finish First" does in words.
- 2026-12-27T21:59Z Step 1 read whole and accepted, with one repair: an app's own weak hold does not stop its person's sleep, so it must not be named as the cause.
  - The base is asked two things before the closing of windows is built: a call that says whether it would, and how long an administrator's yes may wait.
- 2026-12-27T22:01Z Agreed with the base how an end of the session goes: it is prepared first, on a connection that stays open, so that every refusal is said before a window has closed; closing the connection cancels it; ten minutes at most.
- 2026-12-27T22:11Z Design round redrawn after the coordinator's look: kit/t2200-menu at f698e6ba5, pictures of every state in light and dark from hosted job gh-52178627073. Sent to the coordinator for a look before the owner sees it. The check of the dialog with one button is still running.
- 2026-12-27T22:13Z Check of the dialog with one button (hosted job gh-52178736959, f698e6ba5): 0 failures clean; with Escape unwired, the Escape check fails and no other. The Return and no-Cancel checks have not been seen to fail.
- 2026-12-27T22:35Z kit/t2200-menu at f4a157798: the approved icons in the entry, and the key shown in it (Control-Escape, with Control and the period as a stand-in). In headless Linux it opens the menu from the letter, the arrows move, and Escape or the same key gives the keyboard back (gh-52181524192, 0 failures). Not tried on a Mac. Sent to the coordinator for the round's text.
- 2026-12-27T22:36Z preview: canvas kit/t2200-menu: System menu and the end of a session
- 2026-12-27T22:36Z asked: **The menu behind the mark at the far left, and what happens when you restart.** Today the mark opens nothing, and nobody can restart, shut down or sign out from the desktop. Open Preview shows a small desktop with the menu in its bar. The buttons under it change what is going on: nothing unfinished, one app at work, several, somebody else signed in. Then choose Restart, Shut Down or Sign Out in the menu. **The menu:** About This Computer, Settings, Lock Screen, Sleep, Restart, Shut Down, Sign Out. A row whose window does not exist yet is left out until it does. **When it asks.** With nothing unfinished, it acts at once, with no question. It asks only when an app is in the middle of something, such as copying photos: Wait lets the computer restart by itself once the app is done, and the bar shows that it is waiting. With somebody else signed in it asks for an administrator, as you decided, and says no more than "Marie is signed in". **How apps end.** The desktop first closes every window, as if you had pressed its close button. So an app of another maker can still ask whether to save a letter. Today such an app is simply ended, and the letter is lost. **The key.** Control-Escape opens this menu from anywhere, also over a full screen app. The arrows go through it, and Escape puts the cursor back where it was. Two other keys would do: Control-F2, which macOS uses for this, or a tap on the Command (Windows) key alone, which people from Windows know from their Start menu. I picked Control-Escape because it opened the Start menu before there was a Windows key, it is on every keyboard, and nothing opens by accident. On this Mac the preview may not get Control-Escape; Control and the period do the same there. (1: Yes, as drawn; 2: Yes, but always ask before Restart and Shut Down; 3: Yes, but another key (say which); 4: Not yet, see my note)
- 2026-12-27T22:37Z Plan for closing windows before a session ends sent to the coordinator (read in the compositor's record.rs, restore.rs, decorations.rs, apps.rs; nothing built). The library's part (Menu's openRequest, the dialog with one button, with checks) waits for the coordinator's word that step 1 is on main.
- 2026-12-27T23:27Z kit/t2200-end (from the forty-sixth's commit) at 1abcfd90c: the dialog with one button and Menu's openRequest, each with its check (a new part menu-key). Its full run and a hosted job with faults are going.
- 2026-12-27T23:39Z The posted round is at 02e9bf9d1: the titles of an end that cannot happen or failed are shorter, since one did not fit its line. Drawn off screen (gh-52188997758); nothing else changed.
- 2026-12-27T23:41Z kit/t2200-end at 1abcfd90c: with faults put back (gh-52188091859, clean run 0 failures) the checks of the one-button dialog and of the menu's key have each been seen to fail, but the one that no menu is there before the key. Escape needs both its routes cut. The branch's full run 52188059998 is still going.
- 2026-12-27T23:55Z Step 1 is on main with f92f43261: the calls to sign out, restart, shut down and sleep, each answer with its own case, with a stand-in. The whole run 52187839185 was read job by job on both processor types and macOS, with none red.
  - Nothing has met the real login service yet. The menu itself waits for the owner's answer to the round.
- 2026-12-27T23:57Z To build into the client with the menu (from the base, T2221): a first call whose connection ends with no reply is "not known". Nothing is sent again by itself; the time in the service's README is waited out from the call, and then the person is offered to try again.
  - The same holds after "ready", once the call is sent. Before the call is sent, an ended connection means that nothing was begun.
- 2026-12-28T00:00Z Library part (dialog with one button, menu opened by a key) repaired after review: kit/t2200-end at 460063201.
  - Escape leaves a switched-off lone button alone; a menu mounted with a pending request stays shut; the redundant isCancel is gone.
  - Hosted job gh-52190599225: tsc, dialog-choice, menu-key, dialogs, dialog-height, 0 failures; each of three faults seen red. The full run 52188059998 passed on 1abcfd90c, before these repairs.
- 2026-12-28T01:02Z The dialog with one button and the menu that a key opens are on main with 1df86d3c0. The whole run 52196525433 was read job by job on both processor types and macOS, with none red; the desktop's own run 52194160182 too.
- 2026-12-28T01:13Z The library part is on main in the forty-seventh (1df86d3c0). The design branch kit/t2200-menu stays at 02e9bf9d1 without main merged while the owner's preview runs from it; main is merged at the next step after the owner's answer.
- 2026-12-28T03:06Z priority: high
- 2026-12-28T06:00Z answered: option 4 (Not yet, see my note)
- 2026-12-28T06:01Z Owner, in the thread (2026-12-28): "Let's match the macOS order (Lock Screen with sign out, Sleep with Restart/Shut down)." Done: About, Settings | Sleep, Restart, Shut Down | Lock Screen, Sign Out.
- 2026-12-28T06:07Z The reordered menu drawn off screen and looked at, light and dark: as macOS orders it (hosted job gh-52236247795, d7a7cc086; types pass).
- 2026-12-28T06:18Z Owner, in the thread (2026-12-28T06:18Z): "Good. Ship it!" The design is right: the menu in macOS's order, the question before a session ends, windows closed first, Control-Escape.
  - Entry "System menu and the end of a session" (Desktop/Menu bar), kit/t2200-menu at d7a7cc086.
  - The design only: nothing on an image does this yet, and no checks of the menu are written.
- 2026-12-28T06:25Z First hand-in begun on kit/t2200-menu: main merged (9b2ec1e0b); the menu offers Sleep and Lock Screen by the desktop's own calls (aaa4c6750). About This Computer is left out: Settings has no window yet. A refused sleep says nothing until the dialog of the second hand-in. Check job gh-52239191020 runs.
- 2026-12-28T07:04Z priority: cleared
- 2026-12-28T07:10Z The menu's Sleep and Lock Screen are checked in a headless session (gh-52244453796: rows and the lock's order pass; with a fault put back both turn red). Draft translations in seven languages. Next: Control-Escape in the compositor.
- 2026-12-28T07:13Z Control-Escape written (c76207901): desktop/compositor/src/menu_key.rs gives the bar the keyboard and then the key, back after 250 ms with no menu; piece line `menu =`. Check job gh-52245878317 (compositor only, with two faults); not yet tried with the real bar.
- 2026-12-28T07:16Z Coordinator's split: the menu without its key is on kit/t2200-first (3339289e6, main 651375f88 merged), its full run going. The key is on kit/t2200-key (c6e3f380a), with a check that drives the desktop's program under our compositor; job gh-52246330266.
- 2026-12-28T07:31Z Run 52246093281 of the menu without its key: unit and clean-install red from the canvas importing a battery hook that moved on main, plus the dialog file's name and two unlisted white text colors in unit. Repaired (fcadd4452, on kit/t2200-check); plain tests and the catalog check pass locally; type-check and canvas snapshot run as hosted job gh-52248509836. Waiting for the run's other jobs before one push.
- 2026-12-28T07:34Z Key into the menu bar, first job (gh-52246807753): the compositor's ten checks pass and both put-in faults go red (5 and 2). The real-bar check did not run: the piece's program does not get the inspect socket's variable, and clippy refused one conversion. Both repaired, the first piece's repair and main merged into kit/t2200-key; second job gh-52248923207.
- 2026-12-28T07:36Z Repair of the first piece checked (hosted gh-52248509836: type-check, 1533 plain tests and the canvas snapshot pass) and pushed with main to kit/t2200-first, 78ea717fa; its full run started.
- 2026-12-28T07:48Z With the real bar, Control-Escape opens the menu and Escape gives the window the keyboard back (gh-52248923207); the second Control-Escape left the menu open, because the menu claimed Escape without a modifier only. The menu now takes Control-Escape as Escape (one line in menuList, with a change entry); third job gh-52250883342.
- 2026-12-28T07:56Z The first piece (the menu with Sleep and Lock Screen, without the key) is ready to land: kit/t2200-first 78ea717fa, run 52249313849 passed (arm64; x86_64 and macOS not run: nothing of theirs changed). Sent to the coordinator.
- 2026-12-28T07:58Z The coordinator accepted the first piece (kit/t2200-first 78ea717fa) for the 54th build. Next: the key as its own piece, then the second half.
- 2026-12-28T08:02Z Key into the menu bar: hosted job gh-52250883342 passes (CLI, clippy, pieces tests, the compositor's checks, three checks with the real bar) and both put-in faults turn red. Main merged and pushed to kit/t2200-key (bbc3015b3); full run started. Not in it yet: ending a choice of the app switcher (T2208, not on main).
- 2026-12-28T08:22Z Key branch: main with the switcher and the new session rules merged; a case added that Control-Escape while an app is being chosen ends the choice and opens nothing (the switcher's modifier is held, so the key is not the menu's). Job gh-52255932219. The earlier full run on the key (52252783572) passed before this merge. Second half started on kit/t2200-ending: the client for Prepare and the call on the same connection, with five cases against a stand-in; two put-in faults made them fail.
- 2026-12-28T08:58Z The key is ready to land: kit/t2200-key c98a483bd. Kit run 52258274443 and compositor run 52258278477 (arm64 and x86_64) passed. Both started by hand, since the last push brought only docs from main.
- 2026-12-28T09:01Z Coordinator: the key (c98a483bd) goes into the next train; the piece line in the base's launcher element is left to OS. Sent the coordinator the closing order for the second half; the compositor's part waits for that answer.
- 2026-12-28T09:04Z Second half, compositor: written on kit/t2200-close (closing.rs, piece line 'ends = yes', the feed's end order and what is left), with a check step and three faults; job gh-52262330318 runs.
- 2026-12-28T09:16Z The first piece (the menu's rows, Sleep and Lock Screen) is on main with 934a62375. The key, Control-Escape, is in the next build's trial (kit/joint-55a).
- 2026-12-28T09:30Z Closing, the compositor's part: job gh-52264645955 passes (clippy, unit tests, the step closing with 14 checks) and four put-in faults turn it red (no press needed, a dialog sent close, the feed not looked at, the apps counted from the windows left). The check found one real fault first: an asked app's later window stopped counting once its first had gone. Main merged and pushed (kit/t2200-close 3a835bf85); full runs started.
- 2026-12-28T09:49Z Full runs of the closing (3a835bf85): kit run 52266517931 passed. Compositor run 52266517986: one check red in two parts, app_states 'a window that turns out to be the app's ends its opening too' (T662); the same line is red on run 52255588671 of another branch, without this change. Failed parts run again.
- 2026-12-28T09:53Z Correction: the red app_states line was this branch's, not a flicker (the coordinator read the cause: a new field in the feed's tuple moved the one read by position). The feed's kinds are now a struct read by name; the switcher's second piece merged in (332957130); a case for the lock added. Job gh-52270292329, then the full runs.
- 2026-12-28T10:09Z Closing order: hosted gh-52270292329 all 15 closing cases pass on pixman and gles (lock case included); menu_key, switcher, app_states, launcher pass; five faults each seen red, the lock one among them.
  - Main merged (6d5098bda); full kit run 52272862854 and desktop run 52272862868 started.
- 2026-12-28T10:50Z Closing order handed to the coordinator: kit/t2200-close 6d5098bda.
  - kit run 52272862854 and desktop run 52272862868 passed; check names compared with main's, none missing from a job that ran.
- 2026-12-28T11:11Z Second half built on kit/t2200-ask d8eca031a: the three ends in the menu, the question on real data, windows closed first, then the call.
  - Found: after Wait the order had no press left; added {"end":"later"} (told to the coordinator).
  - 14 store tests pass locally; hosted jobs gh-52282691743 (types, plain tests, canvas) and gh-52282730054 (compositor, faults) running.
- 2026-12-28T11:34Z kit/t2200-ask adeddea91: hosted gh-52284594962 closing passes on pixman and gles with the later order, three faults each red; gh-52282691743 types, 1572 plain tests, canvas snapshot pass.
  - Full kit and desktop runs started.
- 2026-12-28T12:37Z Second half handed to the coordinator: kit/t2200-ask 6da6d217d.
  - Full kit and desktop runs passed; a one-off walk through Restart in the real bar on the compositor passed (leave service stood in).
- 2026-12-28T12:47Z Handing off: kit/t2200-close 6d5098bda (not landed) and kit/t2200-ask 6da6d217d (handed in, not read), both pushed.
  - Left: merge main into each and land in that order, then the spec's line for the later order.
- 2026-12-28T12:47Z Rulings on the second half (kit/t2200-ask 6da6d217d, on kit/t2200-close 6d5098bda): yes to the order that waits, to an end that goes ahead when the list of unfinished work cannot be read within 3 s, and to one button when somebody else is signed in, until the service takes a password.
  - Left: main merged (conflicts in feed.rs and others), the code of the closing order read by the coordinator, spec 34 section 5 gets its line for the order that waits
- 2026-12-28T12:56Z started
- 2026-12-28T12:56Z Resumed by a new session of t2200-system-menu: main is merged into kit/t2200-close and then kit/t2200-ask, for the 58th build.
- 2026-12-28T13:00Z Main merged into both branches: kit/t2200-close 4cf937f88, kit/t2200-ask de5fa00ea.
  - The base's menu line is out of launcher.bst, and a refusal of the switcher that the merge had doubled is taken out.
  - Two check lines added for the order that waits: it needs a press, and a lock drops it.
  - Hosted jobs run: gh-52300015771 (clippy, unit tests), gh-52300043909 and gh-52300071246 (steps, both renderers), gh-52300106040 and gh-52300142271 (ten faults).
- 2026-12-28T13:00Z The closing order (closing.rs) and the store behind Restart and Sign Out (sessionEnd.ts) are read by the coordinator: nothing to change. What the merge of main changes is read again before landing.
- 2026-12-28T13:12Z Main with the 57th build merged: kit/t2200-close 9e1ede039, kit/t2200-ask b4efd2c98. It goes into the 59th build (coordinator, #15734).
  - Hosted, all passed: gh-52300015771 (clippy, 516 unit tests), gh-52300043909 and gh-52300071246 (closing, menu_key, switcher, switcher_row, app_states, launcher; 167 checks on each renderer).
  - Ten faults of the closing order each seen red by the line named beforehand: gh-52300106040, gh-52300142271. Two of them are new, for the order that waits.
  - The trial merge with T1734 passes: kit/t2200-trial-1734 0e729b8a1 (245 checks on each renderer).
  - Whole kit and desktop runs started on b4efd2c98, with x86_64.
- 2026-12-28T13:18Z In the 59th build (kit/joint-59a), joined with T1734; both whole runs started.
- 2026-12-28T13:44Z On main with the 59th build (dee5decaf).
- 2026-12-28T13:51Z On main with the 59th build. Next, small: the Settings row of the menu (com.rougeos.Settings), on kit/t2200-settings from kit/joint-60a (62801ecf0).
  - The whole runs of kit/t2200-ask b4efd2c98: the compositor's passed on both architectures (52302224468); of kit's (52302219732) every arm64 job and each x86_64 job that ended passed before it was stopped, as main's own run repeats it.
- 2026-12-28T14:32Z The Settings row is made (kit/t2200-settings), and its check in the real bar found a fault under it: an app started from a menu of a shell piece opened behind the window in front, 3 of 3 (gh-52309385102).
  - A piece asked for the app's token with the last press on its own layer surface; a press in a menu goes to the menu's.
  - Repaired in kit/crates/backend-rune: every token is asked for with the program's last press, as our windows do. No change to the renderer or the compositor.
- 2026-12-28T15:03Z kit/t2200-settings 162572b5c is ready for the 63rd: the Settings row, and the repair that brings an app started from a menu of the bar in front.
  - Seen on the head (gh-52318692960): system-menu-key 9 of 9 twice, menubar 61, two faults red. With the same Rust (gh-52316068714): launch-token 33, dock 30, notices 44, clippy; launcher has one red line, T2396's.
  - Not tried: x86_64, the real Settings app, an app opened from the dock's own menus.
- 2026-12-28T15:06Z The menu's Settings row goes to main in the 63rd (kit-coordinator). Next, for the 64th, on kit/t2200-not-opened from kit/joint-63: an app that does not start says so.
  - A start whose unit came and ended has the dock's mark already, with the words "Settings could not open" (T780). One that gets no unit at all was only logged, from the menu and from the dock's own press.
  - The answer to a press goes into the same table of states, so there is one mark and one text, whoever pressed.
- 2026-12-28T15:23Z kit/t2200-not-opened, first hosted job (gh-52322444735 on 2cf0395a1): the system menu's part passes, 12 of 12, with three new checks. Settings that cannot be started is said in the dock ("Settings could not open"), opens again from the menu, and the dock then no longer says it. Two faults put in turned red the lines meant.
  - The dock's part had two red lines, from this change: its stand-in for the service manager refused every start, and the check never noticed. The dock now says at once that such an app could not open.
  - Repaired in the stand-in and not in the dock, with a check of a refused start (d3579367f). gh-52325236762 runs on it.
  - The launcher's part has its one known red line (T2396).
- 2026-12-28T15:39Z kit/t2200-not-opened d3579367f, second hosted job (gh-52325236762): dock 37 passed, three times; system-menu-key 12; notices 44; apps-again 17; the system helper's units test 55. A fault put in turns the new dock check red.
  - The job as a whole reads failed for a format check of my own that the repository does not ask for. Clippy of the stand-in had not run behind it and runs by itself now.
  - Not proven: x86_64, the real Settings app, a real user manager.
- 2026-12-28T15:40Z Clippy of the system helper's workspace passes on d3579367f (gh-52328065099). The coordinator has read and accepted that head for the 64th (#16269); T2200 closes with that landing.
- 2026-12-28T17:17Z On main with the 64th build (642944739). An app that was not opened says so in its dock item's menu and by a mark. Left: the trial on an image and the owner's look.
- 2026-12-28T18:57Z blocked: Waits for the trial on the image with the 64th build (tonight), and for the owner's look at the menu.
- 2026-12-28T20:02Z checked: The desktop's program can sign out, restart, shut down, sleep and lock, each by one call of ours, with a stand-in for the checks; every answer of the base's service has its own case
- 2026-12-28T20:02Z checked: The owner has said yes to what the menu holds, to the question before a session ends (T933) and to the key that opens it (T1790)
- 2026-12-28T20:02Z Items 1 and 2 are true by now, and ticked on the coordinator's word to say which are and why.
  - Item 1, run again on main (0c0f2577d and after): `leaveService.test` 12 of 12. "Each call asks its own method, once", "each error of the service's has its own end", "after begun, each last reason is heard", and the cases with no service and no answer. `sessionEnd.test` 14 of 14 for what the desktop does with each, `sleepComputer.test` 3, `systemMenu.test` 7. Lock is one word to the compositor (`askForLock`).
  - Item 2: the owner in this thread, 2026-12-28T06:18Z: "Good. Ship it!", to an iteration that asked about the menu, the question before a session ends and the key.
  - Item 3 begins: one script for an image, first under QEMU. It presses each row but Restart, Shut Down and Sleep, by the pointer and by the keys, reads what a screen reader is told, and answers the question with No.
- 2026-12-28T20:02Z started
- 2026-12-28T20:08Z The trial is written: kit/t2200-image-trial, `os/tests/system-menu-guest.py`, one program that takes an account's name and password and needs no hand.
  - It makes a keyboard and a pointer of its own, so the same file runs in a test machine and on the test computer.
  - Two sessions, by the keys and by the pointer: the rows and what a screen reader is told of each, Settings, Lock Screen and the password, the question before Sign Out answered with Cancel, and Sign Out.
  - A new test, G43, runs it in a machine and chooses Restart at the end.
  - Not run yet: it waits for the image of base run 52366193308 (the 64th).
- 2026-12-28T20:09Z G43 runs against the 64th's image: https://github.com/rougeos/rouge/actions/runs/52375777456 (57b8de8ea).
- 2026-12-28T20:22Z First run of G43 (52375777456): nothing of the menu was tried. My program asked the person's bus before the session had started it.
  - Repaired: the accessibility bus is told by a file of the trial's own, for its time only, that a screen reader reads. A step that ends early no longer keeps the next ones from being tried. Second run started.
- 2026-12-28T20:35Z Second run of G43 (52378178353, a7fcad1aa) on the 64th's image, by the keys and by the pointer alike:
  - The menu opens, a screen reader finds the six rows and is told of each in turn by its name, Escape closes it, and Settings opens with the keyboard. Escape gives the keyboard back to the window.
  - Lock Screen is not known: my program read the lock's answer in the wrong place, so it stopped there. The question and Sign Out were not reached. Repaired, third run started.
- 2026-12-28T20:49Z Third run of G43 (52380424776, cbf6d57e2) on the 64th's image, alike by the keys and by the pointer:
  - Lock Screen locks and the password opens it. With work under way Restart, Shut Down and Sign Out get their dots, and Sign Out asks. The question went, and the session, its window and the work were still there. With no work Sign Out signs out with no question and the folder is closed, in 2.1 s and 4.2 s.
  - By the keys the question was ended with Escape and not with Cancel: my program presses Cancel only once it is told that Cancel has the focus.
  - Two lines red, twice each. A screen reader was not told that Cancel has the focus: that is T2430, on main with the 65th, which this image does not have. And the question's dialog gave an empty name: not understood yet, the next run reads it object by object.
  - Restart was not tried, as it needs every line before it green. That comes on an image with the 65th (base run 52378108775, still building).
- 2026-12-28T21:00Z On the test computer, run by os-coordinator on the image with the 64th (c5537844b, 64 s, nothing left behind): every line holds by the keys and by the pointer, but for the two that the 65th brings.
  - Those are that the mark says it opens something (T2427), and that a screen reader is told Cancel has the focus (T2430).
  - Restart from the menu, pressed there by os-coordinator: the computer was back after 41 s.
  - The empty name is explained: the question is a dialog with its name, inside a second dialog with no name. The renderer calls any plain modal box a dialog, and our Dialog's dimmed ground is one. So a screen reader meets a dialog without a name first, in every dialog of ours on Linux.
  - Left for item 3: Sleep and Shut Down, which nobody may choose on the test computer. G43 now chooses them in a virtual machine.
- 2026-12-28T21:14Z Sleep and Shut Down work on an image, chosen in the menu (run 52384547686, a virtual machine, the 64th's image, fcd7577a2).
  - Sleep: the computer sleeps, wakes with the screen locked, and the password opens it. Shut Down: the computer turns off.
  - Still red there, as expected before the 65th: the mark does not say that it opens something, and a reader is not told that Cancel has the focus. So the script did not choose Restart.
  - Left for item 3: the same run on the image with the 65th (base run 52378108775), where every line should hold.
- 2026-12-28T21:56Z The trial runs on the image with the 65th: integrity run 52393895584, G43, on base run 52378108775 (9594c1e6f) with the script at fcd7577a2. Every line should hold there, and Restart is chosen for the first time by the script.
- 2026-12-28T22:30Z The trial on an image is whole (77a8423ed1, run 52397425817, x86_64, on the image with the 65th): every line of G43 passes, Restart included.
  - By the keyboard alone and by the pointer, each in a session of its own: the menu opens, a screen reader finds each row by its name, Settings, Lock Screen and Sign Out do what they say, and the question comes first where work is under way.
  - Restart started the computer again, Sleep put it to sleep and it woke locked, Shut Down turned it off. These three once each, chosen in the menu with the keyboard.
  - The test leaves nothing behind.
  - What is left is the owner's look at the menu.
- 2026-12-28T22:30Z checked: On an image: each row of the menu does what it says, by the pointer and by the keyboard alone, and a screen reader hears each by its name
