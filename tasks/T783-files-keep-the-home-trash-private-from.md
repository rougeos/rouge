---
id: T783
title: Files — Keep the Home Trash private from sandboxed apps
status: done
owner: os-coordinator
area: os
created: 2026-12-23
updated: 2027-01-01T03:03Z
parent: T723
---

## Goal

The owner chose private Trash in T723. Follow up the T724 Home volume trial after T756. Files will move items in Home directly, outside Flatpak.

Keep payloads and their original locations inaccessible through an app’s general Home grant. A write to the covering directory must fail visibly.

## Done when

- [x] Support same-volume moves and ensure the per-account Trash exists before apps start on a new account and on sign-in.
- [x] Check the Home grant and read-only cover with the image. Confirm Files can put an item back. Keep portal policy in Q179 separate.

## Log

- 2026-12-24T03:03Z assigned: t783-home-trash
- 2026-12-24T03:03Z started
- 2026-12-24T03:08Z Design page written (build/t783/design.md), waiting for the coordinator's word. Tried on the build machine: GLib trashes on the bind only with x-gvfs-trash set by a remount; the person can remove a folder another namespace has mounted over. No code yet.
- 2026-12-24T03:09Z The first design kept the Trash inside the folder that apps are given and hid it there. It is not taken: the Trash is to stand outside that folder, beside the person's files on the same volume, so nothing has to be hidden.
  - What must hold: a move stays one rename, an older account is carried over, and going back to the previous version still opens it.
  - Kit and Apps are told not to build on the path ~/user/.Trash-<uid>.
- 2026-12-24T03:11Z The first design (a cover) is replaced by a trash that stands outside the folder apps are given, because that needs no guard.
- 2026-12-24T03:11Z Kernel checks done on a small btrfs image. Going back to the previous version does not hold for the new shape as described, so the page is not rewritten; the coordinator is told.
- 2026-12-24T03:13Z Decided: two steps, so that going back to the previous version always opens the account. First the account service opens both layouts and changes none; the move of older accounts comes in a later landing, once the version before it knows the new layout.
  - Tried on a small test disk: a move to the trash is one rename and refuses to replace, and a program that held the folder sees nothing else of the trash.
- 2026-12-24T03:15Z New design page written (two steps, so that going back keeps working), waiting for the coordinator's word. Tried on a small btrfs image: the new layout can be built in a snapshot and swapped in with one rename. No code yet.
- 2026-12-24T03:16Z Design agreed; step 1's code started on base/home-trash.
- 2026-12-24T03:16Z Coordinator: the page with the format is agreed, with four corrections. The person's volume holds the files and the trash side by side; the home shows the files only; the person's own programs reach both through a second mount that no sandboxed app is given.
  - An older account is moved in a later landing: a complete copy is prepared (without copying data) and swapped in at once, so the account is always wholly in the old form or wholly in the new one.
  - Kit and Apps have the paths. Now: the code of the first landing.
