---
id: T1757
title: The setup starts by itself on a new computer, with the stick's answers
status: in-progress
owner: t1558-installer
area: os
created: 2026-12-26
updated: 2026-12-27T08:56Z
blocked: The installer's screens on the stick: only with them can a stick's answers be followed to the first start of the new computer.
parent: T863
---

## Goal

A new computer opens its setup by itself, and what a person has already answered on the USB stick is not asked again.

After an installation the new system has no account, and nothing opens a screen that makes one. The base's half of the first account is built (T863). The pages are Apps' (T497).

## Done when

- [x] Where the computer has no account, the setup program starts in place of the sign-in screen, as the user rouge-setup, and nothing else of a desktop with it
- [ ] The answers given on the stick (language, keyboard, time zone, and what else the pages collect) are on the new disk and in force at its first start
- [x] What the setup can reach on the installed system is written down, and Kit and Apps have agreed to it
- [x] Once the account is made the setup ends, the person is signed in, and it never starts again
- [x] An image test goes from the first start to the signed-in account

## Log

- 2026-12-26T19:11Z Apps has read it against the setup's third iteration (T497): one program with two starting points fits.
  - Carried over from the stick: language, keyboard, time zone and computer name, as the person confirmed them, and the accessibility choices that keep the screens readable (larger instructions, more contrast, less motion).
  - An answer that is missing is unknown, not a no. No network name or password travels in the installer's plan; the setup reads only whether there is a connection.
  - A computer that comes with the system on it, with no answers, starts at Welcome.
- 2026-12-26T19:15Z How the answers get across is in the installer's design already (T1558, stage 5): the stick leaves them in a small file on the new disk's start partition.
  - That file is not protected, so the first start reads each value against a fixed list and only preselects it. The setup shows it as chosen and the person goes on; it never counts as an answer by itself.
  - The computer's name is free text and is not in that design yet: it needs a rule of its own.
- 2026-12-26T20:10Z A draft of what the setup can reach on the installed system went to Apps and Kit.
  - Its progress: a folder of its own in the encrypted machine area, emptied once the account is made. No password and no key in it.
  - The stick's suggestions: checked by the system before the setup starts, one small file; a missing value is unknown.
  - The four answers: set through the services that keep them, allowed only while the computer has no account.
  - Open: how the setup sees that a second answer to the same question was kept; the network page (waits for Q400).
- 2026-12-26T20:11Z Apps says the draft fits, and the names of the accessibility choices are settled: largerText, moreContrast, lessMotion. A missing one and a no are two different things.
  - Still mine: something the setup can watch to know that a repeated answer was kept, the keyboard's variant included.
- 2026-12-26T20:18Z Watching a repeated answer: the list of answers gets the kept values too (T1775). What is in force comes from the system's own service at once; what is kept comes from that list.
  - A person's own keyboard and language reaching their session is T1776; the desktop following the computer's keyboard is Kit's.
- 2026-12-26T21:21Z From Kit, for the build: the desktop's program asks for the computer's keyboard only where the unit is of the kind that reports when it is ready (Type=notify). So the setup's unit has to be one, as the session's and the sign-in screen's are.
- 2026-12-26T21:27Z Kit asks for the rule that lets the setup set language, keyboard and time zone: not on any branch yet, it is built here with the rest. Kit's part for these three (T1780) is begun.
- 2026-12-26T22:27Z assigned: t1558-installer
- 2026-12-26T22:27Z Begun: first a page with the units, their order and what a power cut leaves, then the build. It stands on the seventh joint branch, which has the installer and the first account's service.
- 2026-12-26T22:29Z Begun on base/setup-starts from base/joint-7: the design page is written for the coordinator to read.
- 2026-12-26T22:38Z Apps and Kit agree with the three calls: the setup signs the person in on the same connection, the stick hands its answers to the installer, and the program has one place. Their additions are with the agent; the first-account connection becomes a call of the framework (T1817).
- 2026-12-26T22:45Z Built and pushed (base/setup-starts, two commits): the setup unit and screen rules, the account service's signin at the end, the stick's answers, a stand-in, the page os/docs/setup.md and test G26. Unit and repository checks pass here; the hosted run is under way.
- 2026-12-26T22:51Z Added: state waits its turn, the socket's lines in os/accounts/first-account.jsonl, no core dump for the setup, more of G26. Run 52020617339 under way.
- 2026-12-26T23:09Z Read whole by the coordinator, 5e217e1b5: no fault found. The account service's root tests are green (run 52020617242); the image's run, with the new test G26, is still building. Both outside readings are being prepared, so that they do not wait for it.
- 2026-12-26T23:17Z The first outside reader is done. It found points that the coordinator's own reading had missed, in what happens when a step is slow or fails, and one in the test. They are judged; the second reader is still at it, and the repairs go to the agent in one message.
- 2026-12-26T23:27Z The second outside reader is done too. Both agree on the main points, all of them about what happens when a step is slow, fails or runs twice. The agent has one list of repairs; the branch is pushed again once its image run has been read.
- 2026-12-26T23:35Z Review points repaired, committed locally; to be pushed when run 52020617339 has ended and been read.
- 2026-12-26T23:36Z The repairs are written and the coordinator read them: right. The screen rules have tests of their own now. Two small points go into the same push. Then one run on the image, and the landing after the seventh joint branch.
- 2026-12-26T23:49Z Found by the apps coordinator in the source, before any test: the desktop's compositor keeps its own record of windows in the folder that was meant for the setup's progress.
  - The setup gets that folder under a name of its own, ROUGE_SETUP_PROGRESS, and the compositor keeps its record in memory, as at the sign-in screen.
