---
id: T2512
title: Installer: the stick starts our own screen for its pages
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T09:04Z
parent: T1558
---

## Goal

A person starts a computer from our stick and sees the installer's pages. Kit draws them (T2445). What is missing is what puts them on the screen.

**What is there**

- The stick has a mode of its own, in which only what is on a short list runs (T1561).
- In that mode a stand-in writes one line of text where the pages will be: `rouge-setup-screen.service`.
- The setup of a new computer is started in the way that is needed here: the compositor with one program, as `rouge-setup`, without anybody signed in (`rouge-setup-first.service`, T1757).

**To do**

- The same for the stick, in place of the stand-in: `ROUGE_SETUP=stick` tells the program where it runs.
- The program comes from Kit. Until it is there, a small one of our own shows that the screen works and that the service answers it.
- What the compositor needs in the stick's mode: a graphics driver, input devices, a session of the login service, a place in memory for its files. No network, no sound, no account.

It blocks the first installation that a person can do with our own pages. Nothing else waits for it.

## Done when

- [x] The stick starts the desktop's compositor with one program full screen, as the user rouge-setup, under Secure Boot; seen on an image in a virtual machine
- [x] That program talks to the installer's service without a sign-in, and no other user can
- [x] If the program or the compositor ends, it comes again and joins the installation that is running; if it cannot come at all, the person reads why on the screen
- [x] The list of what may run on the stick names what this needs and nothing more; the test that compares the two is green
- [ ] The least memory for an installation is measured again with the screen on

## Log

- 2026-12-29T02:05Z started
- 2026-12-29T02:06Z Settled with the desktop's team: the stick's unit starts a program of its own, apart from the setup of a new computer, and nobody has to sign in for it. A design page comes first.
- 2026-12-29T02:07Z Design page written and sent to the coordinator. Kit settled that the stick starts its own program. Open: the desktop's screen program may need a small change first; waiting for the answer.
- 2026-12-29T02:09Z Answer received: a session without a user service manager; Kit makes the compositor's part. First trying whether the compositor comes up in such a session.
- 2026-12-29T02:09Z The design page is read and approved. No service manager runs for the person on the stick, so that nothing starts there that the list does not name. The desktop's compositor needs one small change for it, asked for today. First comes a trial of that kind of start in a virtual machine.
- 2026-12-29T02:26Z Tried in a virtual machine: the compositor comes up in a session without a user service manager, and shows a test picture full screen.
- 2026-12-29T02:26Z The trial passed in a virtual machine: with no service manager for the person, our compositor gets the screen, the graphics card and the input devices, and shows a full-screen picture. The one thing that failed is the one that the desktop's team has changed already. That was with today's compositor; one more start with the changed one follows.
- 2026-12-29T02:26Z The compositor's part is in the desktop's 68th build (kit/joint-68 f4a56d9a3b): a setup starts with no service manager of its own, and says so in the log. The check of an early start is green.
- 2026-12-29T02:26Z The base's trial on a virtual machine: without a service manager the compositor had the seat, the card and the input devices and showed a full-screen picture. The one thing that failed is what this change repairs.
- 2026-12-29T02:32Z The code and its tests are written and committed on a work branch. Waiting for a build slot to compile and to try Kit's compositor change. The new checks have not run yet.
- 2026-12-29T02:58Z Tried in a virtual machine with the desktop's new compositor: the screen comes up, comes again after an end, and the text shows on the terminal when it cannot come. Two faults found this way and repaired. The new checks have not run on an image yet.
- 2026-12-29T02:59Z Tried by the base system in a virtual machine with the real units: the screen starts with no service manager of its own, the program fills it, and the program and the compositor each come back after a kill. One small thing is left on the desktop's side, ready is said late: T2522.
- 2026-12-29T03:01Z Two small repairs in the new checks, committed. The branch waits for the desktop's next version; the new checks run on the joint image.
- 2026-12-29T06:41Z Looking at the two text rows that are red on the joint image. Reproducing in a small virtual machine.
- 2026-12-29T07:02Z The two red text rows are explained and repaired on a work branch, shown red and then green in a small virtual machine. One was the test reading a terminal that shows a picture. The other was the text program ending early when the installer's service goes away; now it goes on. Not yet run on an image.
- 2026-12-29T08:51Z checked: The stick starts the desktop's compositor with one program full screen, as the user rouge-setup, under Secure Boot; seen on an image in a virtual machine
- 2026-12-29T08:51Z checked: That program talks to the installer's service without a sign-in, and no other user can
- 2026-12-29T08:51Z checked: If the program or the compositor ends, it comes again and joins the installation that is running; if it cannot come at all, the person reads why on the screen
- 2026-12-29T08:51Z checked: The list of what may run on the stick names what this needs and nothing more; the test that compares the two is green
- 2026-12-29T08:51Z On main with image 24. Its test passes under Secure Boot (I9, run 52469718764). Left: the least memory for an installation, measured with the screen on.
- 2026-12-29T09:04Z The least memory is measured once, with the desktop's own installer screens. They come with the seventy-first desktop build, in image 27. With today's stand-in the figure would decide nothing.
