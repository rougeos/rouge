---
id: T2057
title: Apps: show the screen or a window to others, picked by the person
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-27
updated: 2026-12-31T01:04Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T1733
---

## Goal

An app in a sandbox can show the screen or one window to others, in a video call for example. The person picks what is shown, each time. Our browser needs this at its first release (D255, the owner on 2026-12-27).

No app can do it today. The screenshot tool (T065) belongs to the desktop and does not cover it.

- The desktop draws the choice and the sign that something is being shown, with a way to stop it. The compositor gives the picture. Both are Kit's.
- The base's part is the request, the way the picture reaches the app, and that no app gets one without the choice.
- First a page, agreed with Kit.

## Choice

You asked what macOS does. Two points on showing your screen to others.

b) Your notifications while you show the whole screen. You said: show them for now.
- macOS holds them back: while you share, they appear neither for the others nor for you. A switch in its settings lets them through. That it starts this way is what other sites report; Apple's guide does not say.
- What I had proposed is between the two: you see your sister's message, the others do not.
- A privacy mode in the sharing dialog, and the link to Do Not Disturb, are noted for later either way.

c) You lock the computer while you are showing something.
- macOS shows 'Your screen is being observed' on the lock screen when an app is sharing or recording. So locking does not seem to end it.
- I found no source for what the others see meanwhile, or whether it goes on after unlocking. You can see it in a minute: share your screen in a call, lock, and look from a second device.
- My proposal: the others see 'paused' while it is locked, never your lock screen, and it goes on when you unlock. The purple sign with its Stop is there again.

1. Show notifications for now, and go on after unlocking
2. Leave notifications out of what the others see, and go on after unlocking
3. Show notifications for now, and locking ends the sharing
4. I answer b and c myself

Lean: 2

## Done when

- [ ] A page agreed with Kit says who draws the choice, who gives the picture and how it reaches the app
- [ ] A sandboxed app shows one window to another computer after the person picked it, and nothing without that

## Log

- 2026-12-27T14:13Z started
- 2026-12-27T14:14Z The repository's own sources are read. Found: rouge-portal lives in desktop/portal (Kit's), not under os/services. What a hidden window looks like in a shared screen is already proposed (T1139). The agents' desktop already asks for a picture of one window alone, so one piece in the compositor can serve both. Next: how the portal's front end, the browsers and PipeWire do it, in their source.
- 2026-12-27T14:21Z The outside sources are read: Chromium 159, Electron, Firefox 162, PipeWire 1.6.11, the portal's front end 1.22.1, niri and COSMIC.
  - Browsers share one capturer: it asks for one source, wants the pointer apart from the picture, and Chromium and Electron ask twice for one choice, so a choice has to be handed on once.
  - niri makes the picture's stream inside its compositor, COSMIC in its portal's process. The page proposes a small process of its own.
  - Next: writing the page.
- 2026-12-27T14:23Z The page is written: build/t2057/page.md (232 lines), for the two coordinators, with three questions for the owner at its end.
  - In short: the compositor has the choice drawn and takes the answer itself; a small process of its own speaks PipeWire; the screen always goes first; the person picks each time; one window first, then the whole screen.
  - Everything outside our repository is read, nothing is tried. Section 6 says what a machine has to answer first.
- 2026-12-27T14:24Z The page stands (build/t2057/page.md) and is read by the coordinator; it is with the desktop's coordinator now. Three questions go to the owner once it is agreed.
- 2026-12-27T14:24Z blocked: Kit's word on the page
- 2026-12-27T14:25Z A correction to the page: main has the portal's front end at 1.22.2 since 2026-12-26 (T1835), not 1.22.1.
  - The files that the page rests on were compared in both releases; no claim of the page changes.
  - Waiting for Kit's answer. The files and versions for the trial are listed; nothing of it is started.
