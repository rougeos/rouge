---
id: T2035
title: Kit — Connect Files to authorized external volumes and system eject
status: in-progress
owner: t2035-disks
area: kit
created: 2026-12-27
updated: 2026-12-28T06:25Z
blocked: Files' half (T2031): the chooser's handoff and the demonstration on disposable volumes are done with it.
parent: T2031
---

## Goal

Files currently starts with Home. For T2031, agree with OS how the desktop can watch external devices, open an authorized volume as a separate root and request a whole-device eject. Keep existing refusals for arbitrary folder requests outside Home (D504).

For example, open the second volume of a USB disk in Files and choose a document in the native dialog. Another app still holds it when Eject is pressed. T111 owns the system explanation. After disconnect, a disk using the same label or mount location must not inherit the previous request.

## Done when

- [x] Agree with OS and Apps how to get a current volume root and changed state, including access, loss and an eject reply. Keep disk paths and holder identity out of ordinary app requests.
- [ ] Demonstrate a read, a chooser handoff, a busy refusal with a system message, successful eject and a late reply across a reconnect with disposable volumes.

## Log

- 2026-12-27T11:42Z assigned: kit-coordinator
- 2026-12-27T11:42Z Sent to the base's and the apps' coordinators: what the framework needs.
  - A small service of ours in front of the disk service, in the form of the accounts' and the network's: a state file for each person, a socket for calls, and one file of examples that both sides' tests read.
  - Each device and volume has an id that is new at every attachment, and a volume's root has a path that is new too, so that nothing kept from an earlier disk can reach the next one.
  - Eject is done only when the whole device may be pulled out. A refusal says that the disk is in use, not by whom; the desktop names the holder in its own message (D173, T111).
  - Then the framework's part: a family with a stand-in, so that Files can be built before an image has the service.
- 2026-12-27T11:42Z blocked: the interface of the base's half (T2034)
- 2026-12-27T11:51Z The base's draft of the design is read; the framework can work with it. Answered: how an opened folder is proven to be the disk's that was meant (the state is read before and after), one list of ended ejects from which the desktop says "in use" once, limits for each call, what a person sees while a slow disk is closed at sign-out.
- 2026-12-27T11:51Z The family with its stand-in starts when the base's trial has run and the examples file is there. T2037 (held items) and T2038 (names of a row's buttons) are under way.
- 2026-12-27T12:06Z Two disks with the same name: the service gives the second one a number that stays with it until it is gone, and the framework makes the shown and spoken name from it once, for Files, the Eject button, the message "in use by" and the notice. Proposed to the base and to Apps.
- 2026-12-27T12:25Z A grant for a file on an external disk ends when the volume closes (agreed with the base and apps teams). The base's trial shows it; the stand-in for apps plays a disk that leaves before and after a first read.
- 2026-12-27T12:26Z The folder of an open volume is meant to be new at every opening, not only at every attachment (the base team tries it). For Files and the family of calls nothing depends on it: the folder is read from the state, a path is never the identity of a place.
- 2026-12-27T12:31Z The base team made its plan simpler:
  - No state "checking" after a sleep. A disk whose port kept its power and that was not unplugged stays open as it was. In every other case it is gone before a person's program runs again, and comes back as newly attached.
  - The entry of such a disk in the list of vanished ones says that it happened during a sleep, so the desktop raises no alarm for it.
  - The folder of a volume is new at every opening.
- 2026-12-27T19:35Z From Files' save dialog (T2176): between Files' choice and the framework's answer to the portal there is a moment in which a volume can close. The reconnect check of this task takes it in: a choice held before a volume closed is never answered with what a new opening of that disk has. A failure after the choice was handed over ends the request, as Files does it.
- 2026-12-27T20:41Z From Files (T2192), for the time when this is built:
  - A removal notice is matched with the disk's present state before it is shown: the disk was opened again or another took its place, and the notice goes away. A finished eject can stand beside a disk that vanished. A removal during sleep gives no unplug warning, but work that it broke off can still need attention.
  - The base's file keeps the last 20 of each kind and no word of what was shown. So what was announced is one thing for all windows of the app, not one for each. No further interface is needed yet.
- 2026-12-27T21:31Z One more case for the framework's part, from Apps' T2203: a reader that still has power can list its last finished eject while a new one is asked for.
  - A new request takes back what was said of the last one, and an end that has not changed since is no answer to it.
  - A request whose reply was lost, with no closing seen since, stays "not known"; a newer event says something of the disk, not of who asked.
- 2026-12-27T21:33Z A second case from Apps' T2203: a watcher can miss `closing` and first see that an eject was refused as busy, with the volume's opening the same as before.
  - What was kept of the folder from before that result is not used any more: the first new "busy" for a disk takes back older listings, and a fresh reading is kept. A running copy or move goes on.
- 2026-12-27T21:49Z From Apps' trial (T2207): letting go of what is held on a disk acts on all windows of one process, so a late or repeated call can take back a choice just made in another window. It works as documented; the apps' side shares one release for each closing and waits for it before a new choice.
  - To settle with this task: whether the call should name the closing that it belongs to, so that a late one can do no harm.
