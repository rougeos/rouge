---
id: T104
title: Great built-in SMB: shared storage that professionals can work on directly (D169)
status: in-progress
owner: t104-shares
area: os
created: 2026-12-17
updated: 2026-12-29T16:14Z
blocked: Waits for one answer of the owner. No agent is at work on it until then.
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
- 2026-12-28T15:09Z Kit's plan for calls on a share (T2381, kit/docs/proposals/shares.md) is agreed. Its nine points about the state file, by number:
  - 1. Yes. `interrupted` within 2 s, also for a server that hangs. The service asks the server itself, on a connection of its own that touches no file, so nothing of it waits in the kernel.
  - 2. Yes. Back to `connected` only when one real call on the share was answered.
  - 3. Yes. The number is kept over an interruption and over a restart of the service, and never given twice.
  - 4. Yes, Kit's way. A server that answers the service but is slow with its files (disks that start) stays `connected`. 2 s means "say so"; an app of ours ends the call after 30 s.
  - 5. Yes. From `disconnecting` on, users of the folder have 5 s to let go. Then the answer is `busy`, with the names of the apps.
  - 6. Yes. A counter for each connection that goes up each time waiting calls were ended by force.
  - 7. Yes. The file goes when the service ends, also when it ends by a fault. So a missing file means "not known", not "gone". A connection is gone only when a file is there without its number.
  - 8. Yes, as the draft has it.
  - 9. Yes to the need. The form comes with the trial of how a single file gets into a sandbox.
  - The trial that Kit needs first (does a process that wrote to a share and was ended stay until its data has arrived) runs on this task's test server.
- 2026-12-28T15:33Z Two trials are through, in our own image.
  - How a single file of a share gets to an app in the sandbox is still to be settled.
  - A server that hangs or is cut off is known within 2 seconds, by a question of our own that never touches the share. A NAS whose disk only stands still is not called gone.
  - The four questions are rewritten after their first reader.
- 2026-12-28T15:38Z Decided by lead-coordinator, 2026-12-28 (D470), on two of the three questions:
  - Opening folders of this computer from other computers comes later, not in the first version. Using a NAS, a Mac's or a Windows computer's folders comes first, and a server that others can reach gets a security review of its own.
  - Signing in with a company account (Active Directory and the like) comes later, as a step of its own. Connecting again after a restart, the list of servers nearby and picking a whole project folder come before it.
  - Which NAS we buy for the lab goes to the owner.
- 2026-12-28T16:16Z On a shared folder the system's own 'rename, but never replace' does not hold when two programs want one name at the same moment. The way by a second name held in all of 2,000 rounds, so Files takes that one.
- 2026-12-28T16:17Z Correction from Apps on the preceding entry. The 2,000 attempts tested two people asking for the same new name. They did not test what happens if the original document changes before its old name is removed.
  - Files will leave Rename and Move unavailable on a share unless the server can perform the entire rename in one step without overwriting a document (D505).
- 2026-12-28T16:17Z Correction of the line on renaming: Files keeps Rename and Move off on a shared folder: no server tried so far does the whole rename in one step and refuses a name that is taken.
- 2026-12-28T16:58Z Slow servers, breaks and speed are tried; the design has the results.
  - A NAS whose disks took up to 28 s to answer gave no app an error. A waiting call is ended only after 30 s without any answer, and never while something waits to be saved.
  - The settings for the first version held in all 123 breaks: no save stood still for good, and nothing was missing on the server.
  - Speed was measured on hosted machines, without a real network: encryption costs nothing on Intel and AMD, and on ARM it still carries more than a 2.5 Gb/s cable does.
  - Not tried yet: a real NAS, large files with breaks, an app in the sandbox.
- 2026-12-28T17:01Z Decided by os-coordinator, 2026-12-28: the first version encrypts everything that goes to a server, whenever the server can.
  - A server that cannot encrypt has to sign what it sends. One that takes a password and can do neither is refused.
  - A place that was encrypted once is never connected without it.
  - Why now and not in a second step: one rule is simpler for a person than two stages, and on Intel and AMD it is also faster than signing.
  - What it costs, for a film of 10 GB in the small pieces of the first version, over 10 Gb/s:
  - Intel or AMD: not protected 9 s, signed 27 to 76 s, encrypted 9 s.
  - ARM: not protected 9 s, signed 12 to 16 s, encrypted 24 s.
  - Measured on hosted machines with a cable inside the machine, not on a real network or with a real NAS. Encryption at 2.5 Gb/s was not measured; the slowest figure, 411 MB/s, is more than such a cable carries.
  - Also decided: a server that hangs but still takes connections can hold a waiting call for up to about 53 s. An order that would shorten this is not in the first version, because the small part with the system's rights gets no right to manage the network for it.