- 2026-12-27T14:25Z The page's line on the portal's front end is corrected (1.22.2, both releases compared).
  - The trial's frame is settled with the coordinator: the rule and its test cover the camera's connections and the picture's; first the TEST image in a virtual machine, then one script for the test PC.
  - It starts when Kit has agreed to the page.
- 2026-12-27T14:34Z unblocked
- 2026-12-27T14:34Z The desktop's coordinator agrees with the page, with five changes that are being written in. The trial's first half (the session manager's rule, a browser in its sandbox, a made-up source) starts; the drawing half waits for the desktop's forty-second version. The owner's three questions come after the trial.
- 2026-12-27T14:35Z Kit has agreed to the page and to who does what. Its six points are in the page:
  - the compositor makes the buffers; what is behind a see-through window is never in its picture; a whole screen is a copy of the finished frame where nothing is left out; a picture is begun only when it fits before the next pass; the question uses the mechanism of an app's first dialog (T1734); a minimized window goes on like a covered one.
  - Started: the base's half of the trial. A rule for the session manager and a browser in its sandbox, with a made-up source, for the camera's and the picture's connections.
- 2026-12-27T14:54Z The base's half of the trial runs in the build machine, with a real Flatpak app and made-up sources.
  - The rule for the session manager is written: a small settings piece and a script, for the camera's and the picture's connections.
  - Each case was run without the rule first and came out red where it has to; with the rule all 21 hold: the app gets its picture or the camera, and sees and reads nothing else.
  - Next: Firefox in its sandbox, then the same on the TEST image in a virtual machine. The build machine has PipeWire 1.6.12, the image 1.6.11.
- 2026-12-27T15:28Z The base's half of the trial, run with the programs of a TEST image of ours in a container (PipeWire 1.6.11, WirePlumber 0.5.19, our Flatpak): without our rule red where it has to be, with it all 25 cases hold.
  - Firefox 162 and Chromium 159 in their sandboxes, on the build machine: a page shows the made-up picture and the camera, is told when it ends, gets nothing after a no. The person is asked once.
  - The trial changed the rule twice: it is loaded before the session manager handles its first connection, and it ends a camera that runs when the person takes their yes back.
  - Not shown: that Chromium asks twice for one choice (page, section 1). The switch that answers its own picker for the test skips the first question, so this stays read, not tried.
  - Next: one run in a virtual machine with the TEST image, which runs the test PC's script as it is. The shared slot for short jobs held me up: up to ten minutes a run this morning, with six to eight jobs waiting.
- 2026-12-27T16:10Z On the TEST image in a virtual machine (main at 7fcbf3843; PipeWire 1.6.11, the portal's front end 1.22.2, our Flatpak): red without our rule where it has to be, and all 39 cases hold with it, in 153 seconds for both runs.
  - That is a sandboxed app of ours, Firefox 162 and Chromium 159, each with the made-up picture and the made-up camera.
  - The run was the test PC's script as it is, with its clean-up. Two points of it are being run once more: a piece of Chromium that stayed behind, and the rule inside the account's own session manager.
  - The wait for the machine's slot was about ten minutes each time.
- 2026-12-27T16:15Z The base's half of the trial is done on the TEST image: the second run is clean too.
  - Without our rule 22 of 39 cases red, with it none, twice. The test PC's script leaves nothing behind.
  - The account's own session manager starts with the rule in the place where the image will have it, and other programs see what they saw. Without the rule's script it does not start: the rule cannot fall out unnoticed.
  - Ready for the coordinator: the rule, and the pack for the test PC (328 MB, about three minutes, Firefox alone).
  - Not tried here: buffers on a graphics card, the pointer apart from the picture, the choice handed on once. They need Kit's half.
- 2026-12-27T16:34Z The coordinator accepts the trial. The rule lands now, on the branch base/portal-connections: both files in one element, a check in the build, an image check (G32) and a section in the docs. No run on the test PC until Kit's half is there.
- 2026-12-27T16:48Z The rule is on the branch base/portal-connections (commit 961f789dc), pushed once, with the group graphics named.
  - What the front end set for such a connection stands, and nothing widens it later. Its two files are in one element (rouge/sound.bst); the build fails when one is there without the other.
  - G32 is new, in the session test's machine (group graphics), where Flatpak and the sound server already run. It adds about 5 seconds.
  - The image's front end offers apps neither a screen nor a camera yet. So the test's connections are stood in for, with the front end's own words and rights.
  - Tried by hand in a virtual machine with the image of main's last finished run (52119376345): red without the rule, green with it, several times.
- 2026-12-27T17:24Z Read what Kit's own trial (T2131) found against the design: nothing in it changes.
  - On the page, section 2: a picture that is left out is owed and tried again, and "recent" means the last two seconds.
  - The three questions for the owner are with the coordinator, each to be read without the page.
- 2026-12-27T17:25Z asked: Three rules for apps that show your screen to others, as in a video call. How it works: you press "Share" in the app. The system, not the app, opens a question with your windows and your screens, and you pick what the others will see. While something is shown, a purple sign with a Stop button stands in the menu bar. a) Should an app ask every time? - Example: you record your screen every morning with the same app. Each morning it asks what to record. - Recommended: yes, every time. It costs you one click. An app that remembered your answer could start showing your screen while you are not looking. - The other way: a box "Let this app show this window again without asking", which you can take back in Settings. b) When you show your whole screen, do the others see your notifications? - Example: you show a plan to colleagues, and your sister writes to you. You see her message at the corner of your screen, as always. - Recommended: the others do not see it. In their picture that corner looks as if nothing had come. The cost: you cannot show somebody a notification this way. - When you show one window only, notifications are never in the picture. c) You lock the computer while you are showing something. Does it go on when you unlock? - Example: you show a window, lock the screen, fetch a coffee and come back. While it is locked, the others see the word "paused", never your lock screen. - Recommended: yes, it goes on. Only you can unlock it, and the purple sign with its Stop is there again. The risk: you may have forgotten that you were sharing. - The other way: locking ends it, and you share again if you want to. Where it stands: the base's half and the desktop's half each work in a trial of their own. Nothing an app can use is switched on. (1: All three as recommended: ask every time, notifications left out, goes on after unlocking; 2: Point by point: I answer a, b and c myself)
- 2026-12-27T17:48Z The rule's run is green (base run 52140154902, commit 961f789dc, the group graphics): G32 passes all nine checks in 7 seconds.
  - It is a run of one group. The full one is the fourteenth joint branch's.
  - The trial's folders on the build machine and the test PC's packed file are removed. The scripts stay, and trial-needs.md says how to make the rest again.
  - The trial has one more case, the portal's front end ending while an app has a picture. It holds with the rule, on the build machine; to be run again on the image with Kit's half.
