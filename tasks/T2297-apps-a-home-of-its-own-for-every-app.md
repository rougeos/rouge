---
id: T2297
title: Apps: a Home of its own for every app
status: done
owner: t807-apps-service
area: os
created: 2026-12-28
updated: 2026-12-29T02:55Z
parent: T1910
---

## Goal

Every app gets a Home folder of its own on the disk, from its first start. Today that Home is in memory, and what an app writes there is gone when it closes.

The owner chose it on 2026-12-27 (T1910): "option 1: A Home of its own for every app, from the start". It is D448.

What a person notices:

- An app that saves by itself, without the system's Save dialog, no longer loses the file. It lies in that app's own folder, where Files shows it.
- Apps that keep their settings at the top of the Home (GIMP, Arduino IDE, Logseq) remember them.
- Nothing of this lands in the person's real Home, and no app sees more of it than before.

How:

- One more folder beside `data`, `config`, `cache` and `tmp` in the app's own place. In the sandbox it stands where the Home is.
- A patch of ours to Flatpak, after the ones we carry. It changes nothing where our folder layout is not used.
- Folders that an app declares as its own keep their place.
- It is kept in snapshots and in backups, as `data` is.

Apps does the other half: the question before an app is removed with its data says that documents may go too, and Settings counts the folder once.

## Done when

- [x] An app's Home is a folder of its own on the disk: a file saved there by an app with its own dialog is there after the app was closed and started again
- [x] The app sees nothing more of the person's real Home than before, and what it is told of the standard folders is unchanged
- [x] Folders that an app declares to keep are found again after the update, in an account made before it
- [x] An image test covers it and was seen red on an image without it
- [x] GIMP and one browser were looked at on the test PC

## Log

- 2026-12-28T05:24Z reworded item 3 of 'Done when'; it was: Folders that an app declares to keep, and a Home of an account made before, are found again after the update
- 2026-12-28T05:25Z started
- 2026-12-28T05:25Z Started. Branch base/app-home from the seventeenth joint branch. First the patches that lay out an app's folders are read, then the new one is written after all others.
- 2026-12-28T05:33Z Apps' half is designed (T771, T802): the questions before an app's data is erased or reset warn that documents may go, and Settings counts the folder with the app's other data. Apps checks it on the image once this has landed and is told the commit.
- 2026-12-28T05:45Z The patch is written (os/patches/flatpak/0016) and Flatpak builds with it. Pushed to base/app-home; the image builds.
  - The test is F29 of the account tests. It first runs on the seventeenth joint branch's image, which has no such patch, and has to fail there.
  - Found on the way: Flatpak never mounted a folder that an app declares two levels down (.local/share/x), because the person's Home has no .local. What an app kept there was lost. With a Home of its own it is kept, in home/.
- 2026-12-28T05:55Z Tried by hand in the build machine, the same test function on two builds of our Flatpak: with the patch all 12 verdicts hold, without it 9 fail.
  - What an app sees was compared for seven kinds of permission, every mount and every name in its Home. The names are the same. The mounts differ by the app's own Home and by apps/, config/ and an ungiven user/ in it, which stay in memory. With the whole real Home given, with --persist=. and with our layout off, nothing differs.
- 2026-12-28T06:06Z Red as wanted: F29 on the seventeenth joint branch's image, which lacks the patch (run 52234089823). 9 of its 12 verdicts fail, the same as by hand: what the app saved is gone at the next start.
  - F3 failed in that run too, by a fault of the new test: its clean-up removed a folder that F3 needs later. Repaired; the next run has to show F3 green.
  - The image with the patch is still being built.
- 2026-12-28T06:58Z The image with the patch is built (run 52234076097, all green). The tests on it run now: all account tests with F29 and F3, and the groups memory and play (run 52243716687).
- 2026-12-28T07:39Z Read whole by the coordinator; its own test F29 is green in all twelve checks (run 52243716687). Two older tests found a trap that is repaired before it lands:
  - After one start with the person's files, an empty folder named `user` stays in the app's Home. A later start without them could save there, and the next yes would hide that document from the app.
  - Nothing of the person's files is reached by it.
