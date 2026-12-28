---
id: T1276
title: Desktop: the lock and sign-in screens on the real account service
status: in-progress
owner: t1276-lock-signin
area: kit
created: 2026-12-24
updated: 2026-12-28T02:39Z
blocked: Its parts have tasks of their own: the lock's program (T2218, at work), what works while locked (T2219), the moves (T2220), several people (T1939, with the owner). It closes with them.
---

## Goal

The lock screen's form is approved and on main (T310), over invented people. No task yet connects it to the account service, so a person cannot sign in to the desktop through it.

The service is on main and says what the screen needs (specs/26-account-service.md): the list of accounts, each one's state, the sign-in and the sign-out.

Since 3a5c63823 (T617, D404) an account's folder has a third state, closing: from the first step of a sign-out until the folder is shut. The screen may be shown as soon as the person's programs have ended, with that person as being signed out. Others can sign in meanwhile, and the same person can too and waits for the end.

The answer to the sign-out is still read when it comes, for a failure is said there and nowhere else. A state the screen does not know reads as not signed in yet and not gone either.

## Choice

Thank you: four of the five are settled. You asked what else is possible for a second person while the first one's screen is locked.

Here are the ways we see. In all of them the first person's things stay private.

As on a Mac: the lock screen also shows the other people. Marie picks her name and signs in to a desktop of her own, and yours stays locked behind it with your apps still open. It is the most comfortable way, and the most work: two desktops share one screen, the sound, the camera and the memory. The first version would come later for it.

The first person is signed out: the lock screen offers "Sign out and use another account". Your apps are asked to save first, and they come back where they were when you sign in again. It is much less work, as we are building both signing out and coming back anyway. But an app of another maker that does not save by itself could lose something, so it would need the password of someone who looks after the computer, or yours.

Not at all: only the person who locked the screen can open it. Anyone else has to restart the computer. That closes your open apps without asking them, which is worse than the second way.

I would start with the second way, and bring the first one right after the first version. What we build for the second is needed for the first as well, so nothing is thrown away.

What should a second person be able to do in the first version?

1. Sign the first person out, with a password that allows it. A desktop of their own beside it comes right after
2. Sign in beside the first one from the start, as on a Mac. The first version comes later for it
3. Nothing: the first person unlocks or signs out, or the computer is restarted

Lean: 1

## Answer

- 2026-12-27T03:22Z option 2: Sign in beside the first one from the start, as on a Mac. The first version comes later for it

## Done when

- [ ] A page says which program draws the sign-in screen, how it reaches the account service, and what it never holds or writes down; both outside readers have read it before it is built.
- [ ] A person signs in, locks, unlocks and signs out on an image, with the approved screen.
- [ ] Somebody being signed out is shown so, and another person can sign in meanwhile; a sign-out that failed is said.
- [ ] The OS coordinator has agreed to the limit on password checks at the same time (T1178) that the screen works under.

## Log

- 2026-12-24T06:33Z To settle on the page, from T1262: the volume and the brightness keys go on working while the screen is locked, and their pill is drawn above the lock screen, or not. Today there is no lock screen, so nothing says so.
- 2026-12-24T07:02Z started: Design page only: desktop/compositor/docs/proposals/lock-and-sign-in.md, on kit/t1276-lock-page from 6783556a2. Reading the sources first.
- 2026-12-24T07:11Z Sources read: the account service, the session, sleep, the leave service (its branch), the compositor and the approved look.
  - One message with 23 questions and the smallest contract for checking a password sent to os-coordinator. The page is being written meanwhile.
- 2026-12-24T07:17Z The base system's coordinator answered the questions on the account service, the greeter's session, the list of accounts, sleep and the order of the steps. The answers go into the design page. Two are not settled there: how many wrong passwords bring which wait, and what a closed lid does with a monitor connected. Both are the owner's.
- 2026-12-24T07:17Z The page stands: desktop/compositor/docs/proposals/lock-and-sign-in.md on kit/t1276-lock-page at 95747177b.
  - os-coordinator answered all 23 questions and agreed to the contract. Four points that came out of the answer are sent back to them.
  - Five questions for the owner are at the end of the page. Nothing was built or run.
