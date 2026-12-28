---
id: T2325
title: External drives that rest: our client, and our portal
status: done
owner: t2325-resting-drives
area: kit
created: 2026-12-28
updated: 2026-12-28T14:01Z
parent: T2035
---

## Goal

The base's disk service will close a USB drive's volume by itself once nobody has used it for a few seconds, so that it can be pulled out without an eject (T2305). It opens again at the next click.

Our half: the client in `@rouge-kit/system/disks`, and our portal, which keeps files for apps in a sandbox.

An app in a sandbox that has read a file and will save it later holds nothing open but through the portal. So a rest must not take that away while the app runs.

Waits for the words of the service's interface (T2305). What they are to say is agreed with the OS and Apps coordinators on 2026-12-28.

## Done when

- [x] The client lets go of a volume at the service's word for a rest, tells it from an eject, and takes the volume up again without an Open when the rest is given up
- [x] At a rest our portal lets go only of files none of whose apps runs; at an eject as today; both with a check seen red
- [x] A document open in an app on our framework keeps its drive from resting, without the app doing anything for it
- [x] Neither the compositor nor the desktop's program opens a path on a drive later than it was given (a wallpaper, a folder in the dock)

## Log

- 2026-12-28T07:54Z Settled with the OS and Apps coordinators on 2026-12-28:
  - The word stands on the volume, never on the disk's `closing`: `Volume.rest`, `soon` or `closed`. `soon` comes only with `open`: let go now, without an Open. The field gone with the same opening: the rest was given up. `closed` comes only with `closed`: open at the next use, asking nobody.
  - The client gives a signal for a rest beside the one for an eject, and `again()`: it takes up an open volume once more, for the same attachment, volume and opening, both readings alike, no Open, one attempt after a rest that was given up. It refuses a volume that is closing.
  - A word that the client does not know is read as: let go, and take nothing up again.
  - A file that a running app was given keeps the volume open, also while the app has nothing open. One whose apps have ended does not.
  - Preview is the case to test: it reads a page by name, closes the file, and reads the next one later. Two documents in one app: closing one lets go of that one alone; an app that dies lets go of both.
  - The changed interface file and its example lines come first, on a branch of the base's, before either side writes code.
- 2026-12-28T07:56Z assigned: t2325-resting-drives
- 2026-12-28T07:56Z started
- 2026-12-28T07:57Z Read the client, the base's words (base/disks-rest-words) and the portal. Plan and the shape of the calls sent to the coordinators; nothing built before their yes.
- 2026-12-28T08:14Z Piece 1 is built on kit/t2325-resting-drives (d29c849e9): a volume can rest (canRest, untilRest, again), each disk says takingOut, the stand-in plays both, docs and a changes entry.
  - The new words' examples are in a file of their own until the base's service is on main (OS, 2026-12-28).
  - Hosted job gh-52254718968 runs the tests and fourteen faults put back one by one.
- 2026-12-28T08:18Z Run gh-52254718968: 40 of 43 tests passed, 3 failed, no faults run. One was a real defect: after an eject that was not seen, a volume that stays open got new signals only at the next change of the file. Repaired (39d2eaf07); the other was a test's list of keys. Run gh-52255303060 repeats it all.
- 2026-12-28T08:25Z Piece 1 passed its hosted job gh-52255303060, ready to land from kit/t2325-resting-drives (39d2eaf07): 43 of 43 disk tests with none skipped, types clean, Files' folder cache 57 of 57, five repeats green, fourteen faults put back and all caught.
  - Not run: the real-mount check (disks-mounts, part of a kit run).
- 2026-12-28T08:28Z Piece 1 (the client) read and accepted at 39d2eaf07; in the 54th's joint tree. The plan for piece 2, our portal's own hold on a volume while an app that was given a file there runs, is accepted by the coordinator, OS and Apps. The base's service rests nothing before that is in.
- 2026-12-28T08:30Z Piece 1 accepted by the Kit coordinator; it goes into the next build.
  - Piece 2 is written on kit/t2325-portal-holds (322c67b4d): rouge-portal holds one O_PATH handle on a volume's root while an app that was given a file of it runs; lets go at an eject; says for whom in holds.json. Hosted job gh-52257194799 runs its unit tests, clippy and ten faults.
  - The real-mount trial (kit/tests/ci/disks-hold.sh) needs a kit run.
