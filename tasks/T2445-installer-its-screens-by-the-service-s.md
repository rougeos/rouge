---
id: T2445
title: Installer: its screens, by the service's fields
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-29T19:28Z
parent: T1558
---

## Goal

A person starts a computer from our stick and puts Rouge on it. The service that does the work exists; the pages that a person sees do not.

They are the system's own screens, drawn before there is a desktop, from the same pieces as the setup of a new computer.

**What is there to build on**

- The interface: `com.rougeos.Installer.varlink` on `base/protect-screens`, on GitHub with the twenty-second joint branch.
- A stand-in service that sends every case without a disk: `os/tests/installer-standin.py`.
- Words for each field and refusal, as a proposal; they come with that branch.

**What the pages must be able to say**

- Which disk, what is on it, and what is lost. Installing beside Windows is a choice of its own.
- Why it cannot go somewhere, and what helps. A refusal ends with nothing changed.
- How far it is, how it ended, and what to do next.
- Whether the computer will be protected at its start.

**Two sentences to settle in the design**

- Before the start is protected beside Windows, for example: "This computer will then start only software signed by Microsoft or by Rouge. You can change that later in the computer's own settings." It is true in this form: what Microsoft signed keeps starting, which is more than Windows alone.
- Before somebody deletes a computer's keys beside an encrypted Windows: "Without this key you cannot open Windows or its files again." comes first, then what will happen and where to find the key. The person goes on only after ticking that they have it.

**Order**

- Nothing beside Windows is offered to a person before it can also be taken away again.
- No agent is needed on it before the pages of the first start are through.

## Done when

- [ ] Every state, refusal and ending that the stand-in service sends has its page or its sentence
- [ ] The owner has seen the pages and said that the design is right
- [ ] The pages run on the stick's own mode with the real service, in a virtual machine

## Log

- 2026-12-28T17:48Z Two additions for the words.
  - Where a person finds the key: "Find it now, on your phone or another computer: aka.ms/myrecoverykey. If your work or school set up this computer, look at aka.ms/aadrecoverykey or ask them." Microsoft's own help page gives these addresses.
  - The line to tick shows the first 8 characters of the key's ID, as that page has people compare them.
  - The sentence on protection beside Windows is for later: today the service protects the start only where Rouge has the disk for itself.
- 2026-12-28T18:11Z From the base (T1619), for when these screens are begun; the words are in the untracked build/t1619/words/installer-words.md:
  - The recovery key of Windows has a shorter address, and the tick shows the first 8 digits of its Key ID.
  - One refusal more is coming in the plan: Windows on two disks. The way beside Windows is then not offered in this first stage. The field and its example come with the interface.
- 2026-12-29T02:03Z assigned: t2424-accounts-reset
- 2026-12-29T02:03Z The first piece may begin, by the coordinator: the pages' logic for erasing a whole disk, against the stand-in service.
  - In it: why a computer is refused, choosing the disk with what is on it, the last question, how far it is, and how it ended.
  - Not in it: beside Windows, protecting the start, and the look. The look follows the setup of a new computer, whose comparison is with the owner (T497).
  - Asked of the base: what starts the pages in the stick's own mode, who may talk to the service there, and how the language and the keyboard chosen here reach the installed system.
- 2026-12-29T02:05Z The base's answers: the stick's own mode gets a unit that starts the desktop's compositor with the installer's program (T2512); the program runs as the setup's user, who alone may talk to the service; the language, the keyboard and the accessibility choices go with Start, and the setup shows them chosen.
  - Two programs, one for the stick and one for a new computer. Neither starts the other.
  - A program that starts again in the middle joins what runs, and never starts it twice.
