---
id: T1733
title: Apps: the service that keeps a person's answers to an app's permissions
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-27T13:42Z
waiting: the owner
parent: T277
---

## Goal

A person decides once what an app may do, and the system keeps to it.

The owner decided the form in D143 and D196: one dialog at an app's first start, with where the app comes from, whether there is a potential risk, and a switch for every permission it asks for. An update that asks for more shows it again.

The base's half exists as far as Flatpak: every app is held to a list, and what an app gets beyond it stands in a file of its own that only root writes (os/docs/flatpak-ceiling.md). Nothing writes that file yet, so on a released image no app would get anything it asks for.

This is the service that writes it: it is asked when an app starts for the first time or asks for more, keeps the answers for each person, puts them where Flatpak and the portals read them, and lets Settings change them. The dialog itself is drawn by the desktop (Kit).

It is what the notifications, the camera and the microphone of apps wait for.

## Choice

Four choices about the dialog that asks what an app may do.

You decided that an app asks once, in one dialog at its first start. While we designed it, one fact got in the way: an app's package says that it wants your files or notifications, but it never says that it will record sound or use the camera. So the first dialog cannot know.

- a) When do we ask for the microphone and the camera?
Example: a week after you installed a chat app, you press its record button for the first time.
My advice: at that moment, once. The other way is to put them into the first dialog for every app that could, and then most games would ask for a microphone.

- b) When does the dialog warn of a risk?
Example: a chat app that a stranger packaged, not the company that makes it.
My advice: when nobody has confirmed who publishes the app. That is about 1 in 4 of the most used apps. Warning of every app that has both your files and the internet would hit more than half of them, and nobody would read it any more.

- c) Which switches are on when the dialog opens?
Example: a photo editor asks for your files and for notifications.
My advice: on if its maker is confirmed, off if not. The microphone, the camera and the location always start off.

- d) Does an app that asks for nothing show the dialog at all?
Example: a calculator. About 1 in 3 of the most used apps have nothing to switch.
My advice: no, it just opens, unless there is a risk to tell.

Nothing waits for this today: notifications come first, and they need none of the four.

1. All four as advised (Recommended)
2. I answer point by point

Lean: 1

## Answer

- 2026-12-27T13:34Z wrote: a. I don't understand your question. My initial flow was clear: first dialog asks for everything declared in the flatpak manifest that the app requests. That includes mic cam. If not allowed then, they can ask once for that specific permission later on. b. Yes, when nobody confirmed who published. Our own registry flatport will sign apps. c. Yes for recommendation. d. No.

## Thread

- 2026-12-27T13:42Z agent: Your answer is recorded as D443, and your flow stands: the first dialog asks for everything the app declares, microphone and camera included. What was refused can be asked for once more.
  - What I failed to say clearly: today's packages have no word for "microphone". They only say "sound", and a game says the same as a chat app. So this is how I carry your rule out:
  - Apps in our own registry have to say that they record or film. They ask in the first dialog.
  - For well-known apps from elsewhere, such as chat and meeting apps, we keep a list. They ask in the first dialog too.
  - An app that neither says it nor is on the list gets no microphone, and may ask once when it first wants it.
  - If you see it differently, say so here. Nothing of the dialog is built yet.

## Done when

- [x] A design that answers Q141, (a) to (f), and says how the answers of two people on one computer stay apart; the owner's questions in it are few and plain
- [ ] The interface is agreed with Kit (the dialog) and Apps (Settings) before it is built
- [ ] The service writes the answers; Flatpak and the portals keep to them; tried in a VM with three real apps
- [ ] Read by both outside readers before it merges

## Log