- 2026-12-24T07:18Z Reported to kit-coordinator: the page at 4fc530f54. Four points wait for os-coordinator's answer.
- 2026-12-24T07:21Z The design page stands: kit/t1276-lock-page, 4fc530f54. The compositor holds the lock and takes the password; a program of its own draws the screens; signing in is a session of its own. Read by the coordinator; both outside readers have it now. After them the owner's five questions, then the steps.
- 2026-12-24T07:21Z The base's side of the page is agreed, all points. Its tasks: T1305, T1306, T1307 and T1308.
- 2026-12-24T07:22Z os-coordinator agreed to the last four points; the page has them, at dd79a8f4d. Their tasks: T1305, T1306 (after the trial, step 0), T1307, T1308.
  - Waiting for the coordinator: the outside readings, the owner's questions, and whether to write the trial.
- 2026-12-24T07:25Z The coordinator accepted the page's shape. Two things to do: every compositor starts locked, with no note (section 4 is rewritten), and step 0, the trial of getting ready behind another session, as one file run by hand.
- 2026-12-24T07:32Z Both outside readings of the design page are in. Both keep its shape.
  - Taken: every start of the compositor is locked, no saved note; a full table of states and events; a late answer opens nothing; the sign-in screen stays until the desktop was really shown; plainer forms when something fails.
  - Seven points go to the OS coordinator, first among them who may ask for a password check.
- 2026-12-24T07:33Z Both outside readings came back with the coordinator's decisions on them. Order: the file of step 0 first, then the page.
- 2026-12-24T07:37Z Settled with the OS coordinator: a small program of ours starts the compositor and hands it the connection for password checks, so no other program can ask; one count for signing in and unlocking; waits run on the clock since start-up; a terminal for each session. The page takes these in after the trial's file is written.
- 2026-12-24T07:38Z Step 0's file runs on a hosted runner, on a virtual card and on the runner's own. First finding: the second compositor is ready in about 0.14 s, but its terminal comes to the front when it starts, before it is ready. Looking for who switches.
- 2026-12-24T07:41Z Step 0, the main finding, on two cards of a hosted runner with the image's own version of the seat library (0.9.3): our compositor does NOT get ready behind another session today. At its start it asks the card to test its first setting, the card refuses because the session is not in front (permission denied), and it ends. With the older library (0.8.0) it brought its own terminal to the front at the start, which hid this.
- 2026-12-24T07:50Z Step 0's file is ready: desktop/compositor/test/handover/handover-trial.py. Tried on a hosted runner on two cards; the terminal in front came back in all three cases: the network dropped, the trial killed, the trial hung (runs gh-51538300522 and gh-51539043401). 24 switches: the first frame 6 to 24 ms after the order, and never a refresh with neither picture.
- 2026-12-24T07:50Z Step 0's file went to the base system's coordinator for the test PC. Next: the page in the form where the session's own unit runs the compositor.
- 2026-12-24T07:52Z Step 0 ran on the test PC, with a real card (os-coordinator). Behind another session the compositor does not get ready: the driver does not register a buffer for the screen there. In front the change between two compositors is clean: 12 switches, never a moment with neither picture, no mode set. The first frame comes later than on the runners.
  - A new one killed at the switch leaves a text console in front until somebody switches back.
