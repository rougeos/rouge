---
id: T2423
title: The image has a screen reader and a voice
status: in-progress
owner: t2423-reader
area: os
created: 2026-12-28
updated: 2026-12-31T04:34Z
blocked: Waits for T2603: the reader's keys, heard on a computer.
parent: T1733
---

## Goal

A person who cannot see the screen cannot use Rouge today. Our apps and the desktop say their names and states over the usual interface, and checks read them there, but the image has nothing that speaks them (specs/02 names Orca and a speech synthesizer as not in the base SDK).

It came up with the question at an app's first start: with a reader on, a person must be able to answer it (T2414). The plan there needs to know which reader it is, how it is started, and how its keys reach it.

A first step is enough: which reader and which voice, what they need that the base does not have, their size, and a proposal for the order of work. It holds back no development image. It belongs before a first release for people.

## Choice

**To decide:** does the first release come with a screen reader? And if it does, which key turns it on?

A screen reader is a program that reads the screen aloud: which button is selected, what a menu offers, the text in a window. A blind person uses the whole computer with it, by the keyboard. macOS, Windows and other Linux desktops have one, and a key turns it on at the very first screen. Rouge has none, and no voice. So today a blind person cannot set up the computer or sign in.

**What you said before:** our apps must be accessible, so each button and text can be read out by such a program (10 and 14 December). Whether we also ship the program was left open.

**First: In the first release, or later?**

- **In the first release:** a blind person can set up the computer, sign in and use our apps. We ship Orca, the reader of most Linux desktops, and with it a voice, eSpeak NG, that speaks about 100 languages. The voice is clear but sounds like a robot, and how good it is differs from language to language. A more natural one can follow. The work is mainly in going through every app of ours and every part of the desktop with it, and repairing them where something is read wrongly.
- **Later:** the time goes into what everybody sees. But we would have to say openly that a blind person cannot use the first release. And repairing apps when they are finished takes longer than getting it right while they are being written.

**I recommend: in the first release.**

**What it costs:** about 80 MB more on the installed system (of about 3,300), and working time of all three teams. I have no honest number for that time yet. If you say yes, Files and the desktop's menus are gone through first. Then you get the number, and what it does to the date, and can still say "later".

**What you would accept with it:**
- You said on 14 December that on our system we build such pieces ourselves. This would be an exception: we take Orca as it is, because the one newer reader we found says of itself that it is not ready for daily use.
- Web pages and other makers' apps are read as well as on other Linux desktops, not better.
- The licence of eSpeak NG (GPL 3) does not stop us from shipping it. It has one rule for whoever sells a device that lets nobody change its software. We look at that before anybody sells a computer with Rouge on it.

**Second: If yes: which key?**

- **Command+F5**, as on a Mac. People who come from Linux do not know it.
- **Command+Option+S**, as on GNOME, a widespread Linux desktop. People who come from a Mac do not know it.
- **Both:** we show Command+F5, and the other works too. Then no app can use either of them for something else.

(On a PC keyboard, Command is the Windows key and Option is Alt.)

**I recommend: both.**

1. In the first release, with both keys
2. In the first release, with Command+F5 only
3. In the first release, with Command+Option+S only
4. Later: the first release has no screen reader

Lean: 1

## Answer

- 2026-12-29T11:34Z option 1: In the first release, with both keys; Owner (2026-12-29, relayed via lead-coordinator): "let's make a built-in screenreader part of the launch goal. This way that screensreader will have priviledged access. We can re-use an existing thing and build a custom UI on top maybe." (Shortcut defaulted to option 1 — show Command+F5, also accept Command+Option+S — by lead-coordinator unless owner prefers Command+F5 only.)

## Done when

- [x] The image has a screen reader and a voice that works with no network, both built as elements, and their size is told
- [ ] A person turns it on by one key at the sign-in screen, on the locked screen and on the desktop, and hears what has the keyboard
- [ ] It runs outside every app's reach: no app can pose as it, and Kit's coordinator has agreed to what the compositor is told of it (T2414)