- 2026-12-26T17:27Z started
- 2026-12-26T17:28Z Read the decisions, the ceiling's page and the notifications proposal. Kit asked, through the coordinator, for a section on what the dialog is given and gives back (T1734): it goes in the design.
- 2026-12-26T17:31Z Finding, to be settled in the design: an app's package names no portal it uses, so the first dialog can only list what the package says; and Flatpak decides which portals an app may call when it starts, so an app that was refused there can never ask 'once more'.
- 2026-12-26T17:40Z The design is written and handed to the coordinator (not in the repository yet). Nothing is built or tried.
  - Answers are kept per person by a small service with a user of its own, not root. Flatpak reads that person's folder.
  - flatpak run itself holds the first start until the answer.
  - The microphone, the camera and the background are in no package's list, so they are asked alone at first use.
  - Counted on Flathub's 200 most used apps: 137 would show the first dialog, with 1 switch in the middle and 3 at most.
  - Four questions for the owner are in it. First piece: notifications, with no change to Flatpak.
- 2026-12-26T17:41Z The design is written, read and accepted.
  - Each person has their own answers, kept by a small service without root. The start of an app waits for the answer.
  - A finding: an app's package does not say that it records sound, uses the camera or runs in the background. The first dialog cannot list these, so they need a question of their own.
  - Counted on the 200 most used apps of Flathub: 137 would show a dialog, with one switch as a rule and three at most.
  - The first piece is notifications, and it starts now. Four questions go to the owner.
- 2026-12-26T17:41Z asked: Four choices about the dialog that asks what an app may do. You decided that an app asks once, in one dialog at its first start. While we designed it, one fact got in the way: an app's package says that it wants your files or notifications, but it never says that it will record sound or use the camera. So the first dialog cannot know. - a) When do we ask for the microphone and the camera? Example: a week after you installed a chat app, you press its record button for the first time. My advice: at that moment, once. The other way is to put them into the first dialog for every app that could, and then most games would ask for a microphone. - b) When does the dialog warn of a risk? Example: a chat app that a stranger packaged, not the company that makes it. My advice: when nobody has confirmed who publishes the app. That is about 1 in 4 of the most used apps. Warning of every app that has both your files and the internet would hit more than half of them, and nobody would read it any more. - c) Which switches are on when the dialog opens? Example: a photo editor asks for your files and for notifications. My advice: on if its maker is confirmed, off if not. The microphone, the camera and the location always start off. - d) Does an app that asks for nothing show the dialog at all? Example: a calculator. About 1 in 3 of the most used apps have nothing to switch. My advice: no, it just opens, unless there is a risk to tell. Nothing waits for this today: notifications come first, and they need none of the four. (1: All four as advised (Recommended); 2: I answer point by point)
- 2026-12-26T17:42Z The design is accepted. The first piece is made smaller: rouge-answers alone (Read, Save), with the desktop's receiver and dialog. The interface comes first, then the service on the branch base/answers.
- 2026-12-26T17:44Z The interface of the first piece is written as a draft: Read, Save and Forget, with the word notifications. The service is being built on base/answers. The answers are tied to the file system of the person's folder, which the kernel names, so a new account with an old number starts with none.
- 2026-12-26T17:48Z Kit and Apps have read the interface, and its fields are fixed now.
  - Read gives a revision, Save can carry it, and a stale switch is answered with Changed.
  - Save gives the new revision back too, so that Settings need not read again after each switch.
  - Forget always raises it. The largest answer is 1 MiB, never cut.
- 2026-12-26T17:48Z The interface of the first piece is read by Kit and Apps and is final. The service is being written; Settings' side is T1743 and T1744, the dialog T1734.
- 2026-12-26T17:57Z For the later change notice (Watch): it also tells of a Forget, so that an open Settings window never shows an answer of an app that was removed meanwhile (asked by Apps, T1743).
- 2026-12-26T18:03Z The service is written and committed on base/answers (not pushed): 22 unit tests pass, and the interface's file, the code and the page say the same.
  - The image part AN1 to AN7 is written too. Next it is tried in a virtual machine of the TEST image, with the real unit, two people signed in and a power cut.