- 2026-12-29T02:27Z started
- 2026-12-29T02:29Z First piece written on kit/t2445-installer: the service's calls (@rouge-kit/system/installer) and kit/apps/installer (first page, disks, last question, progress, ending, refusal, blocked, lost). Types pass. Not yet run: canvas entries and the check against the stand-in come next.
- 2026-12-29T04:17Z Third run (gh-52438548429): 8 of 9 pass; the three safety faults are each caught. Left red: the check that a program started again joins the run (the run is not seen to begin there). Diagnosing: gh-52447560077. Nothing is handed in until it is green.
- 2026-12-29T04:25Z Stopped here (token budget). kit/t2445-installer 71e6e79aa9, not to be joined: 8 of 9 pass. In the red one, one Start leaves the program, the question stays up, and no run is ever said by Watch (gh-52447560077); why is not known. Three of the four faults were seen caught; the one for joining a run is unproven while its check is red.
- 2026-12-29T04:31Z Nobody works on it at the moment: what is left waits for the owner, an image or a later build, and the coordinator holds it.
- 2026-12-29T06:12Z assigned: kit-coordinator
- 2026-12-29T06:13Z assigned: t2445-rejoin
- 2026-12-29T06:14Z Cause of the red check: the check's own relay never passed on that the program had closed, so each call kept one of the service's eight places for 10 s; Start found none and was closed unread. Against the stand-in alone: 8 of 10 calls answered when callers stay, 10 of 10 when they leave. Relay repaired (82eb01fdea); jobs gh-52462736172 (arm64) and gh-52462743369 (x86_64).
- 2026-12-29T06:49Z kit/t2445-installer 4d8cf70777 (kit/joint-70 merged, no clashes): installer part 9/9 three times on arm64 (gh-52465674676) and once on x86_64 (gh-52465692563). The join fault is now caught; types pass. One unit test fails, in kit/packages/canvas (device scale), which the branch does not change. Handed to kit-coordinator.
- 2026-12-29T06:49Z The one red case was in our own check, not in the installer: its relay did not pass on that a call had been closed, and the service ran out of places. 9 of 9 on both processors now (52465674676, 52465692563), and the joining fault is seen red.
  - Next, before it joins the 71st: a page that is not held for good when the word to start never reached the service.
- 2026-12-29T08:01Z kit/t2445-installer 81d437a901: a Start that the service may never have had now gives the disk choice back after 10 s. 11/11 three times on arm64 (gh-52475208343) and once on x86_64 (gh-52475230937); three faults each caught by their own case; types pass. The canvas unit test passes on kit/joint-70 (gh-52467700875); its earlier failure was my job's ended sway session.
- 2026-12-29T08:01Z assigned: kit-coordinator
- 2026-12-29T08:01Z Ready for the 71st build: 11 of 11 cases on both processors, and each of the three newest faults is caught by its own case.
  - Where the start of an installation is never confirmed, the pages go back to the choice of the disk with a sentence, and a new start asks the last question again.
  - Not yet: the pages looked at on a screen, and a run against the real service. The owner has not seen them.
- 2026-12-29T10:47Z The coordinator looked at the pictures of every page before the 71st build, and repaired what they showed (a2ac14fac6).
  - The boxes had no words beside them, also the one that agrees to lose other disks. The two lists were empty, and three long sentences were cut off at the edge.
  - The list of disks has a picture of its own now, and the pictures' job looks at all these pages. Its new check is red on the nine faults and green after the repair (gh-52503932761).
  - Left: the pages on the stick with the real service, and the owner's look.
- 2026-12-29T10:59Z The pages are on main with the desktop's 71st build (7fa4482bd6). The base confirms that the stick runs in English with a US keyboard, as the two lists show.
- 2026-12-29T10:59Z assigned: kit-coordinator
- 2026-12-29T16:23Z The plan's warnings are shown on the last page before erasing, where they were dropped before: little room on the disk, and two about the start-up keys beside Windows (T2625). Drawn and looked at; in the seventy-fourth's joint branch.
- 2026-12-29T17:20Z The end page and the page before erasing are to say what happens to the start-up keys (T2625): today the app reads none of the service's fields on it. Asked of the base: the exact form of the new reason. For the seventy-fifth build.
- 2026-12-29T17:22Z The start-up keys are on the pages, in the seventy-fifth's joint branch: before erasing, that they will be set or that Secure Boot is off; at the end, that they are set, or why not. Drawn and looked at, light and dark; no sentence is cut.
  - Its check with real presses runs now. Open with the base: what sets the keys after a person has restored the factory ones.
- 2026-12-29T17:23Z The base's answer: only the stick writes our keys, and with the factory keys back and Secure Boot on our system would not start. So the end page says why no keys were changed, and gives no advice.
  - The two warnings before erasing keep theirs, and now say that it is done before installing.
- 2026-12-29T17:45Z The installer's whole check passes on arm64 and x86_64 on the joint branch, with the three new ones about the start-up keys (gh-52574369575, gh-52574398342; those jobs' reds are the dock's).
- 2026-12-29T18:47Z On main (6e252fc20d): the warnings about little room and about start-up keys beside Windows. The start-up keys' own pages come with the 75th.
- 2026-12-29T19:28Z On main (cbceefe867): the start-up keys' pages. Left: the owner's look at the pages, and the stick's own mode with the real service.