- 2026-12-24T07:53Z The page has all of the coordinator's points and the base system's answers; the head is 59bc75391. The five questions went to the coordinator, who asks them. Next is T1324.
- 2026-12-24T07:53Z asked: Locking and signing in: do these five choices suit you? The look is the one you settled. These are about how it behaves. Each has my pick first; you can take all five at once, or name the ones to change. Locking by itself. My pick: after 10 minutes without a touch, with the screen dimming 15 seconds before, and each person can change the time or turn it off. An app that keeps the screen on, for a film, also keeps it from locking; the menu bar shows which one, and you can stop it there. The other ways: only when you ask or when the computer sleeps, or only on battery. Wrong passwords. My pick: five free tries, then waits of 30 seconds, 1, 5 and at most 15 minutes. Restarting gives no new tries. A child at the keyboard then locks you out for a quarter of an hour at most. A Mac is stricter: 1 minute from the fourth try, and up to 8 hours. A second person, while the first one's screen is locked. My pick: not in the first version. The first person signs out, or the computer is restarted, which closes their open apps. It is the largest piece of work here, and it would come right after. The other way: it is part of the first version, which then comes later. What a locked screen shows. My pick: nothing of what is open, so no notifications and no song title. Later, a setting to show how many notifications wait and from which apps. Whoever stands there can still press Play, and join a Wi-Fi network the computer already knows, as you may need both before you unlock. How you know that it is the real lock screen. An app in full screen could draw a copy and ask for your password. My pick: the one key that always leads back to the desktop. On a copy it brings the desktop back; on the real lock screen it does nothing. That key is still to be chosen. The other way: a small picture you choose, which only the real screen can show. (1: Yes to all five, as picked; 2: Yes, but for the ones I name in my answer; 3: Not yet: I want to talk about it first)
- 2026-12-24T07:56Z The page has the coordinator's two additions. Its branch cannot take main: the tree it was made from is not in main's history, and a merge would bring 1,423 commits and conflicts with it. So the page and the trial's file are one commit on top of main, the first of kit/t1324-ready-behind (fa1c9535d).
- 2026-12-24T18:25Z The page has the new figures of a password check (d1578e411 on kit/t1360-lock-state, the page alone).
  - The lock waits 45 s for an answer instead of 15 s, as agreed with both coordinators. The service does not end a check that has begun, so this limit is the only one.
  - It also says what the screen does while a check runs, what giving up means, and what "no room in memory" is.
- 2026-12-24T18:41Z Step 1b is on main in fa0dc02e5: locked is a state of the desktop, with its cover. No password is asked yet. The page has the times of a password check as measured, 443b9a1d7.
- 2026-12-24T21:34Z Step 2 of the page is on main (T1305, 86994cbc3). I compared its contract (specs/26-account-service.md, section 18.4) with the page's section 6: they agree, the 45 s limit included.
  - For step 3, two things the contract has and the page does not say:
  - With too little room in memory the recovery key is still checked, so the screen can name it as the way in beside a restart.
  - Between tries the connection is kept. Only a check that was given up on needs a new one.
- 2026-12-24T22:16Z Settled with the OS coordinator for the sign-in screen's unit and helper (T1306), for the page at step 8:
  - The greeter's unit gives it a runtime folder and a state folder that holds the graphics driver's compiled programs only. It exports nothing, keeps no record of windows, and starts only the piece with 'lock = yes'.
  - A compositor says 'shown N' in its status once its first frame after coming to the front was on the screen, N one higher each time. The helper waits 3 s at most for a new one before it ends the greeter.
  - Behind another session it goes on waiting for the pieces that show something, 2 s at most, since the greeter is still seen meanwhile.
  - The first version has a cut between the two screens. The fade comes with step 9.
  - In the test image alone, a socket with one read: the state, the number of dots, the person chosen, the code of the words.
  - Asked of the helper: a list that tells its changes, and a connection for sign-ins that ends a try when it is closed before the start.
- 2026-12-24T22:20Z Two answers of the OS coordinator's for the sign-in screen (T1306):
  - The 2 s that a session took to get ready behind the greeter were the power program's alone, which shows nothing. T1505 repairs that, in the fourteenth build.
  - On a computer whose graphics card has no driver, the greeter is drawn by software after some seconds. If the real card comes late, the greeter's card goes away and its unit starts it again on the new one: 'The graphics card is lost' in the page's table covers that.