- 2026-12-26T18:18Z Tried in a virtual machine of the TEST image, with the real unit and all its locks: AN1 to AN7 pass.
  - The kernel's UUID of the folder can be read with /home hidden, for two people, for folders opened after the service started, and for one that was closed and opened again while a program still held the first.
  - The access list works on the run folder: nobody else can list a person's folder, or read a file in it by its name.
  - A cut during saves left a whole file (revision 223, the last one answered was 207), and a new account with the removed one's number had no answers.
  - A Read takes 0.4 ms, with 1,000 apps 0.9 ms; a Save 6.5 ms.
- 2026-12-26T18:34Z The second commit is made, on base/answers-apps, from base/joint-2 (neither branch is pushed): rouge-apps has an app's answers forgotten at its removal, at a new install, and at its own start for what is no longer installed.
  - All 108 unit tests of rouge-apps pass, twice. In the virtual machine the units did it too, and an image without rouge-answers works as before.
  - Found on the way: rouge-apps' own unit reads what sources send and could reach the socket of the answers. It is closed to that unit now, tried from inside it.
  - A test of rouge-apps, what_the_person_asks_for_does_not_wait, fails about once in 30 runs, without this change too: its stand-in for the first half can take a word after the service has ended it.
  - Still to come: the two outside readers, the build of the element, and AN1 to AN7 in a run of the workflow.
- 2026-12-26T18:43Z The service that keeps a person's answers is written and read by me: base/answers (532a159e1), and the apps service's part on base/answers-apps (ea05442e5).
  - Seven checks in a machine pass, AN1 to AN7: two people with their own answers, a folder closed and opened again, an account removed and its number given again, a power cut during a save.
  - Both outside readers have it now. Then the element's first build in the cloud, and a joint branch.
- 2026-12-26T19:02Z Both commits are read by the coordinator and by three outside readers. One round of repairs begins, on one branch: base/answers is merged into base/answers-apps, and work goes on there.
- 2026-12-26T19:02Z Three independent readings are in; none found a way to another person's answers or in for a sandboxed app. The review points go back to the task's agent in one round.
  - Both halves, the service and the change in the apps service, become one branch, with a test of the two together.
- 2026-12-26T19:31Z Review points repaired, on one branch (base/answers-apps, local, signed, not pushed).
  - Unit tests of both services, service-check, own-elements and clippy pass.
  - AN1 to AN8 pass in a VM (47 checks), with one hard power cut.
  - The service's memory is measured with every connection in use: a peak of 20 MiB of its 64.
  - Not run yet: the element build, and the same tests in the workflow. Ready for the coordinator's reading.
- 2026-12-26T19:34Z The review points are repaired and the result is read and accepted: one branch now, both services together.
  - What a person's answers are kept for holds when an app is removed, comes anew or goes by the command line; the system's own apps keep theirs. Memory is a third of before. Tests AN1 to AN8, 47 checks, pass on arm64.
  - It is built in the image for the first time now, together with the sleep guard (T090), on base/joint-5.
- 2026-12-26T22:29Z The first piece is on main: the service that keeps each person's answers. Its tests AN1 to AN8 pass in the full run. The next piece is the start of an app that waits for its answer; what the dialog asks is with the owner.
- 2026-12-27T13:34Z answered: a. I don't understand your question. My initial flow was clear: first dialog asks for everything declared in the flatpak manifest that the app requests. That includes mic cam. If not allowed then, they can ask once for that specific permission later on. b. Yes, when nobody confirmed who published. Our own registry flatport will sign apps. c. Yes for recommendation. d. No.
- 2026-12-27T13:42Z checked: A design that answers Q141, (a) to (f), and says how the answers of two people on one computer stay apart; the owner's questions in it are few and plain
- 2026-12-27T13:42Z The owner's answer of 13:34Z is recorded as D443.
  - The first dialog asks for everything the package declares, the microphone and the camera included. A package says it in a word of ours; for well-known apps that do not say it, the system carries a list.
  - The dialog warns when nobody has confirmed the publisher. Switches start on for a confirmed one, except the microphone, the camera and the location. An app that asks for nothing opens without a dialog.
  - Next: the start of an app that waits for its answer (the second step).