## Log

- 2026-12-28T15:45Z started
- 2026-12-28T15:45Z assigned: t2423-reader
- 2026-12-28T15:50Z Reading done: newest Orca, speech-dispatcher, eSpeak NG and the base's pinned SDK. The SDK's accessibility library is older than the newest Orca needs. Writing the page.
- 2026-12-28T15:51Z The page with the proposal, the sizes and an order of work is written and sent to the coordinator. Nothing was built or run.
- 2026-12-28T15:51Z The page is read. The proposal: Orca with speech-dispatcher and eSpeak NG as the first voice, about 80 MB; the sign-in, setup and locked screens speak for themselves. Whether it is in the first release, and which key turns it on, is asked.
- 2026-12-28T15:53Z Decided by the lead coordinator, if the owner wants a reader in the first release: sound at the sign-in and setup screens only while the reader is on, and only for the voice; those screens and the locked one speak for themselves; the reader is stopped while the screen is locked. The question on the first release and on the key goes to the owner in the morning.
- 2026-12-28T17:33Z asked: **To decide:** does the first release come with a screen reader? And if it does, which key turns it on? A screen reader is a program that reads the screen aloud: which button is selected, what a menu offers, the text in a window. A blind person uses the whole computer with it, by the keyboard. macOS, Windows and other Linux desktops have one, and a key turns it on at the very first screen. Rouge has none, and no voice. So today a blind person cannot set up the computer or sign in. **What you said before:** our apps must be accessible, so each button and text can be read out by such a program (10 and 14 December). Whether we also ship the program was left open. **First: In the first release, or later?** - **In the first release:** a blind person can set up the computer, sign in and use our apps. We ship Orca, the reader of most Linux desktops, and with it a voice, eSpeak NG, that speaks about 100 languages. The voice is clear but sounds like a robot, and how good it is differs from language to language. A more natural one can follow. The work is mainly in going through every app of ours and every part of the desktop with it, and repairing them where something is read wrongly. - **Later:** the time goes into what everybody sees. But we would have to say openly that a blind person cannot use the first release. And repairing apps when they are finished takes longer than getting it right while they are being written. **I recommend: in the first release.** **What it costs:** about 80 MB more on the installed system (of about 3,300), and working time of all three teams. I have no honest number for that time yet. If you say yes, Files and the desktop's menus are gone through first. Then you get the number, and what it does to the date, and can still say "later". **What you would accept with it:** - You said on 14 December that on our system we build such pieces ourselves. This would be an exception: we take Orca as it is, because the one newer reader we found says of itself that it is not ready for daily use. - Web pages and other makers' apps are read as well as on other Linux desktops, not better. - The licence of eSpeak NG (GPL 3) does not stop us from shipping it. It has one rule for whoever sells a device that lets nobody change its software. We look at that before anybody sells a computer with Rouge on it. **Second: If yes: which key?** - **Command+F5**, as on a Mac. People who come from Linux do not know it. - **Command+Option+S**, as on GNOME, a widespread Linux desktop. People who come from a Mac do not know it. - **Both:** we show Command+F5, and the other works too. Then no app can use either of them for something else. (On a PC keyboard, Command is the Windows key and Option is Alt.) **I recommend: both.** (1: In the first release, with both keys; 2: In the first release, with Command+F5 only; 3: In the first release, with Command+Option+S only; 4: Later: the first release has no screen reader)
- 2026-12-29T11:34Z answered: option 1 (In the first release, with both keys); Owner (2026-12-29, relayed via lead-coordinator): "let's make a built-in screenreader part of the launch goal. This way that screensreader will have priviledged access. We can re-use an existing thing and build a custom UI on top maybe." (Shortcut defaulted to option 1 — show Command+F5, also accept Command+Option+S — by lead-coordinator unless owner prefers Command+F5 only.)
- 2026-12-29T11:38Z The owner decided: a built-in screen reader is part of the first release (D478).
  - The base's first two pieces start now: the voice, and the reader itself with its service. Both are built and measured first, and go into a test image together.
  - The desktop's part is T2603 (the keys, and the screens that speak for themselves) and T2604 (its page in Settings). Its audit is T2602, the one of the apps T1105.