- 2026-12-27T17:52Z The rule read by the coordinator and accepted at 961f789dc: what the front end set for an app's connection stands, and nothing widens it later. Checked on an image by G32 (run 52140154902). It lands with the fourteenth joint branch; nothing an app can use is switched on by it.
- 2026-12-27T19:51Z The page has the rule that Kit and the OS coordinator settled: the screen goes first, always; a picture that is owed too long is made smaller and never pushed in.
  - Once the owner has answered: the page becomes one text. Where sections 2 to 6 still hold a guess that the trial of the drawing half (section 8) answers, the answer takes its place.
- 2026-12-27T20:50Z On main with the fourteenth joint branch: what the front end sets for a recording of the screen stands, and nothing widens it later. The rest waits for the owner's answer.
- 2026-12-27T21:03Z The base's half is on main with the fourteenth joint branch (8cfe21dde). Its worktree and local branch are removed; nothing unmerged was in them.
  - The page's build list has the two points on buffers from Kit's trial (11 and 12).
  - The page becomes one text once the owner has answered.
- 2026-12-28T11:16Z reworded: Three choices for apps that show or record your screen, for example in a video call. How it works: you press "Share" in the app. The system, not the app, then shows you your windows and your screens, and you pick what the others will see. While something is shown, a purple sign with a Stop button stands in the menu bar. a) Should an app ask every time? Example: you record your screen every morning with the same app. Each morning it asks what to record. - Recommended: yes, every time. It costs you one click. An app that remembered your answer could start showing your screen while you are not looking, and only the purple sign would tell you. - The other way: a box "Let this app show this again without asking". It covers only the window or screen that you picked, and you can take it back in Settings. b) When you show your whole screen, do the others see your notifications? Example: you show a plan to colleagues, and your sister writes to you. - Recommended: you see her message, the others do not. In their picture no notification appears. The cost: you cannot show somebody a notification this way. - The other way: they see what you see, her message included. If you show one window only, notifications are never in the picture. c) You lock the computer while you are showing something. Does it go on when you unlock? Example: you show a window, lock the screen and leave for ten minutes. While it is locked, the others see the word "paused", never your lock screen. - Recommended: yes, it goes on. Only you can unlock, and the purple sign with its Stop is there again. The risk: you may have forgotten that you were sharing. - The other way: locking ends it, and you press Share again. (1: All three as recommended: ask every time, notifications left out, goes on after unlocking; 2: I answer a, b and c myself)
- 2026-12-31T01:03Z answered: option 2 (I answer a, b and c myself); A. Yes. But that's purely for videochat apps. For apps like ScreenStudio, we might need another permission/option. Same for AI apps that are going to want to see the screen without asking every time. B. Hmm... For now yes show it. But make a note for future features that we might want to tie this to do not disturb and/or to offer a privacy mode in that same sharing dialog. What does macOS do? C. What does macOS do?
- 2026-12-31T01:04Z Coordinator: the owner's answer of December 30.
  - a) A video call asks every time what to show. The owner: "Yes. But that's purely for videochat apps. For apps like ScreenStudio, we might need another permission/option. Same for AI apps that are going to want to see the screen without asking every time." That is a task of its own, T2838.
  - b) Notifications are in the picture for now. The owner: "For now yes show it. But make a note for future features that we might want to tie this to do not disturb and/or to offer a privacy mode in that same sharing dialog." The note is kept here and given to Kit.
  - c) Not decided: the owner asked what macOS does.
  - What macOS does, as far as sources say: it holds notifications back while the screen is shared or recorded, for the person too, and has a switch for it in Settings. Apple's guide names the switch but not what it is set to at first; others report off. For the lock screen Apple only says that it may show "Your screen is being observed" while an app shares or records. What the others see then, and whether it goes on after unlocking, no source said.
- 2026-12-31T01:04Z asked: You asked what macOS does. Two points on showing your screen to others. b) Your notifications while you show the whole screen. You said: show them for now. - macOS holds them back: while you share, they appear neither for the others nor for you. A switch in its settings lets them through. That it starts this way is what other sites report; Apple's guide does not say. - What I had proposed is between the two: you see your sister's message, the others do not. - A privacy mode in the sharing dialog, and the link to Do Not Disturb, are noted for later either way. c) You lock the computer while you are showing something. - macOS shows 'Your screen is being observed' on the lock screen when an app is sharing or recording. So locking does not seem to end it. - I found no source for what the others see meanwhile, or whether it goes on after unlocking. You can see it in a minute: share your screen in a call, lock, and look from a second device. - My proposal: the others see 'paused' while it is locked, never your lock screen, and it goes on when you unlock. The purple sign with its Stop is there again. (1: Show notifications for now, and go on after unlocking; 2: Leave notifications out of what the others see, and go on after unlocking; 3: Show notifications for now, and locking ends the sharing; 4: I answer b and c myself)
