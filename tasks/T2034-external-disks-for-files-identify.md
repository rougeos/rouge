---
id: T2034
title: External disks for Files — Identify accessible volumes and safely eject a whole device
status: done
owner: t2034-external-disks
area: os
created: 2026-12-27
updated: 2026-12-28T09:04Z
parent: T2031
---

## Goal

Files needs to list external storage available to the active account and request access to a volume. It must distinguish two volumes on one disk, reused names, reconnection, unavailable and read-only filesystems, and removal during use. T322 already exercises on-demand disk detection.

Please assess the existing disk service and session permissions with Kit. Provide a way to associate requests with one attachment, receive changes, and learn whether a whole disk can safely be removed. Keep internal disks and other accounts’ data out of this interface. Coordinate busy errors with T113 and T111.

## Choice

External disks: yes, two people can use one at the same time. Shall it work like that?

Today's trial version lets only one person at a time use a disk. I had recommended that so nobody else can read your stick. But a Mac and Windows let everybody who is signed in use it, and whoever sits at the computer can hold the stick in their hand anyway. So I change my recommendation.

a) Two people and one disk.
Example: Ann opens a USB stick and copies a film to it. She stays signed in, and Bob comes to the computer.
Recommended: Bob sees the stick, clicks it and uses it too. Ann's copy goes on.
- Bob gets nothing without that click. As long as he has not opened the disk while sitting at the computer, none of his apps can read it.
- Eject is for the whole disk. If Ann's copy still runs, Bob reads "Ann is still using this disk", and nothing is cut off.
- It has to be built first. Until then the one who opened the disk has it alone.

b) A disk that holds files of other people.
Disks from a Linux computer remember who owns each file. A stick in the usual format does not, so this is rare.
Recommended: open the disk and show what the rights on it allow. We never change the owners on it, because the disk may go back to where it came from.

c) May an app get a whole external disk?
Example: a photo app asks for a folder, and you pick the top of the stick.
Recommended: not in the first version. Any folder on the disk, yes. The reason: an app that holds the whole disk also holds everything you put on it later, for other purposes.

d) Erasing and formatting a disk.
Recommended: not in the first version of Files. No program can do it until we have designed it well.

1. All four as recommended: two people can use a disk together
2. One person at a time, the rest as recommended
3. Let an app have a whole disk too, the rest as recommended

Lean: 1

## Answer

- 2026-12-28T08:27Z option 1: All four as recommended: two people can use a disk together; That works for now. But for the whole "only available after click", we'll have to see how that feels in practice. Agents might want access without needing the user to click first. We also need to decide how an app requests access to an external drive.

## Done when

- [x] Tell Apps and Kit which operations and access are available on the image, what changes for each attachment and how to handle an interrupted request.
- [x] Demonstrate with disposable media that a busy or partly unmounted disk cannot report a successful eject and a stale request cannot target a replacement. Check removal and reconnect, including read-only media.

## Log

- 2026-12-27T11:42Z assigned: t2034-external-disks
- 2026-12-27T11:42Z Placed in the plan after the eleventh joint branch. What there is today: udisks is in the image and starts when a program asks (T322); the kernel has FAT, exFAT, NTFS, UDF and ISO 9660. An agent writes the page and tries it with disposable disks in a virtual machine; Apps and Kit see the page before anything is built.
- 2026-12-27T11:42Z started
- 2026-12-27T11:45Z Read the pinned disk service (udisks 2.12.0) in source: what it allows without a question, how it names disks, mounts, ejects and cleans up.
  - A person at the screen may open, eject and power off an external disk without a question. A person behind is refused.
  - Its calls name a path that the next disk can take over, so the page has to say how a late request is kept off a replacement.
  - Kit's and Apps' wishes are read; the page says which are taken.
- 2026-12-27T11:49Z The page's draft is written (build/t2034/design.md in the main checkout): sections 1 to 5 whole, the rest in outline.
  - Recommended: a small service of ours without root in front of the disk service, which goes on doing the mounting.
  - What is only read in source is marked so; the trial G29 comes next.
- 2026-12-27T11:50Z Draft of the page read; the direction is accepted: a small service of ours, com.rougeos.Disks, in front of udisks. Apps and Kit have the draft. The trial with disposable disks (G29) comes next, then the page is read once more before anything is built.
- 2026-12-27T11:56Z The trial G29 is written and pushed to the work branch: disposable USB disks, plugged in and pulled out while the machine runs, with two people signed in.
- 2026-12-27T12:08Z The page's second draft is written, with the coordinator's, Apps' and Kit's points in it. The claims that rest on the trial stay marked until its run has answered them.
- 2026-12-27T12:23Z The first run of G29 tried nothing: a mistake in the test's own host half ended it before the machine started. Fixed; the host half is now tried against a stand-in machine before the next push.
- 2026-12-27T12:25Z G29 is pushed again; its run is under way, about 40 minutes.
- 2026-12-27T12:28Z New points from Apps and Kit are worked into the page:
  - A volume's folder gets a name that is new at every opening, so a file given to an app ends with the opening.
  - After a sleep, the simplest rule: a USB disk whose port lost it is gone, with no guess. A state for checking was weighed and is not recommended.
  - Every disk and volume has a name and a number beside it.
  - G29 gets both cases in its next push.