- 2026-12-29T11:38Z started
- 2026-12-29T11:43Z The reader's half: the newer accessibility library is needed (the client for the compositor's keyboard interface is in it). Elements and a user unit are written; building.
- 2026-12-29T11:44Z Voice: elements written for eSpeak NG 1.52.0, dotconf 1.4.1 and speech-dispatcher 0.12.1 (newest stable); building for aarch64.
- 2026-12-29T11:50Z os/peer has a check that a pidfd is one user service in session.slice, for the desktop to know the screen reader; tested, committed locally, not pushed.
- 2026-12-29T12:11Z Kit's first audit of the desktop by ear is there (T2602): 15 faults, two of them large, all handed out.
  - One of them, a list's row count that is told wrong, looks like the screen reader's own. It is checked here, and repaired with a small patch if it is.
- 2026-12-29T12:47Z Voice: the three elements build for aarch64. Trying them in a container with no network next.
- 2026-12-29T13:50Z Voice: spoken into a recording in English, German and Korean with no network. Speech stopped after a few short lines in a row; a one-line patch is being tried.
- 2026-12-29T14:23Z The reader's half is built and tried on aarch64 in a container: it says the focused control. Keyboard not tried: no compositor serves it yet. Two small faults of Orca (stale row count, value said twice) are patched; before and after heard with a test program.
- 2026-12-29T14:53Z Voice piece finished and committed locally for review: the speech fix holds, checks pass in a container with no network. Not yet run on an image.
- 2026-12-29T14:54Z Both halves are built and tried on one architecture: Orca reads a window, its buttons and their state; the voice speaks through the computer's sound, also after a line is cut off thirty times. Now they are joined, in the test images only.
- 2026-12-29T15:37Z The screen reader and its voice are one piece now and in image 29's test image: 12 of 12 checks pass in a container, ready in about a second, about 100 MB of memory together. Before it reaches main, two outside readings. Not tried on an image yet.
- 2026-12-29T17:00Z Both outside readings of the screen reader and its voice are judged and repaired. It goes into image 29.
  - The reader has a memory limit, and the voice keeps no log of what is spoken.
  - Shift, Super and Enter are no longer said before each thing, unless the person asks for it. Letters that are typed still are.
  - 15 of 15 checks pass in a container on ARM. The first run on an image is image 29's.
- 2026-12-29T17:25Z In image 29. Its first build is ending; the full run comes right after.
- 2026-12-29T19:05Z In image 29, whose full run began at 18:34Z; it goes on with that run's result.
- 2026-12-29T21:02Z First run on an image (x86_64): the voice's 12 checks (G47) and the reader's 15 (G48) all pass, in runs 52586903756 and 52603022981. It lands with image 29, whose repeated full run began at 21:00Z.
- 2026-12-29T22:42Z Coordinator: green again in image 29's second full run (52612449339). The reader and the voice are ready and wait for that image to land. The key that turns the reader on, and hearing it at the sign-in screen, come with the desktop's part (T2603) and with T2650.
- 2026-12-29T22:42Z blocked: Waits for image 29 to land, and then for the desktop's part (T2603).
- 2026-12-29T23:17Z checked: The image has a screen reader and a voice that works with no network, both built as elements, and their size is told
- 2026-12-29T23:17Z The reader and the voice are on main with image 29. The key that turns the reader on comes with the desktop's part (T2603).
- 2026-12-31T04:34Z blocked: Waits for T2603: the reader's keys, heard on a computer.