- 2026-12-28T08:40Z Piece 2's hosted job gh-52258257587 passed (c4e2a652a adds one test assertion): 128 portal unit tests, clippy clean, five repeats green, nine faults all caught.
  - Waiting on the kit and desktop runs of c4e2a652a, which include the real-mount trial of the O_PATH hold.
- 2026-12-28T09:00Z Piece 2 is ready on kit/t2325-portal-holds (140fa00f5): holds, and MayRest.
  - Hosted job gh-52259245362 passed: 131 portal unit tests, clippy, five repeats, fifteen faults caught.
  - On c4e2a652a (before MayRest) the kit run 52258719575 and the desktop run 52258719591 passed, with the real-mount trial: an O_PATH handle keeps the volume busy, and it unmounts at once when closed.
  - The look, no code: nothing today opens a path on a drive later than it was given. The compositor draws a fixed gradient and no chosen wallpaper; the shell has no folder in a dock.
- 2026-12-28T09:01Z checked: Neither the compositor nor the desktop's program opens a path on a drive later than it was given (a wallpaper, a folder in the dock)
- 2026-12-28T09:04Z Piece 3 agreed by the Kit coordinator. Written on kit/t2325-keep-for (9db21e0aa): disks.keepFor(path) holds the volume of a document that is open, lets go at an eject, takes it again after a busy one. Hosted job gh-52262326725 runs its tests and nine faults; a kit run is still needed for the real-mount check.
- 2026-12-28T09:16Z The client's half is on main with 934a62375. The portal's hold (piece 2) is read and in the next build's trial (kit/joint-55a). Piece 3's plan is accepted.
- 2026-12-28T09:41Z Piece 3 is ready on kit/t2325-keep-for (5338fa9f3): disks.keepFor(path).
  - Hosted job gh-52266882123 passed: 53 disk tests with none skipped, types clean, twelve repeats green, ten faults put back and all caught.
  - Not run: the real-mount check (disks-mounts, part of a kit run).
- 2026-12-28T09:53Z Kit coordinator: piece 3 (5338fa9f3) received; its whole kit run is 52270243964. Piece 4 is mine: the portal holds the volume of files handed to an app before they are delivered (the gap of 'Open with' and dragging in the second before a drive closes). host.openFiles is read first, then ten lines.
- 2026-12-28T09:54Z Piece 4's plan sent to the Kit coordinator after reading core apps::open and the portal; nothing built before their yes. Piece 3's whole kit run is 52270243964.
- 2026-12-28T10:11Z Piece 4 is written on kit/t2325-hand-over (eff173788): Kit holds a file's drive while it hands the file over, the portal keeps that hold on a socket of its own, and our dialog holds before it answers.
  - Hosted job gh-52272055992 passed: portal and kit-core tests, clippy, repeats green, fifteen faults caught.
  - Whole kit run 52273163982 and the compositor's checks are started. No unit test of the dialog's new wait or of Kit's unit name on the bus.
- 2026-12-28T10:12Z Piece 3's whole kit run 52270243964 passed on arm64 (x86_64 and macOS not run). The real-mount check ran in it, kept-for-a-document included: all passed.
- 2026-12-28T10:28Z Piece 4's first kit run 52273163982 was red at the type check only (a missing word in the native answer's type), fixed in 3bb0b7d95; run 52275824448 started. The compositor's checks 52273170116 passed on arm64 and x86_64.
- 2026-12-28T11:45Z Piece 4: both outside readings received and judged. The agent has the list; piece 4 waits for its repairs, piece 3 can land by itself.
- 2026-12-28T12:43Z A file on its way: the repairs stand on the work branch, each new check seen red once on a hosted runner. The whole kit run and the desktop's checks are started.
- 2026-12-28T13:31Z The third and fourth pieces are on main with the 58th build (658bf0896).
  - A document that an app keeps open (disks.keepFor), or a file on its way to an app, keeps the drive from resting.
- 2026-12-28T14:01Z checked: The client lets go of a volume at the service's word for a rest, tells it from an eject, and takes the volume up again without an Open when the rest is given up
- 2026-12-28T14:01Z checked: At a rest our portal lets go only of files none of whose apps runs; at an eject as today; both with a check seen red
- 2026-12-28T14:01Z checked: A document open in an app on our framework keeps its drive from resting, without the app doing anything for it
- 2026-12-28T14:01Z All four pieces are on main. The trial with a real drive that rests belongs to the base's service.
- 2026-12-28T14:01Z done
