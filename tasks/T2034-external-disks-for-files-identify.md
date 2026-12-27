---
id: T2034
title: External disks for Files — Identify accessible volumes and safely eject a whole device
status: in-progress
owner: t2034-external-disks
area: os
created: 2026-12-27
updated: 2026-12-27T13:51Z
parent: T2031
---

## Goal

Files needs to list external storage available to the active account and request access to a volume. It must distinguish two volumes on one disk, reused names, reconnection, unavailable and read-only filesystems, and removal during use. T322 already exercises on-demand disk detection.

Please assess the existing disk service and session permissions with Kit. Provide a way to associate requests with one attachment, receive changes, and learn whether a whole disk can safely be removed. Keep internal disks and other accounts’ data out of this interface. Coordinate busy errors with T113 and T111.

## Done when

- [ ] Tell Apps and Kit which operations and access are available on the image, what changes for each attachment and how to handle an interrupted request.
- [ ] Demonstrate with disposable media that a busy or partly unmounted disk cannot report a successful eject and a stale request cannot target a replacement. Check removal and reconnect, including read-only media.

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