- 2026-12-28T07:44Z Run 52243716687: F29 passes in all twelve checks and F3 passes again. RP4, RP5 and G7 are red.
  - G7 is a fault of the test itself, repaired in base/joint-17 since: this branch takes it by a merge.
  - RP4 and RP5 are right: a start with the person's files leaves the empty name user in home/. A later start without them finds an ordinary folder there and writes into it, where the write used to fail.
  - Tried: a name removed or renamed from outside takes the mount from a copy of the app that still runs with it. So the name stays, and gets an empty folder over it that cannot be written.
  - A folder of that name with the app's own files is set aside when the person's comes to stand there, and only while no other copy runs.
- 2026-12-28T07:58Z Repaired in 3b577169b, and base/joint-17 (a7491d434) merged: the head is 53732420e, run 52252209322 (image, account tests, memory and play).
  - An empty folder that cannot be written now lies over user in home/ at a start without the person's files. The name stays on the disk.
  - Files of the app's own under that name are renamed to user.set-aside when the person's folder comes there, and only while no other copy of the app runs.
  - F29 has three new checks. By hand, all three fail on the patch as it was, and all fifteen pass with the repair. What an app sees in its Home is otherwise the same as before the change.
  - Still to come: the run, and the new checks seen red on an image of the earlier patch.
- 2026-12-28T07:58Z Correction: the merge took base/joint-17 at 91626d29a, not a7491d434, which is in it.
  - Part FP also runs by hand with the new checks on the image of run 52243716687, which has the patch as it was. That is the red run for the three new checks.
- 2026-12-28T08:18Z Red run 52252308999: part FP with the new checks, on the image that has the patch without the repair (run 52243716687). F29 fails there in its three new checks and passes its other twelve.
  - Seven other tests are red in it as well: F1, F2, F9, F13, F14, F17, F18. They look like the joint branch's newer tests on an older image; run 52252209322, on an image of its own, has to show that they pass.
- 2026-12-28T09:08Z checked: An app's Home is a folder of its own on the disk: a file saved there by an app with its own dialog is there after the app was closed and started again
- 2026-12-28T09:08Z checked: The app sees nothing more of the person's real Home than before, and what it is told of the standard folders is unchanged
- 2026-12-28T09:08Z checked: Folders that an app declares to keep are found again after the update, in an account made before it
- 2026-12-28T09:08Z checked: An image test covers it and was seen red on an image without it
- 2026-12-28T09:08Z Run 52252209322 on 53732420e is green: the image, all account tests, the groups memory and play.
  - F29 passes in all fifteen checks. F3, RP4, RP5, DL4 and G7 pass, and so do the seven tests that were red on the older image in run 52252308999.
  - Items 1 to 4 are done. Item 5 is open: GIMP and a browser on the test PC, which is not for this agent to touch.
  - This run names its jobs, so it is no verdict for landing: that is the full run of the eighteenth joint branch.
- 2026-12-28T11:19Z blocked: Finished and read. Waits for the eighteenth joint branch; then a look at an image app and a browser on the test PC.
- 2026-12-28T18:50Z In tonight's landing. Its full run is in its tests since 18:37Z; it goes to main once the red rows, all of them faults of tests, are green with their repairs on the same image.
- 2026-12-28T19:13Z blocked: On main with the eighteenth joint branch (c679471ad, run 52346729081): every app has a Home of its own that is kept. Left: GIMP and one browser, looked at on the test PC.
- 2026-12-28T20:58Z On the test PC: Firefox, started from the launcher, has a Home of its own, and its files stay in the app's own folder. GIMP is not installed there; left for the next look.
- 2026-12-29T02:55Z On the test PC, with the twenty-second image: GIMP from Flathub, started from the launcher. Its question named gimp.org as its publisher, confirmed, with the switch for the person's folders on. After Open it started, and what it writes is in the app's own folder, its Home there too. It is removed again. The browser was Firefox, looked at before.
- 2026-12-29T02:55Z checked: GIMP and one browser were looked at on the test PC
- 2026-12-29T02:55Z done