- 2026-12-27T12:31Z Two parts of the design are settled before the trial shows them.
  - After a sleep a disk counts as the same only if its port kept its power; otherwise it is gone and comes back as a new one. No state for it is needed.
  - The folder of a volume has a new name at every opening, so that an old path never leads to another disk.
- 2026-12-27T12:32Z The sleep rule and the folder's name on the page are accepted.
  - Added as an option, not built: a volume that was open at a sleep is opened again after the wake, beside the owner's first question.
  - A small script for one check on the test PC is ready for the coordinator: one sleep with the kernel's guess on, one with it off. It only reads the stick.
- 2026-12-27T12:54Z The first full run of the trial G29 answered every case (129 seconds); only three expectations of the test itself were wrong. What it showed:
  - A person behind opens, closes, ejects and formats nothing, and cannot enter the other's folder.
  - 60 MB on a disk of 10 MB a second: the close took 6.5 s, and all of it was there after the disk was pulled out at once after the eject.
  - What a program had been told is written was whole after a disk was pulled out during a write.
  - With the old disk's device held open, the next disk got another name, so a late request found nothing.
  - Under our text files a program of the person's no longer reaches the disk service, and nothing runs from the disk.
  - New for the design: a file handed to an app keeps the volume busy until it is taken back from the portal.
- 2026-12-27T12:54Z Pushed again, with the cases for files handed to an app, for a sleep, for a disk that fails to write, and for a disk inside the computer.
- 2026-12-27T13:22Z The trial's new cases, all as the design needs them:
  - A file handed to an app ends with the opening: for the next disk, for the same disk opened again, and after a new file was handed over.
  - The volume's folder had a new name at every opening, at a price of 0.03 seconds.
  - A volume that an app has let go of closes at once when the file is taken back from the portal, and stays busy without that.
  - After a sleep, the disk that was open is a new attachment, whether it was exchanged or not. In the virtual machine the ports lose their power; real computers have to be looked at.
  - One case of the test did not try what it should (a disk inside the computer). Corrected and pushed; its run is under way.
- 2026-12-27T13:23Z One more case pushed, in place of the run that had just begun: whether renewing an app's grant makes the portal let go of a volume, so that a refused eject ends nothing.
- 2026-12-27T13:51Z The trial's last open question is answered: renewing an app's grant makes the portal let go of the volume, and the app keeps its file. So a refused eject ends nothing.
  - The page is complete and ready to be read once more.
  - One case of the test itself is corrected again (the disk inside the computer had no file system the disk service could see); its run is under way.
- 2026-12-27T14:11Z asked: Four rules for external disks: USB sticks, memory cards, disks in a case. A trial on the system is done, and I need your word before Files can use it. When a disk opens (by itself, or when you click it) is a question of its own, in T2036. a) Whose is a disk when two people are signed in? Example: Ann opens a USB stick and copies a film to it. Then Bob comes to the front while Ann stays signed in. Recommended: a disk is nobody's until somebody opens it. Then it is theirs until it is closed. Bob sees "in use by Ann", and can neither read it nor eject it. Ann's copy goes on. b) A disk that holds files of other people. Disks from a Linux computer remember who owns each file. A stick in the usual format does not, so this is rare. Recommended: open the disk and show what the rights on it allow. We never change the owners on it, because the disk may go back to where it came from. c) May an app get a whole external disk? Example: a photo app asks for a folder, and you pick the top of the stick. Recommended: not in the first version. Any folder on the disk, yes. The reason: an app that holds the whole disk also holds everything you put on it later, for other purposes. d) Erasing and formatting a disk. Recommended: not in the first version of Files, and closed to every program until we have designed it well. Today the Linux part under it lets any program of yours outside a sandbox erase a stick without asking. That is closed in any case. (1: All four as recommended; 2: I answer point by point; 3: Let an app have a whole disk too, the rest as recommended)
- 2026-12-27T14:11Z The page is accepted (build/t2034/design.md, third draft). A small service of ours, com.rougeos.Disks, stands in front of the disk service of the base.
  - Why not the base's own alone: in the trial it answered "ok" to an eject that had lost data, twice. Ours says "you can unplug it" only once the disk itself has written everything and reported no error.
  - A folder's name is new at every opening, so nothing given out earlier leads to another disk.
  - Next: the interface file with its examples, for the desktop's and the apps' coordinators to read; then the service, read by both outside readers before it lands.
  - The last test case (a disk inside the computer stays closed) is in its run.