- 2026-12-24T03:24Z Step 1's code is written in the worktree; unit and root tests of the account service pass in rouge-base. Now: the guest tests (TR1 to TR3, F21) on a TEST image in a VM.
- 2026-12-24T04:09Z Step 1 committed on base/home-trash, not pushed: diff with the coordinator. In a VM (aarch64 TEST image of a green main run, the branch's service bound over it) TR1, TR2, TR3 and F21 pass; an old account's mounts and modes are the same as under main's service. Unit tests and the root tests of folder.rs and session.rs pass in rouge-base. Not run yet: the workflow (needs the push), x86_64, the request-time rows.
- 2026-12-24T04:11Z OS coordinator: the first half is read whole and accepted with two small points: a mount left over from another folder is never taken for this person's Trash, and the service's other tests that need root run in the workflow too.
  - Both outside reviews run now. Then one push for the account tests, and a full run before it lands. No folder changes its layout with this half.
- 2026-12-24T04:20Z OS coordinator: both outside reviews of the first half are read. Folders as they are today were found sound by both.
  - A change of place, before anything uses it: the person's volume is mounted a second time at /home/.volume/<uid>, not at /run/rouge/volume/<uid>. A service that is told to keep out of /home would have reached the files through the old place.
  - Six small repairs go with it. Then one run of the account tests, and the full run.
- 2026-12-24T04:38Z After the readings: second mount moved to /home/.volume/<uid>, the top's owner and mode checked, a foreign mount there left alone, flush through the second mount, test checks tightened; the workflow of root tests now takes every ignored test. Unit and root tests pass in rouge-base. Now: TR and F21 again in a VM, then one push.
- 2026-12-24T04:49Z The decision record (D415) and the spec text for the first landing are written, ready to go in with it: two layouts, the second mount, what happens when it cannot be made.
- 2026-12-24T04:59Z Pushed base/home-trash. Runs: base 51513597772 ([accounts]), accounts-root 51513403057 (started by hand on the branch). The branch adds its own name to base.yml; that commit is not for main.
- 2026-12-24T04:59Z The repairs after both outside readings are read and accepted. The second mount is at /home/.volume/<uid>; a mount that is not this folder's own is never taken for its Trash; a volume whose top others could enter gets none.
  - In a VM a service that may not see /home sees nothing of it, whether started before or after the sign-in, and does not hold the folder at the sign-out.
  - Open: one of the root tests was refused a mount several times at the sign-in after a forced close. Its cause is looked for before anything lands.
  - The full run comes after T617, which changes the same places.
- 2026-12-24T05:44Z accounts-root on the branch is green (run 51517682534): 54 passed; 2 held-folder tests left out, the runner's 7.0 kernel has no btrfs shutdown ioctl. Both pass here on 7.2.
- 2026-12-24T05:47Z The refused mount (EPERM) at the sign-in after a held close did not come back in about 40 repeats with kernel probes. main's code fails at the same call too, once (with ENOENT). Cause not found; the error now names the call, file system, device and flags (47c1867dc).
- 2026-12-24T05:48Z The coordinator has read 47c1867dc and accepts it: the root tests now cover the whole account service, where main runs those of the space part only. Two of them need a kernel that can shut a file system down under its holder; the hosted machine's cannot, so they are left out there with a warning and run in a VM.
  - The mount that was refused once did not come back in about 40 tries with probes on the kernel, and its cause is not known. The error now names the call, the device and the flags, so the next one can be traced. The search ends here.
  - Next: the full run 51513597772, then main's sign-out change (T617), then one last full run.
- 2026-12-24T06:09Z base run 51513597772 on the branch (x86_64) is green: 77 account checks passed, none failed, TR1 TR2 TR3 F21 among them. Waiting for base/signout-cut to land before merging main.
- 2026-12-24T06:09Z Run 51513597772 is read by the coordinator: 77 account checks pass, none fails, TR1 to TR3 and F21 among them.
  - Seen in the evidence: an app with every grant for the person's folder finds nothing of the Trash, also not from a folder that it held open while it was deleted; an account that a newer version changed is refused in plain words, and nothing of it stays open.
  - It waits for the cheaper sign-out (T617) on main, then one merge and one last full run.
- 2026-12-24T06:50Z main merged (T617 in). The second mount is now set aside before the sign-out's resizes and put back if the close stops. GB covers both layouts and a poweroff during a give-back (GB6). Unit 135 and space root 40 pass here; the two longest run in CI. Pushed for the full run.
- 2026-12-24T07:25Z The coordinator read the last merge's own changes: the Trash's mount set aside during a sign-out's resizes, and GB6. Accepted.
  - At the landing GB6 announces its order to switch off, so that the time limits of T1136 judge it too.
- 2026-12-24T08:21Z Full run on the merge is green: base 51530095286 and accounts-root 51530092618 (758fe1294). GB1 to GB6 (both layouts), TR1 to TR3 and F21 pass on x86_64. With the coordinator for landing.
- 2026-12-24T08:21Z Read by the coordinator: 199 of 199, with the six known ones recorded; TR1 to TR3, F21 and GB1 to GB6 pass, and the machine was off 2 s after a shutdown in the middle of a give-back. First half merged to main with D415; no account changes yet.
  - Left: the second half, once a published version has the first. Then new accounts get the Trash, the others are moved, and Files follows (T1222).
- 2026-12-24T10:08Z The first half is on main and its full run there is green (51550102608: 231 pass, 6 recorded, none failed). The second half, which makes new accounts the new way and moves the others, comes once a published version with the first half is the one to go back to.
- 2026-12-26T10:17Z blocked: The first half is on main. The second half, which gives each account its Trash and moves the old ones, comes one published version later, so that going back a version still works.
- 2026-12-31T07:20Z The second half starts: new accounts get their Trash, and the accounts that exist are moved. The two versions before (images 33 and 34) can open both arrangements, so going back keeps working. The owner asked for it on 2026-12-30: files cannot be deleted in Files today.
- 2026-12-31T07:20Z assigned: t783-accounts
- 2026-12-31T07:23Z started
- 2026-12-31T07:23Z Plan for the second half written. An old account is moved by preparing a copy that shares the data, then swapping it in at once; the cost does not grow with the number or size of files. The published versions 33 and 34 have the same account code as main, so going back is tried against it. No choice for the owner found.
- 2026-12-31T07:52Z The move is written. In tests on a test disk, 200,000 files in 20,000 folders are moved in under a second, and everything compares equal. A full folder that cannot grow keeps the old arrangement and loses nothing. Now: the tests in a virtual machine with image 34.
- 2026-12-31T09:17Z The second half is committed on base/trash-accounts, not pushed, and ready to be read. In a small VM with image 34: a new account has a Trash, an old one is moved and everything compares equal, a power cut after each of five steps still ends in a whole moved account, and image 34's service opens both afterwards. A folder that is full and cannot grow keeps the old arrangement and loses nothing. Not run yet: the full workflows, x86_64, and both outside readings.
- 2026-12-31T09:20Z Coordinator: the second half is built and read (local branch). Every account gets its Trash: a new one is made with it, an older one is moved over once, at a sign-in.
  - Nothing is copied: a second copy that shares the data is arranged and then exchanged with the first in one step. A power cut leaves the account wholly old or wholly new; tried after each of the five steps.
  - 100,000 files take about 0.15 seconds. If it cannot be done, the person signs in as before and it is tried again.
  - The image before opens both kinds, so going back works.
  - Left: both outside readings, a run on the images of both processors. Then it goes into image 36 or 37.
- 2026-12-31T09:27Z Coordinator: both outside readings are in and judged. The design stays; review points are being repaired. One second reading of that file follows, then the runs on both processors.
- 2026-12-31T09:39Z Review points repaired on the work branch, local. Root tests pass in the build machine; each new test is being run with its repair taken out. The VM rows wait for room for another test machine.
- 2026-12-31T10:03Z Resumed after a pause. Each repair's test is red with the repair taken out (18 of 18). Running the VM rows and the five cuts now, waiting for room beside another test machine.
- 2026-12-31T10:21Z VM rows: waiting for room between another task's test machines; the machine is loaded, so this takes a while. The one-boot run of all rows ran short of memory at 1536 MB (as it did before the repairs); rows are run a group a boot after the cuts.
- 2026-12-31T11:15Z Review points repaired and checked: root tests pass, each new test red without its repair, VM rows and all five power cuts pass, source checks pass. On the work branch, local, not pushed.
- 2026-12-31T11:27Z The coordinator read the whole move of an account to the layout with a Trash and found it right. The second outside reading is in: nothing loses files. Six small points for rare folders are being repaired; then the full checks on both processors.
- 2026-12-31T11:48Z Six further review points repaired and checked (tests red without each repair, root tests, VM rows and one power cut). Committed on the work branch, local, not pushed.
- 2026-12-31T11:49Z The review points are repaired and the coordinator has read them. The branch is pushed; the account checks run now on both processors.
  - Three more kinds of folder keep the sign-in as it was, without a Trash: a locked subvolume in it, a subvolume more than about 4,000 characters deep, and more than 100,000 names at its top.
- 2026-12-31T12:16Z One root test was red on GitHub's machine, and it was the test: it asked for another account's rights through a folder that is closed to that account there. Shown here with the old and the new test. It asks from inside now; the move itself did not change. The root tests run again.
  - The account checks of this branch run on x86_64. On arm64 the same rows ran in a virtual machine of ours; the full arm64 run comes with image 36 or 37.
- 2026-12-31T12:45Z Correction: the reason given at 12:19Z was not the one that made the test red on GitHub. It was red there again.
  - The real one: GitHub's machine has Ubuntu 26.04, whose `test` program looks at a folder's plain rights only and does not know access lists. It said "no access" where the system itself says "yes".
  - Shown on Ubuntu 26.04 with the old test (red) and the new one (green). The test asks the system itself now. The move of the folders did not change. The root tests run again.
- 2026-12-31T13:08Z The root tests are all green on GitHub (52967074829). Of the ten account jobs on x86_64, eight are green and two red. Read:
  - The one with a full disk took its snapshot at the folder's old place, where there is none any more. No file was lost; every other case of it passed. The test is repaired.
  - The other is a time limit: a password was changed in 9.0 seconds beside heavy writing, where 8 are allowed, on a machine that was 1.3 times slower than usual. The same was seen before this change.
  - Both run again now, on the same image (52970195111). Nothing in the system itself takes snapshots of a person's folder at the old place.
- 2026-12-31T13:27Z The password part passes in its second run (52970195111). The full disk part did not run there: the coordinator had given it a wrong name. It runs now (52972986190).
- 2026-12-31T13:49Z assigned: os-coordinator
- 2026-12-31T13:49Z All checks on x86_64 are green now: the root tests, and the account checks with the full disk (52972986190) and the changed password (52970195111) in a second run. Merged into the branch of image 36, which runs everything on both processors.
  - Going back to the version before keeps working: it opens an account that has been moved.
- 2026-12-31T17:40Z Correction to 13:49Z: image 36's full run has the account checks on x86_64 only, not on both processors. The root tests on real file systems are green in it (53006420490).
  - On arm64 the same rows ran once in a virtual machine of ours. I run them again on image 36 itself, and on a kernel with 16 KiB memory pages, as the M1 Air has. That has not been tried yet with the move.
  - The M1 Air gets image 36 only after that.
- 2026-12-31T21:41Z Image 36's full run is green (53006420722): x86_64 with all its tests, arm64 as a build and lint only, since that run tests nothing on arm64. The account-move tests run now on image 36's arm64 image in a virtual machine, and after it on the image with 16 KiB pages.
- 2026-12-31T21:44Z The account-move tests are green on image 36's arm64 image (part TR, in a virtual machine): 8 of 8, 593 s.
  - An older account is moved at a sign-in, once, and everything compares equal. The same after a power cut at each of the five steps of the move.
  - A new account has its Trash, and a sandboxed app sees nothing of it.
  - Next: the same on the image with 16 KiB pages, which is being built.
- 2026-12-31T21:56Z On main with image 36 (ac8e24c499).
- 2026-12-31T21:56Z unblocked
- 2026-12-31T21:56Z The second half is on main now: an account has its Trash, and an older account is moved at its next sign-in. Left before it closes: the same tests on the image with 16 KiB pages, and Files using it on an image (T1451).
- 2026-12-31T22:08Z Files' own Trash code works with the accounts of image 36, on both processors (T1451, by Apps): what is put back is the same file with the same content and dates, and where the name is taken, both files and the record stay.
  - Left: the tests on the image with 16 KiB pages.
- 2026-12-31T22:57Z First run of the account tests on image 36 with 16 KiB pages: seven of eight rows pass, among them a power cut at each step of the move.
  - The red one is the move of an old account: everything compares equal and no copy is left, but the test found a second move. There was none: the service's journal has the move once, and the next sign-in moved nothing.
  - The test read the journal from the beginning of a whole second, and the first move stood in that same second. It now counts the service's lines; a second check with the same weakness is repaired too.
  - The whole part runs again on the same image.
- 2026-12-31T23:08Z Image 36 with 16 KiB pages: all eight rows of the account tests pass, a power cut at each step of an account's move included, in 601 s. With that the account's move and its Trash are tested on x86_64, on plain arm64 and on arm64 with 16 KiB pages.
  - My word for the M1 Air is given to the Mac coordinator and the lead, for main's commit and its signed build, once that build has ended green and the owner has named a moment.
- 2026-12-31T23:08Z checked: Support same-volume moves and ensure the per-account Trash exists before apps start on a new account and on sign-in.
- 2026-12-31T23:08Z checked: Check the Home grant and read-only cover with the image. Confirm Files can put an item back. Keep portal policy in Q179 separate.
- 2026-12-31T23:08Z Both items are met on image 36: a Trash is there before any app starts, for a new account and for an old one at its sign-in (TR1, TR4); a sandboxed app sees nothing of it (F21); Files puts an item back (T1451). The task closes when main's own run of 36 is green.
- 2027-01-01T01:30Z Main's run of image 36 is green. On the test PC the account from before got its Trash at the first start of 36, in 12 ms, with its files in place.
- 2027-01-01T01:30Z done
- 2027-01-01T03:03Z The Trash's tests pass on image 37 for arm64 too (six of six). This Mac was busy, so the two checks of waiting times say nothing.

## Result

Every account has a Trash of its own, made before its apps start; an account from before gets it at its first sign-in. Shown in tests on both page sizes and on the test PC. Emptying the Trash is T2889.