- 2026-12-27T22:52Z From the apps' coordinator, for the client of the disks' service: three outcomes stay apart. No reply, or "not known": read the present list with the number from before the call. "Unavailable, busy": this request did nothing. Only "not ejected, busy" with a number names the volumes that are held.
  - The service closes a further connection without a reply when eight are open, so a missing reply is ordinary.
- 2026-12-28T01:32Z From Apps (T2269) and the base: two snapshots of the disks' list that look alike can stand for a different opening of the same disk, when an eject of it succeeded and a later one failed in between. So a screen keeps the disk's warning apart from a copy's result.
  - From the base's sixteenth on, was_writing says no only when nothing was open for writing since the last eject that ended done; not_known when it was open for writing or its last eject did not end done. Until then a no beside a failed eject does not mean that nothing was lost.
- 2026-12-28T01:59Z unblocked
- 2026-12-28T01:59Z assigned: t2035-disks
- 2026-12-28T01:59Z started
- 2026-12-28T01:59Z The base's service is on main (46115f82d). Begun: the state and the names first, so that Files can draw, then opening a volume, then ejecting a disk.
- 2026-12-28T02:02Z The plan is accepted. An app sees the state without any path; opening gives a folder that was proven to be of that opening; ejecting answers with the end as it was, and whether a disk can be taken out is read from the state at the moment it is drawn.
- 2026-12-28T02:06Z Commit 1 pushed on kit/t2035-disks: disks.state, diskName, volumeName, canBeTakenOut in @rouge-kit/system/disks; formatSize in @rouge-kit/intl, used by Files.
  - Run on the Mac: tsc for the package, 10 tests of disks.test.mjs, the desktop's languages test, intl check. No hosted job yet.
- 2026-12-28T02:21Z Commit 2 (5c91f6122): disks.open, disks.eject, startFakeDisks, the trial for the base, a real-mount check as a step of the unit job. On the Mac, with a stand-in for openFolder only: the new tests pass and 18 faults were each seen red.
  - Run 52208699347 on a temporary commit puts four faults into the real-mount check; it is reverted before a landing.
- 2026-12-28T02:41Z Run 52208699347: every job green but unit, red for the four faults put in and for one test whose temporary folder cannot hold items on a runner; that assertion moved to the real-mount check, which passed clean (7 of 7).
  - The device-number fault turned nothing red (the bind case was of another device): the case is now a bind mount within one device, and asserts it.
  - Main merged, the faults taken out, head 445510e78. Clean run and a hosted trial of the base's trial file (gh-52211308765) under way.
- 2026-12-28T03:04Z Run 52211272587 on c71c1755f, main merged: every arm64 and macOS job green; unit has the package's disks tests and the real-mount check 7 of 7. x86_64 still running.
  - After it, two test-file changes (the trial prints what was asserted; one test no longer waits 40 s), head 4fbca729f: hosted jobs gh-52213488728 (the trial against the stand-in, 4 of 4) and gh-52213852190 (the package's tests, 376 pass, 0 fail, 1 skipped).
- 2026-12-28T03:18Z Run 52211272587 has finished: every job that ran is green, x86_64 too (macos-27 does not run on a branch). Branch kit/t2035-disks, head 4fbca729f, is ready for the coordinator to review and land.
  - Not run: the trial on a system image (base runs kit/packages/system/test/disksTrial.mjs), real hardware, and Files on top of it.
- 2026-12-28T04:13Z The calls and the state are on main (daccc5323) and told to the apps' coordinator. Left: the chooser's handoff and the demonstration on disposable volumes, with Files' half (T2031).
- 2026-12-28T04:13Z checked: Agree with OS and Apps how to get a current volume root and changed state, including access, loss and an eject reply. Keep disk paths and holder identity out of ordinary app requests.
- 2026-12-28T04:13Z blocked: Files' half (T2031): the chooser's handoff and the demonstration on disposable volumes are done with it.
- 2026-12-28T04:14Z Framework half is on main (daccc5323); Apps' half is T2031. For whoever takes up the rest:
  - First: with Files' half in, the chooser's handoff (a choice held before a volume closed is never answered with a new opening), then the demonstration on disposable volumes, then T111's message.
  - Start at the README's External disks section, kit/packages/system/src/disks.ts and disksState.ts; startFakeDisks in testing.ts.
  - Base's trial (test/disksTrial.mjs) has not run on an image; it must be bundled first.
  - Not tried: a real stick, a disk vanishing on hardware, the real service.
  - The device-number fault of the real-mount check was not run again after the case was fixed.
  - Translations are unread drafts. Worktree build/worktrees/t2035-disks stays while the task is open.
- 2026-12-28T06:25Z OS T2034 ran the client from desktop 49 against the service in image 52221675647 on arm64. State, Open, busy and Eject passed on virtual FAT and exFAT media. That trial bypassed the Files UI, chooser and system notice.
  - The Files reader from c71f13aaa needs desktop 50 or later. Check the same attachment across an eject and reconnect, then check the visible status with T2305.