- 2026-12-27T14:11Z The page is accepted. Building in this order: the interface with its examples, the base's text files, the service (first the one sequence not tried as a whole: exclusive open, flush and error count without root), the renewing in rouge-portal, then G29 as the service's test.
- 2026-12-27T14:14Z The interface stands on the work branch: os/services/disks, with 57 examples that show every state, word and refusal once.
- 2026-12-27T14:18Z Run 52118349156 is read: G29 is red on one case, the disk inside the computer.
  - Two answers of it were 'no file system there' where a refusal was wanted. Every other case of G29 is as wanted.
  - udisks showed no file system on that disk. Why is not known yet: the next run shows it.
  - The next run also tries the whole eject with the service's own rights, on a good disk and on one that fails a write, and a stick without a table of partitions.
- 2026-12-27T14:23Z Step 2 is written and waits for the run under way to end before it is pushed.
  - The base's text files are in os/files/disks-rights, with an element of their own that goes in only with the service. The product images do not change yet.
  - G29 tries the image with and without each of the four files: bus, polkit, mount options, udev.
  - User 858 is registered, with the element services/disks/disks.bst (user and interface so far).
- 2026-12-27T14:32Z Step 4 is written, in a commit of its own (desktop/portal, not pushed yet).
  - When a disk is closing, rouge-portal gives each app's grant for its files again, with an empty list of rights. No app gains or loses a right.
  - Checked against a stand-in for the document portal: once for each eject, within 0.06 s, also after a restart of the program, and a portal that does not answer holds up nothing else.
  - G29 tries the same call against the real one in its next run.
- 2026-12-27T15:22Z The untried sequence works with the service's own rights (run 52121621906): its own user, no capability, only reading.
  - Open the disk alone, have it written out, read its count of errors, then switch it off: on a good disk and on one that fails a write.
  - On the failing disk the write-out reported no error. Only the count (6 against 0) shows it, so the count decides.
  - A stick without a table of partitions opens and is ejected like any other.
  - Still red: opening the disk inside the computer. udisks does not see the file system that was just made on it, though udev does.
- 2026-12-27T15:33Z Steps 2 and 4 are pushed; run 52130863236 tries them (G29 only).
  - In it: the base's text files, each with and without; rouge-portal letting go of a disk's files at `closing` (b520d3b35, 2da76beb3); the service's messages with their tests.
  - The portal's check of what it holds at its end: my part of the late descriptor is fixed. Under a loaded machine main's version shows one too (10 at the start, 11 at the end), so that part was there before.
  - Next: the service itself.
- 2026-12-27T16:04Z Run 52130863236 read. It is red, and not by the base's files.
  - Each text file (bus, polkit, mount options, udev) shows a difference without it.
  - An app that has looked at a disk's file keeps the volume busy (11 tries), and its grant given again lets it go at the first try, with the real document portal. The app's file works after it. The case without the call right before the call is written, not run yet.
  - The order as a whole works as the service's own user: alone on the disk, flush, count of errors, switched off. The disk that fails writes shows 6 errors although every answer was ok.
  - Three lines are the test's own faults. The internal disk had no file system in the disk service's eyes, so nothing was refused there: it gets a partition.
  - Without the udev file the raw disk could still be read: the disk had not been plugged in again, so it may have kept its group from before. Not certain yet: the next run plugs it in again and says the group.
- 2026-12-27T16:04Z The service rouge-disks is written, on the branch only (not pushed): 33 unit tests and clippy pass.
  - Its unit started in a build machine, with another user: 34 threads, 4 MB. It was 64 MB first, from the C library's big pages; two settings in the unit turn them off.
  - Against stand-ins for the disk service and the sign-in service it opened, said busy, refused who is behind, followed a sign-out and a restart. An eject that ends well could not be shown there: the stand-in disk refuses to be flushed. G29 has to show it.
- 2026-12-27T16:15Z Pushed: the service rouge-disks with its units, element, licences and README (threat list), and G29 rewritten against it. A run with G29 alone has started.
  - G29 asks everything as Files asks. Two short cases of the disk service as it comes stay in front, to show why ours is there.
  - Rereading the service found two faults, each now with a test that was red before. After a failed eject, a second one said done. And an optical drive's tray could not open while the service held the drive.
  - G29 has an optical disc now too, in a virtual USB drive.
- 2026-12-27T16:37Z Run 52136015633 failed in the image build, before G29: one of the service's unit tests.
  - It wrote an access list for user 1000. Where the image is built only one user is known, and the kernel refuses a list that names another. Shown with the list alone, outside our code.
  - The test now names whoever runs it. All 33 pass in both surroundings.
