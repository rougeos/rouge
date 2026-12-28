---
id: T104
title: Great built-in SMB: shared storage that professionals can work on directly (D169)
status: in-progress
owner: t104-shares
area: os
created: 2026-12-17
updated: 2026-12-28T14:34Z
---

## Goal

Part of the vision, not for now.

The owner, 2026-12-17: "great builtin SMB support. Existing linux solutions aren't amazing. SMB is essential for professionals to work on shared storage, like movie editing directly from a NAS and other such workflows. We will need something great and bulletproof there."

(D169).

Where the image stands (checked on the lab desktop that day): the kernel's SMB client is built as a module (cifs 2.61, with DFS, Kerberos upcalls and the local cache), and nothing else is there: no mount helper, no user-space SMB library, no way for a user to find, sign in to or mount a share.

Open points are Q164.

The work, in the coordinator's reading:
- a share appears to every app as ordinary files at a real path, mounted through the kernel's client by an OS service on the user's behalf (no terminal, no root);
- found on the network and added from the Files app;
- credentials kept per user;
- fast enough for video editing off a NAS, with numbers to prove it;
- and above all it survives what breaks SMB on Linux today: the server going away, the network changing, sleep and wake, a slow link, without frozen apps or lost writes.

## Done when

- [ ] A design put to the owner, with what 'great' and 'bulletproof' are measured by: throughput and latency targets on 1, 2.5 and 10 Gb links, and the list of failures it must survive
- [ ] A user finds a share, signs in and mounts it from the desktop, and every app (sandboxed ones included) reads and writes it at full speed
- [ ] Measured against macOS on the same NAS and network: sustained read and write, many small files, scrubbing a large video file
- [ ] The failure tests pass in every build and on the lab: server restarted, cable pulled and put back, sleep and wake, network changed, share full, credentials changed

## Log

- 2026-12-28T10:20Z Owner (2026-12-28) asked to start design work on SMB shares, in the same way we started removable drives (T2034/T2035/T2031). Moving off the parked list: OS leads the design proposal and Q164 questions with Kit and Apps aligned from the start.
- 2026-12-28T10:20Z started
- 2026-12-28T10:20Z assigned: os coordinator (design agent)
- 2026-12-28T10:20Z The design begins, in the way the external disks were done: the base's half first, with Files and the desktop in it from the start, and one set of questions for the owner at the end.
  - Research of what people suffer from today, the failures it has to survive, and a trial of the kernel's client against a server of ours in a virtual machine.
  - It does not hold up what is being built now.
- 2026-12-28T10:21Z Read the task, the decision, the external disks' page and interface, and the networks spec. Next: the kernel client's source and public reports of what people suffer from; Files and the framework are asked for their needs now.
- 2026-12-28T10:30Z First reading round done: the kernel's client at 7.4 in source, and public reports from the three large systems.
  - The kernel's client stays the choice for the data. Two waits need care: a program that reads while the server is gone, and written data that has not left the computer.
  - By default the client gives up on written data after three minutes. With the other setting it waits without an end. The trial shows both.
  - The outline is with the coordinator. A small Samba server in a container is being prepared for the trial.
- 2026-12-28T10:54Z The draft of the interface is with Kit and Apps; it passes the check of its form. Their first answers are in it: one word for how a share is, what is not saved yet apart from it, a password only as a parameter.
  - Read in the kernel's source: before a sleep it writes out everything, without a limit. With written data waiting for a server that is gone, the computer would not go to sleep. That is the first thing the trial tests.
  - The trial waits for a free virtual machine.
- 2026-12-28T11:09Z The virtual machine is free, the trial begins, with sleep first.
  - The interface draft holds the answers of Apps: an offered share expires, a sign-in names its connection, two windows of one share keep their own folder.
  - The trial also checks that Home stays usable while a share does not answer, and that an app gets one film or one chosen folder and nothing above it.
- 2026-12-28T11:34Z First results of the trial, on our image's kernel in a virtual machine, against a Samba server.
  - Sleep: with an open file and nothing unwritten, the computer goes to sleep while the server is gone. With written data waiting, it does not: it was still awake after 405 s, and slept as soon as the waiting was ended from outside. The design needs its own way of writing out before sleep.
  - The server gone for 10 s: no call fails, nothing that a program was told is saved is missing on the server, the longest wait was 13 s.
  - 60 s and 5 min are running.
- 2026-12-28T12:28Z Second part of the trial.
  - An editor in a real Flatpak sandbox gets a folder of a share while it runs, at the same path as outside, at full speed. Another app sees nothing of it. It can be taken back at once, also while the server is gone.
  - Sleep has an answer without a kernel patch: our service writes out each disk with a limit, freezes the person's apps, then ends the calls that wait for the server.
  - The kernel's usual way (give up after a while) loses data without a word: 718 of 990 records after 5 minutes. The other way (wait) lost none.
  - Found: with a connection that comes and goes, the kernel's client can get stuck until it is ended from outside. The page says what that means for the design.
- 2026-12-28T12:48Z The trial is paused, because the session is restarted. Results, scripts, the draft of the interface and the parts of the page are saved, with a handoff for whoever goes on.
  - Settled by the trial: the editor's way into the sandbox, sleep without a kernel patch, which looks at a dead share hang, and that file calls on a share need a process of their own. Kit agrees to that.
  - Open, and it decides the data path: after a server that hangs or comes and goes, the kernel's client can get stuck and writes nothing more until it is ended from outside.
  - Next: the smallest repeat of that, then the page.
- 2026-12-28T12:50Z Paused with the trial's results saved. Open first: after a server that hangs, the kernel's client can stop writing to that share for good; the design waits for the smallest case that repeats it.
- 2026-12-28T12:57Z started
- 2026-12-28T12:57Z Going on: first the page's missing parts and the kernel client's source for the loop, then the smallest case that repeats it when the virtual machine is free.
- 2026-12-28T13:01Z The desktop team has a task for its part, calls on a share in a process of their own (T2381). It begins when this design is settled.
- 2026-12-28T13:07Z Why a share can get stuck after a break is being looked for. A small virtual machine for it is being prepared.
- 2026-12-28T13:09Z assigned: t104-shares
- 2026-12-28T13:32Z The page is put together: data path, the table of failures, how long a call may wait, sleep, the editor's way, and how a share is known again. The runs that prove the cause wait for the virtual machine.
  - Two points do not meet our own promise yet and are on the page: falling asleep takes 7 s longer with a share connected, and 20 s with a server that is gone.
- 2026-12-28T13:38Z The page is written. Next, without a new kernel: whether smaller pieces, or no cache, keep a copy from getting stuck after a break.
- 2026-12-28T13:41Z The runs begin, in our own image: small series of breaks with three settings side by side.
- 2026-12-28T14:11Z The runs are done, in our own image: with the usual settings 10 of 13 breaks left the share stuck, with a setting of the client that is there today none of 29. Everything was on the server in all cases.
  - Two points stay open: what that setting costs in speed (the Mac was too busy to measure it), and the time to fall asleep. The page has a proposal for the second.
- 2026-12-28T14:27Z A server that hangs instead of being away, in our own image: with the setting planned for stage 1, none of 30 runs left the share stuck, with hangs of up to a minute. With the usual settings 3 of 3 did. Everything was on the server in all cases.
  - The page is ready for its first reader. What the setting costs in speed is still to be measured.
- 2026-12-28T14:34Z The page is corrected after its first reader: what is promised and what is only the aim, what comes with which stage, how long falling asleep takes in each case. The details of the service and the passwords are in an appendix.
  - The four questions now have a text of their own that can be read without the page.