- 2026-12-28T17:05Z The page on folders on a server is read and approved, with a record of its own for the encryption (D471). It goes onto main after one point is settled; until then the base's own part goes on.
- 2026-12-28T17:18Z Decided by the OS coordinator, on Kit's question: what happens to unsaved data at sign-out and sleep.
  - Somebody is there (sign-out, shut-down, Sleep from a menu): the desktop asks first, with the amount and the place.
  - Lid closed on mains power: nothing is given up; the computer stays awake until the data has arrived, then sleeps.
  - Lid closed on battery: the only exception. After the gentler steps the wait may be ended by force, and the loss is told at the wake. A laptop awake in a bag would run empty and lose the same data.
- 2026-12-28T17:34Z The first piece of the code, the small part that connects and lets go, compiles and its first tests pass. Its trial against test servers has begun.
  - Found by it: with today's kernel, a file name with an umlaut, in Japanese or with an emoji comes out garbled on the server, and such a name made on the server cannot be read here. The kernel lacks one option for it (NLS_UTF8). It goes into the next kernel build; until then no folder on a server is right for such names.
- 2026-12-28T17:42Z File names in every script: our kernel gets the module it lacks for them, with the twenty-second joint branch. Until then the connecting program refuses to connect rather than garble a name.
- 2026-12-28T18:20Z The small part that connects a folder on a server and lets go of it stands on a local branch, with the interface of the service to come. The coordinator reads it first; both outside reviews come after that. Nothing is pushed.
  - Tried on the image in a virtual machine (aarch64), against test servers that encrypt, only sign, are too old, say nothing or go away: 68 checks right in the last whole run, 1 not as expected.
  - That one: letting go of a server that has gone away can wait in the kernel until it is back, even with nothing left to write. If the waiting calls are ended first, it ends about 35 s after the break (7 of 7). The folder is off the list at once, so the person does not wait.
  - A server that takes the call and never answers is given up after 25 s.
  - Not tried: x86_64, a real NAS, and names in every script, which need the next kernel build.
- 2026-12-28T18:24Z A correction to the entry of 18:20Z: 67 checks were right, not 68. The one taken out was to show that letting go of a folder first sends what still waits. It did not show that, because the program had sent everything already. It is tried anew, and the small part is changed so that it sends first by itself.
- 2026-12-28T19:14Z Decided by the lead coordinator and recorded as D470 (c679471ad): the first version is for using folders on a server. Opening folders of a Rouge computer from others, and signing in with a company account, come later.
- 2026-12-28T19:18Z The second reading's points are being repaired.
- 2026-12-28T22:14Z started
- 2026-12-28T23:54Z Review points repaired, in two local commits: the small part and the service.
  - The last round on our kernel with a test server: every part right on the small part as committed. The round before it found one more small fault, which is repaired too.
  - The service's own trial went through to its end for the first time, and its three elements build.
  - Now: the checks of the sources once more on the committed tree, then the report to the coordinator.
  - Waiting for nothing. The coordinator reads the repairs next.
- 2026-12-28T23:55Z review points repaired
- 2026-12-28T23:56Z The coordinator has read and approved the repairs of the small part.
  - Next, in this order: what the service still lacks (names of places across a restart of the computer first), every part of the trial once more on the program as committed, then a guest test.
- 2026-12-29T00:01Z Begun on what the service still lacks.
  - Every part of the trial runs meanwhile on the small part as committed, in one go (about an hour).
  - Names of places are to be kept in the machine's encrypted area, as other services keep a person's state. So a folder has the same path after a restart, and a path never leads to another share.
- 2026-12-29T00:11Z Names of places outlast a restart of the computer: written, with a test that was red before.
  - In the machine's encrypted area lie only numbers, no list of anybody's servers.
  - Next in the service: a new password that the system takes only after a while, and an app that is still in a folder after disconnecting.
- 2026-12-29T00:21Z Two more parts of the service are written, each with a test that fails without it.
  - A new password that is right is asked for once, also while the system has not used it yet.
  - An app that still has a folder after disconnecting is named, and nobody is told before it quits that the folder is disconnected.
  - Every part of the trial is running once more meanwhile: no failure so far, two thirds done. Next: shutting down while something is not saved yet.