- 2026-12-27T16:37Z Pushed again with main merged; run 52138762326 has G29 alone.
  - New in it: the bus lets the service make its six calls to the disk service and no other, and keeps signals of other programs from it. Tried on a private bus so far.
  - The coordinator's sleep test on the test PC is in the design and in os/docs/external-disks.md: where the port kept its power, an open disk stayed the same one through two sleeps. That says nothing of a port that loses its power, or of a laptop.
- 2026-12-27T17:35Z Run 52138762326, the service on the real image for the first time: red, on G29 only.
  - As wanted: opening, a held volume, two disks of one name, pulled out while writing, a call for a disk that has gone, a damaged and an encrypted volume, a disk that fails to write, 60 MB on a slow disk, the person behind, the power cut, signing out. 3 MB of memory.
  - Fault: the end of a good eject was often not in the person's file, though the call had its answer. The disk was off the list too soon.
  - Fault: after an end of the service in the middle of an eject, the next eject did not wait for the kernel's writing, and earlier errors of the disk were forgotten.
  - Fault: a disk that goes in a sleep was not marked so. The kernel's clocks do not tell a sleep on every computer; the login service does.
  - Three faults of the test itself: the optical drive, the replugging, the way it falls asleep.
  - An app that has looked at a file still kept the disk: the image's portal is older than the change that repairs it. How the image gets it is asked of the coordinator.
  - The repairs are written, with a test for each; the next run follows.
- 2026-12-27T17:38Z The red rows of run 52138762326, each with its cause and its repair:
  - `let-go-eject-file`: the disk was off the list before udisks had answered its switching off, so the file had no entry to end. It is kept until the end is written.
  - `killed-again`: after the service's restart the kernel was still writing, and the eject gave up after 1 s. It waits as long as the disk is given something to write.
  - `killed-whole`: follows from the row above; the test pulled the disk out after a true `failed`.
  - `sleep-file`, `swap-file`: the kernel's clocks go on in this kind of sleep on a computer without deep idle states. The service asks the login service, and the test now falls asleep through it.
  - `handed-with`, `behind-eject`: the image's portal is older than its change for disks. The elements move to a commit that has it, for this branch's run only.
  - `disc-*`, `broken disc` (test): it looked at the machine's own empty drive. It looks for the drive with the disc.
  - `right-udev-*`, `broken rights` (test): it kept a path that goes with the disk. It keeps the port's own.
  - `form-*`, `broken form` (test): follow from the row above, the disk was still off.
  - New since: what the disks had counted as errors is kept for the service's next process, before udisks is asked to open anything. If that cannot be read, an eject ends `failed`, never `done`.
- 2026-12-27T17:39Z Pushed: the repairs, the kept error counts and the twelve elements on the trial commit, run 52146465647 (G29 alone).
  - 35 tests of the service pass; each repair was taken away once in a copy, and a test was red each time.
  - The three commits of the portal stay by themselves: b520d3b35, 2da76beb3, 03ec7bc4f. On main they need `os/services/disks/examples.jsonl` with them, because the portal's own test reads it.
  - The trial commit, d9a62ab93, is for this run only and is dropped before the landing.
- 2026-12-27T17:41Z The tries with one repair taken away were done again, all ten, on the pushed sources (d8046556f).
  - Why: processes in the build machine were ended from outside while the last of them ran, and the first round had kept only the names of the red tests.
  - As pushed: 35 passed, exit 0. Without each repair: exit 101, ended by itself, and the failing check's own line is in the output.
- 2026-12-27T18:45Z Run 52146465647, G29 with the repairs and the portal's change in the image: one fault left, the optical disc.
  - Shown with the real document portal and our own: a disk whose file an app has looked at stays `busy` without `rouge-portal`, and lets go at `closing` with it. The same when the person behind ejects.
  - Every other row that was red before is as wanted: the end in the file, the service ended in the middle of an eject (60 of 60 MB whole, the eject waited 5.3 s), both sleeps, each text file, what the service's user may do.
  - New and as wanted: a disk that failed to write is still `failed` for the service's next process.
  - `disc-eject` ended `failed`; `disc-eject-file` and `disc-after` follow from it. Cause, by the kernel's source: a drive counts each question that it refuses as an error, and it is asked some at an opening. Repair: errors count from the first volume on that can be written to. The next run shows the drive's count itself.
- 2026-12-27T18:48Z Pushed: errors count from the first volume on that can be written to, run 52154886169 (G29 alone, on the same trial commit of the portal).
  - 36 tests of the service pass. Each of its 13 repairs and rules was taken away once more in a copy: every try ended by itself, red, with the failing check's own line.
  - The journal now says whether a failed eject was the flush or the count.
