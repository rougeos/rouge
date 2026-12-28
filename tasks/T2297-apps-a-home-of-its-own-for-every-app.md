---
id: T2297
title: Apps: a Home of its own for every app
status: in-progress
owner: t807-apps-service
area: os
created: 2026-12-28
updated: 2026-12-28T06:58Z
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

- [ ] An app's Home is a folder of its own on the disk: a file saved there by an app with its own dialog is there after the app was closed and started again
- [ ] The app sees nothing more of the person's real Home than before, and what it is told of the standard folders is unchanged
- [ ] Folders that an app declares to keep are found again after the update, in an account made before it
- [ ] An image test covers it and was seen red on an image without it
- [ ] GIMP and one browser were looked at on the test PC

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