- 2026-12-24T23:21Z Step 3, the password in the compositor, has its own task: T1516. It begins once the session's own unit is on main (T1317).
- 2026-12-26T12:17Z answered: 1. Yes. 2. Yes. We can be strict and follow a mac's timing. 8h max sounds reasonable. 3. What are other possibilities here? 4. Yes. 5. Yes for the key. Also, on mac even fullscreen apps still show the menu bar on auto-hide when the cursor is all the way to the top. I think we could use the same logic (even for games, it's annoying when some programs prevent you from interacting with core OS features).
- 2026-12-26T12:31Z asked: Thank you: four of the five are settled. You asked what else is possible for a second person while the first one's screen is locked. Here are the ways we see. In all of them the first person's things stay private. As on a Mac: the lock screen also shows the other people. Marie picks her name and signs in to a desktop of her own, and yours stays locked behind it with your apps still open. It is the most comfortable way, and the most work: two desktops share one screen, the sound, the camera and the memory. The first version would come later for it. The first person is signed out: the lock screen offers "Sign out and use another account". Your apps are asked to save first, and they come back where they were when you sign in again. It is much less work, as signing out and coming back exist already. But an app of another maker that does not save by itself could lose something, so it would need the password of someone who looks after the computer, or yours. Not at all: only the person who locked the screen can open it. Anyone else has to restart the computer. That closes your open apps without asking them, which is worse than the second way. I would start with the second way, and bring the first one right after the first version. What we build for the second is needed for the first as well, so nothing is thrown away. What should a second person be able to do in the first version? (1: Sign the first person out, with a password that allows it. A desktop of their own beside it comes right after; 2: Sign in beside the first one from the start, as on a Mac. The first version comes later for it; 3: Nothing: the first person unlocks or signs out, or the computer is restarted)
- 2026-12-26T12:31Z The owner settled four of the five points on 2026-12-26: it locks by itself after 10 minutes, with a dim 15 seconds before; nothing of what is open is shown; the one key that always leads back tells the real screen from a copy.
  - Wrong passwords wait as on a Mac: three free tries, then 1 minute, 5, 15, 1 hour, 3 hours, and 8 hours at most (Apple's public security guide has this row of waits).
  - The fifth answer adds something new: over an app in full screen the menu bar comes down when the pointer is at the very top, games included. That is a task of its own.
  - Open: what a second person can do, asked again with the ways there are.
- 2026-12-26T12:31Z reworded: Thank you: four of the five are settled. You asked what else is possible for a second person while the first one's screen is locked. Here are the ways we see. In all of them the first person's things stay private. As on a Mac: the lock screen also shows the other people. Marie picks her name and signs in to a desktop of her own, and yours stays locked behind it with your apps still open. It is the most comfortable way, and the most work: two desktops share one screen, the sound, the camera and the memory. The first version would come later for it. The first person is signed out: the lock screen offers "Sign out and use another account". Your apps are asked to save first, and they come back where they were when you sign in again. It is much less work, as we are building both signing out and coming back anyway. But an app of another maker that does not save by itself could lose something, so it would need the password of someone who looks after the computer, or yours. Not at all: only the person who locked the screen can open it. Anyone else has to restart the computer. That closes your open apps without asking them, which is worse than the second way. I would start with the second way, and bring the first one right after the first version. What we build for the second is needed for the first as well, so nothing is thrown away. What should a second person be able to do in the first version? (1: Sign the first person out, with a password that allows it. A desktop of their own beside it comes right after; 2: Sign in beside the first one from the start, as on a Mac. The first version comes later for it; 3: Nothing: the first person unlocks or signs out, or the computer is restarted)
- 2026-12-27T03:22Z answered: option 2 (Sign in beside the first one from the start, as on a Mac. The first version comes later for it)
- 2026-12-27T03:32Z Recorded as D252: a second person signs in beside the first, from the first version. The page that comes before the work is T1939's. The base system's coordinator is told and asked what they take.
  - Still open for the owner, and asked when the page is written: what a desktop behind may go on doing, how many people at once, and who may sign another person out.
- 2026-12-27T22:00Z The page's steps that had no task have one now: the lock program (T2218), what works while locked (T2219), the moves (T2220). Step 6 is T2204, step 11 is T2205.
- 2026-12-28T02:39Z blocked: Its parts have tasks of their own: the lock's program (T2218, at work), what works while locked (T2219), the moves (T2220), several people (T1939, with the owner). It closes with them.