- 2026-12-27T19:09Z The error that a sleep can add to a good disk (read on the test PC) no longer ends an eject as `failed`.
  - The service notes what a disk has counted at the login service's word of a sleep, once everything is written out and flushed. It leaves out what comes after that only while nothing is written to the disk.
  - So that this is not a race, a sleep waits for the service while a volume is open that can be written to: five seconds at the most.
  - Not the simpler rule: the kernel writes out what it still holds between the word and the sleep, so a real loss would be forgotten.
  - 38 unit tests pass; each part of the rule taken away is red with its own assertion.
  - Two new cases in G29, not run yet: they go with the next push, after run 52154886169.
  - The three portal commits are one commit on main's portal now: 9c7014e08 on `base/portal-disks`. Its local tests pass, but the step `lists`, which needs a program that the build machine does not have. `desktop` and `kit` run (52156976092, 52156979499).
- 2026-12-27T19:10Z The coordinator accepted the full rule for the error count, with the hold on a sleep.
  - `os/docs/external-disks.md` now says in a point of its own that a sleep can wait up to five seconds while a volume is open for writing.
  - Next: read run 52154886169, then push with G29 only. The portal commit 9c7014e08 lands after both of its runs are read.
- 2026-12-27T19:18Z Run 52154886169 (08efbc326, G29 only): every answer as wanted.
  - The optical disc is ejected with `done`. Its drive had counted 5 errors before the opening and 7 after the reading, with nothing written: so they are not looked at there.
  - A disk that fails to write is never `done`, also after the service was ended and started again.
  - Memory: 3 MB. No label, folder or serial number in the journal.
  - Pushed: 2836492bf, with the rule for the errors that a sleep adds and its two new cases, G29 only.
- 2026-12-27T19:39Z The portal commit 9c7014e08 is ready to land: both runs were read to their end and are green.
  - `desktop` 52156976092: all jobs green on arm64. The portal's own job has the disks' checks and the step `lists`, which could not run on the build machine.
  - `kit` 52156979499: 4956 checks pass, none fails. The one known fault is T577, and the nine that were not judged are the same nine as on main.
  - Not run on the branch: x86_64, in both. For `desktop`, main runs it after the landing.
- 2026-12-27T19:45Z The desktop's half is on main: when a disk is being ejected, the files that apps were given from it are let go of, with no right added or taken away. Its own runs of the desktop's and the framework's checks were green.
  - The next desktop version the image takes has it, and the disks' service goes on top of that.
- 2026-12-27T19:55Z Run 52158594625 (2836492bf, G29 only) is red in one row of 163, and the fault is the test's own.
  - The case "the word of a sleep" watched a time that systemd forgets once the unit has ended, so it saw no sleep.
  - What the service does was as wanted: with that word, an error added with nothing written ends `done`; without it, the same error ends `failed`. The sleep waits only while a volume is open for writing.
  - Repaired in 7ae19d558: the stand-in for the sleep leaves the mark itself, and says whether anything still had it wait. Run 52162867652.
  - The branch is ready for the joint one, at 6e327373a.
  - The trial commit has left the 12 elements, and the three old portal commits are reverted: main has them as 9c7014e08.
  - G29 stands at another line in the list of tests, where it does not meet the fourteenth's G30.
  - It merges without a conflict with `base/joint-14` and with main.
- 2026-12-27T19:55Z A correction to the entry before: G29 compares 159 rows, not 163. One of them was red.
- 2026-12-27T20:23Z Run 52162867652 (7ae19d558, G29 only) is green: every answer as wanted, 159 rows.
  - The announced sleep began after 0.3 s, and the service had let go of it by then.
  - An error added after that word, with nothing written, ends `done`; the same error without a sleep ends `failed`.
  - The service is ready for the two outside readers, and the coordinator has the list of known gaps. Its sources, rights files and doc are the same at the branch's head, 6e327373a.
  - Still to come: the run on the real pin, with the fifteenth joint branch.
- 2026-12-27T20:23Z G29 is green on an image, all 159 rows, the announced sleep among them. Both outside readings of the service have begun.
- 2026-12-27T21:02Z Both outside readings are judged: 23 points for the disks' service, in one list. Work on them has begun, on main with the fourteenth.
  - First what `done` rests on, then what is said, then limits and which disks are listed.
  - Two sleeps, cards in a built-in reader and the interface's small changes are part of it.
- 2026-12-27T21:06Z Both outside readings are done and judged against the source. One list went to the author.
  - Most of it is about when an eject may say `done`, and about saying "not known" where something could not be read.
  - One gap was seen on the test PC: cards in a computer's own reader, whose driver comes later than the service. It gets a test of its own.