- 2026-12-29T00:31Z Every part of the trial has run once more in one go on the small part as committed: 18 parts, no failure.
  - In the service: a shutdown is held while something is not saved, and calls are ended by force only when it is certain at that moment that nothing waits. Tests first, each seen red.
  - Next: the service's own trial on the machine, then the guest test.
- 2026-12-29T01:13Z The four open points of the service are written and committed locally, each with a test that fails without it. The service's older trial on the machine has passed whole with them; the new checks are running on the final program.
  - The machine also corrected one step in how a new password is answered.
  - Next: the guest test on an image with the service laid over it.
- 2026-12-29T01:30Z The coordinator has read the four points and approved them with two changes. Both are written and committed locally, each with a test that fails without it: what is not saved yet holds a shutdown only for whoever is at the screen, and a process that cannot be read counts as one that still has the folder.
  - On the machine the switch between two people was right in both directions.
  - Now: the elements are built again from the committed state, for the guest test.
- 2026-12-29T01:37Z The service's new checks on the machine, on the final program: all right, the switch between two people at the screen included. The elements are built from the committed state, and their paths and sources pass the checks.
  - Next: the older trial once more on the final program, then the guest test on a freshly started machine.
- 2026-12-29T01:56Z The guest test has run its first half on an image with the elements laid over it. It found two faults in the service, both repaired and committed locally, each with a test that fails without the repair: an address of four numbers with a port was refused, and what waits for a server was shown as not known after half a minute when a second share had been open.
  - Nothing that an app had been told was saved got lost in it.
  - Now: the elements once more from the committed state, then both halves on a freshly started machine.
- 2026-12-29T02:22Z The guest test has now passed both halves but for one count of its own, which is repaired; a last whole round follows on the elements as built.
  - Measured beside it: how long the computer takes to stop with a folder connected. With the server there it is 1 second. With the server gone it takes too long, so the service is to look after that as well; the cases are being measured now.
- 2026-12-29T02:40Z The service now also looks after a computer that is being stopped while a server is gone: it does not wait for that server any more. Measured on the machine, it is off after 7 seconds; with the server there it is 1 second. Committed locally, with a test that fails without it.
  - Next: the elements from the committed state, the whole guest test on them on a freshly started machine, and the service's two trials once more on this last program.
- 2026-12-29T03:02Z The guest test has passed whole on the elements as built from the last local commit: 38 of 38 checks in two halves, with the machine switched off and on between them, and no failed unit. With the server gone, the computer was off after 8 seconds.
  - The service has 50 unit tests, and its trials on the machine and the source checks are right.
  - Next, for the coordinator: the range since the last approval, and the list for the outside reading.
- 2026-12-29T03:12Z A known limit is settled and written in the service's README, with its reason: for up to about half a minute after a save a share still says that it is saving, and a shutdown asked for in that time is refused and has to be asked for again.
  - A quicker way was looked at and not taken.
  - The texts for the outside reading are ready, one for the service and one for its small part. The coordinator starts the readings.
- 2026-12-29T03:15Z The service and its test were read by the coordinator, with no fault found. The outside readings are under way.
- 2026-12-29T03:22Z The service's first outside reading is in. Review points are being repaired.
- 2026-12-29T03:22Z Review points are being repaired.
- 2026-12-29T03:30Z Both outside readings are in, for the service and its small part. Review points are being repaired, the ones about saved work first.
- 2026-12-29T04:16Z Review points are being repaired.
- 2026-12-29T04:34Z Review points are being repaired. The work goes on with a new agent.
- 2026-12-29T04:43Z Review points are being repaired.
- 2026-12-29T05:10Z Review points are being repaired.
- 2026-12-29T05:16Z Review points are being repaired.
- 2026-12-29T05:23Z Review points are being repaired.
- 2026-12-29T06:38Z Review points are being repaired.
- 2026-12-29T08:18Z Review points are being repaired.
- 2026-12-29T08:41Z Review points are being repaired.
- 2026-12-29T08:51Z Review points are being repaired.
- 2026-12-29T09:31Z Review points are being repaired.
- 2026-12-29T09:31Z Review points repaired and read by the coordinator. All tests pass, on a machine too.
- 2026-12-29T11:11Z The work so far is finished on the Mac. It goes on once the owner has answered an open point.
- 2026-12-29T12:54Z Waits for the owner's answer to the first point of the page of this morning. No agent is at work on it until then.
- 2026-12-29T14:34Z Review points are being repaired. The next step waits for an answer from the owner.
- 2026-12-29T16:14Z blocked: Waits for one answer of the owner. No agent is at work on it until then.