- 2026-12-27T00:12Z Review points repaired and pushed: the setup's progress folder is now told as ROUGE_SETUP_PROGRESS. Run 52020617339 read, G26 red there; the next run is under way.
- 2026-12-27T01:10Z Run 52029811139 read: G26 red there, repaired (the stick's suggestions are now read in every case; test fixes). Main merged in and pushed; next run under way.
- 2026-12-27T01:47Z Run 52036085521 read: 31 of 35 checks of G26 pass; the setup's HOME and one accounts test repaired, more lines kept for the sign-in after a power cut. Pushed.
- 2026-12-27T02:33Z Why the first sign-in after a power cut ended by itself: the desktop's first picture came just after the limit of 3 seconds on the slow test machine.
  - That would meet a person with a slow computer too, at an ordinary sign-in.
  - A session that has just been started gets a longer limit now, from the setup and from the sign-in screen alike. One that runs already keeps the short one, which finds a desktop that hangs.
- 2026-12-27T02:36Z Run 52040019347 read: the first session after the setup was stopped just before its first picture. A sign-in now waits longer for a session it starts. Pushed.
- 2026-12-27T03:19Z The sign-in waits 3 s again; G26 plays the word it waits for until the desktop says it (T1934). Pushed.
- 2026-12-27T03:54Z Run 52049679472 at c6e0f952d is green: G26 all 41 checks, G20 and the accounts tests pass. The frame word is played by the test until the desktop says it (T1934). Ready for the coordinator.
- 2026-12-27T03:55Z Run 52049679472 is green on c6e0f952d: G26 passes every check, G20 and the account service's tests too. It goes in with the ninth joint branch.
  - In the test the desktop's word that its first picture is on the screen is still played by the test itself (T1934); until the desktop says it, the last step of the setup makes the account but does not sign the person in.
- 2026-12-27T04:02Z started
- 2026-12-27T04:02Z blocked: The ninth joint branch on main; its own run is green.
- 2026-12-27T04:47Z A sign-in that is given up while the session gets ready is taken back; committed locally, not pushed.
- 2026-12-27T04:49Z The repair is read by the coordinator and in the ninth joint branch (cbaaf71f6): a sign-in that is given up while the session gets ready is taken back. G20 and G26 run with it in that branch's full run.
- 2026-12-27T05:17Z blocked: In the ninth joint branch; its full run 52061671260 is under way. Then it is merged.
- 2026-12-27T07:02Z In the tenth joint branch (1b3937a52), whose full run 52072405472 has begun. It lands on main when that run is read and green.
- 2026-12-27T08:51Z blocked: Lands on main with the tenth joint branch, whose last five test parts are running (52081250835).
- 2026-12-27T08:55Z checked: Where the computer has no account, the setup program starts in place of the sign-in screen, as the user rouge-setup, and nothing else of a desktop with it
- 2026-12-27T08:55Z checked: What the setup can reach on the installed system is written down, and Kit and Apps have agreed to it
- 2026-12-27T08:55Z checked: Once the account is made the setup ends, the person is signed in, and it never starts again
- 2026-12-27T08:56Z checked: An image test goes from the first start to the signed-in account
- 2026-12-27T08:56Z On main (cea48e6ac). The image test G26 passed all its checks in the joint run 52073455947, with the desktop's own word for its first picture.
  - Shown: the setup comes by itself, makes the account, signs the person in, and never comes again.
  - Not shown yet: answers given on a real stick, through the installer's screens, met again at the first start. The test puts the stick's file there itself.
- 2026-12-27T08:56Z blocked: The installer's screens on the stick: only with them can a stick's answers be followed to the first start of the new computer.