- 2026-12-27T21:17Z The first group of the review's points is built in the service; its tests come next.
  - An opening that fails leaves what is known of the disk's errors as it was. Until an opening has succeeded, no eject of that disk ends `done`, also after a restart of the service.
  - What is known of a disk's errors is kept until the computer starts again, and not only while the disk is listed.
  - The special case for errors that a sleep adds goes: with its conditions it is not smaller than before. After a sleep an eject can say `failed` though nothing is lost.
  - Optical drives by USB have the same gap as the built-in card reader: their kernel module may not be loaded when the service starts. The unit gets both.
- 2026-12-27T21:25Z The disk service's changes after the outside readings are written, with their unit tests.
  - A card in the computer's own reader can be opened now also when it is put in after the service has started; the test on the image gets such a reader.
  - An eject after a sleep: nothing holds a sleep up any more. When a higher count of errors is all that speaks against `done` and the computer has slept meanwhile, the file says so (`after_sleep`).
  - Next: the tests with each rule taken away, then the test on an image.
- 2026-12-27T21:33Z The disk service's unit tests pass (50), and each rule was taken away once: a test was red for every one of them.
  - The interface says now how to tell an older end from the answer after a lost reply: a reader that stays plugged in keeps its last entry, and each further eject has a higher number (tested, also over a restart, `busy` and `failed`).
  - The branch has the fifteenth joint branch merged. G29 runs on an image in run 52174586577.
- 2026-12-27T21:34Z The changes after both outside readings are read by the coordinator and accepted; no further outside reading.
  - An eject says "done" only if the disk's count of errors is known and the same as at the opening, and nobody else can use the disk meanwhile.
  - One person can have eight requests under way, not more.
  - Left: the test on an image (G29, running), then the fifteenth joint branch.
- 2026-12-27T22:57Z G29 on an image (run 52174586577): 169 of 170 rows as wanted, `lint (sources)` green.
  - The red row was the test's own: it read a card's entry in the file a moment before the card's volumes were known. It waits for them now, as the other cases do.
  - G29 runs again alone, in run 52184545837.
- 2026-12-27T23:12Z Merged into the fifteenth joint branch; its full run is going, with the test of external disks in it.
  - One small repair follows for the sixteenth: a disk that was just put in may say "not readable" for a moment, before its partitions are known.
- 2026-12-27T23:15Z On base/external-disks-2, from the fifteenth joint branch: a disk that was just put in is not to be called "not readable" before its partitions are known.
  - G29 reads the file from the first moment on now. It runs first against the service as it was, to show the rows red; the service's change and its unit tests come meanwhile.
- 2026-12-27T23:19Z The disk service shows a disk once its partitions are known; one that is shown already stays as it was while they are looked for anew. After five seconds it is shown as it is known.
  - 52 unit tests pass, and each of the ten new conditions was taken away once: a test was red for every one.
  - It goes on an image as soon as the run with the service as it was (52186737079) has ended. The interface is as it was.
- 2026-12-28T00:24Z The joint branch's full run (52185682085) turned S1 red: it asked that udisks2 had not run when the start had finished, and the disk service now asks it with the first sign-in, as meant. S1 asks the promise that holds: no unit of the start wants udisks2, only a person's manager wants the disk service, and neither ran before somebody signed in. Being run on the same images.
- 2026-12-28T00:27Z G29 on the landing's head (run 52184545837) is green, all 171 rows. The card reader's case is proven both ways: without its driver at the service's start the card is listed and cannot be opened, with it it can.
  - The new G29 against the service as it was (run 52186737079) is red where it should be: a card is called not readable first and has its volume then, when it is put in and when its partitions are looked for anew.
  - Other rows were red in that run for a fault in the test itself (a function's name used twice); it is repaired. The service's change goes on an image now.
- 2026-12-28T00:48Z S1 now allows one second between the disk service and the sign-in that wants it; green on the joint branch's images (run 52195258606): signed in, the disk service 18 ms later, udisks 45 ms after that.
  - On a computer that shows the sign-in screen the disk service starts with that screen, whose user has a service manager too. The performance spec says so.
- 2026-12-28T01:00Z G29 with the service's change is green on an image, all 174 rows (run 52195001939, base/external-disks-2 at 29d347749).
  - From the first moment on, the file has one reading of a card: the volume that is there, also while its partitions are looked for anew. An empty card is still called not readable.
  - The branch is ready for the sixteenth joint branch, which has the full run.
- 2026-12-28T01:01Z Read by the OS coordinator, whole: base/external-disks-2 at 29d347749, accepted. It lands with the sixteenth joint branch.
  - A disk that was just put in is in a person's file once its partitions are known, five seconds at the most; one that is shown already stays as it was meanwhile. G29 is green with it, 174 rows (run 52195001939), and red with the service as it was (run 52186737079).
- 2026-12-28T01:23Z G29 was red once on the joint branch's image: a stick pulled out in the middle of an eject. The eject said `failed` and not `gone`, which is as true.
  - But the entry of the same disk in `vanished` said that nothing was being written. After an eject that failed, that is not known. It is the service, not the test alone; the coordinator has the finding, and nothing is built yet.
- 2026-12-28T01:26Z A stick pulled out during an eject: the test takes both orders now, each only as a whole (base/disks-cut). Three runs of G29 side by side are started.
- 2026-12-28T01:29Z Apps' reading of the interface (T2269): the state file says how the last eject ended, not which opening it belonged to. Files keeps the disk's warning apart from a copy's result. No change now.
  - Told to Apps and Kit: the stricter words of `was_writing` that come with the sixteenth joint branch.
- 2026-12-28T01:36Z The service's half is written: a disk that goes after an eject that did not end done is told as 'not known whether something was still to be written', however much later, also over a restart of the service; and an open volume stays open until its disk has gone.
  - 54 unit tests are green; each of 66 rules taken away once makes a test red. It is pushed once the three runs of the test have ended.
- 2026-12-28T01:44Z The test for a stick pulled out during an eject ran three times: right in all three. One of the three runs is red for another row: a disc that had just been put in was called 'not readable' for a moment, and opened without trouble 0.2 s later.
  - The service's change is pushed (base/disks-gone) and builds an image for G29.
- 2026-12-28T01:45Z On main with the fifteenth joint branch, after a full run (52198118399) in which G29 alone was red.
  - A stick pulled out in the middle of an eject can end in two true ways, `gone` or `failed`; the test took one. It takes both now, each only as a whole (440d0683a).
  - The test was then run three times: green twice, red once on another row. A disc that had just been put in was shown as not readable for a moment, and opened 0.2 s later.
  - That moment is known for cards and told to Files; its repair, for discs too, comes with the sixteenth.
  - The owner's four answers are still open.
- 2026-12-28T01:45Z The disc that is called not readable for a moment is repaired in the same change (coordinator): a disk or a disc is shown once what is on it is known. First: what tells that it is not known yet.
- 2026-12-28T01:47Z The disc's test watches from the first moment on now: the disc put in five times, its drive plugged in three times. It runs twice on the image before the repair, to see the order of the events.
- 2026-12-28T02:09Z Seen in the events: a drive plugged in with a disc has a new number at once, and what is on the disc comes one event later. On the image before the repair the file called it not readable in 2 of 6 tries.
  - Repaired: a disk is shown once what udisks says is about its present number, five seconds at the latest. 55 unit tests are green.
  - Pushed (base/disks-gone); it builds an image, and G29 runs on it five times.
- 2026-12-28T02:21Z Two outside readings of the change are judged. Nothing is wrong in what was repaired; eight neighbours of it are taken in one round, each with a unit test.
  - The image that is being built runs to its end first.
- 2026-12-28T02:21Z Both outside readers have read the repair for a disk that is pulled out and for a disc that comes with its drive. Eight neighbouring points are taken, in one round:
  - what a person is told after an opening that failed half way, or a disk pulled while it is being opened
  - an error of the last writing is kept before anything else is done
  - a card or disc that was changed is shown only when what is known is really its own
  - a disk that looked not ready just before the five seconds were over is looked at once more
  - The sixteenth joint branch waits for it.
- 2026-12-28T02:28Z The eight neighbours are written, each with a unit test; 60 are green.
  - The number of the disk is read from the links that systemd's rules give each disk, in place of a line of our own. A run on the older image shows whether udisks hands them on for a stick, a card and a disc.
- 2026-12-28T02:40Z The image hands on the links: a stick, a card and a disc each come with their own number, partitions too. So our own line in the rules is dropped.
  - The disc's test opened the tray in a way that this virtual drive does not hold to. It is opened by udisks now, and a run on the older image tries that.
- 2026-12-28T02:54Z The disc's test works: opened by udisks, the tray gives a new disc each time, and all eight readings were right on the older image.
  - The round is committed locally, 61 unit tests and the source checks are green. It is pushed when the image run in progress has ended.
- 2026-12-28T03:04Z The first image with the new service: 176 of 178 rows of G29 are right, the card, the disc and the disk that is cut off among them.
  - The two others are the disc's test itself, which opened the tray in the wrong way. That is corrected.
  - The round is pushed as ea4c0bec2 and its image builds. G29 follows five times on it.
- 2026-12-28T03:04Z Correction: 177 of the 178 rows were right. The other red line was a message of the test about the tray, not a row.
- 2026-12-28T03:15Z Each of the service's 91 rules was taken away once: each time a unit test is red. Two rules had none and have one now; 62 tests are green.
- 2026-12-28T03:42Z The image of ea4c0bec2 is built and its G29 is green, all 178 rows: the first of five. The other four run side by side on it.
- 2026-12-28T04:00Z G29 is green five times out of five on the image of the round, with all 178 rows each time.
  - A card or a disc was never shown as one that cannot be read first: 15 card rows, 15 closings of the tray and 25 plug-ins.
  - Part B is ready for review at 94ff230c6. After the image's commit it adds two unit tests and nothing else.
- 2026-12-28T04:03Z checked: Demonstrate with disposable media that a busy or partly unmounted disk cannot report a successful eject and a stale request cannot target a replacement. Check removal and reconnect, including read-only media.
- 2026-12-28T04:07Z Read whole and accepted; G29 passed five times out of five on the new image. Merged into the sixteenth joint branch, whose full run is 52221675647.
- 2026-12-28T04:18Z Part B is accepted and merged into the sixteenth. Next: Kit's trial of its disk client against the real service on an image, with a virtual stick.
- 2026-12-28T04:20Z Kit's trial is bundled from main at daccc5323, and Kit's arm64 module of the same day is at hand (run 52211272587; nothing that this client uses has changed between the two).
  - It runs on a local aarch64 machine of the sixteenth's image, with one virtual stick, as the person at the screen.
  - Waiting for that image: the job began at 04:07Z and usually takes a good hour.
- 2026-12-28T05:15Z Kit's trial of its client passed against the real service, all four checks, on a stick with FAT and on one with exFAT.
  - The image is the sixteenth's (run 52221675647, aarch64) on a local machine, the client is main's daccc5323, the native module is of run 52211272587.
  - The file that the trial wrote was whole on the exFAT stick after the eject.
  - It stays a check by hand: it needs a bundle and a module that the repository does not hold. How it is run is in os/docs/external-disks.md, on base/disks-gone.
- 2026-12-28T06:04Z priority: high
- 2026-12-28T06:04Z On main with the sixteenth joint branch: a disk appears once its partitions are known, and a disk that is pulled out while open is told as such.
- 2026-12-28T06:26Z answered: option 2 (I answer point by point); Can't two people access the disk at the same time?
- 2026-12-28T06:29Z asked: External disks: yes, two people can use one at the same time. Shall it work like that? Today's trial version lets only one person at a time use a disk. I had recommended that so nobody else can read your stick. But a Mac and Windows let everybody who is signed in use it, and whoever sits at the computer can hold the stick in their hand anyway. So I change my recommendation. a) Two people and one disk. Example: Ann opens a USB stick and copies a film to it. She stays signed in, and Bob comes to the computer. Recommended: Bob sees the stick, clicks it and uses it too. Ann's copy goes on. - Bob gets nothing without that click. As long as he has not opened the disk while sitting at the computer, none of his apps can read it. - Eject is for the whole disk. If Ann's copy still runs, Bob reads "Ann is still using this disk", and nothing is cut off. - It has to be built first. Until then the one who opened the disk has it alone. b) A disk that holds files of other people. Disks from a Linux computer remember who owns each file. A stick in the usual format does not, so this is rare. Recommended: open the disk and show what the rights on it allow. We never change the owners on it, because the disk may go back to where it came from. c) May an app get a whole external disk? Example: a photo app asks for a folder, and you pick the top of the stick. Recommended: not in the first version. Any folder on the disk, yes. The reason: an app that holds the whole disk also holds everything you put on it later, for other purposes. d) Erasing and formatting a disk. Recommended: not in the first version of Files. No program can do it until we have designed it well. (1: All four as recommended: two people can use a disk together; 2: One person at a time, the rest as recommended; 3: Let an app have a whole disk too, the rest as recommended)
- 2026-12-28T06:30Z checked: Tell Apps and Kit which operations and access are available on the image, what changes for each attachment and how to handle an interrupted request.
- 2026-12-28T06:30Z The owner asked whether two people can use a disk at the same time. They can, as on a Mac, and the question is in the inbox again with that as the recommendation.
  - Today's service gives a disk to the person who opened it first. That stays until the owner has answered.
  - How it would be built goes into the page of T2305. Item 1 is ticked: Apps and Kit were told with the sixteenth's landing.
- 2026-12-28T08:27Z answered: option 1 (All four as recommended: two people can use a disk together); That works for now. But for the whole "only available after click", we'll have to see how that feels in practice. Agents might want access without needing the user to click first. We also need to decide how an app requests access to an external drive.
- 2026-12-28T08:28Z The owner's rules are recorded as D456. Two people at one disk is built with T2305. How an app asks for a drive, and an agent without a click, is T2332. The service itself is on main.
- 2026-12-28T08:28Z done
- 2026-12-28T09:04Z priority: cleared

## Result

The disk service that Files uses is on main, and the owner's four rules are recorded (D456). Two people at one disk goes on in T2305, an app's own request for a drive in T2332.
