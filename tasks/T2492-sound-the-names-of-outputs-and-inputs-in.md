---
id: T2492
title: Sound: the names of outputs and inputs in the person's language
status: done
owner: t2386-drawn-icons
area: kit
created: 2026-12-28
updated: 2026-12-29T03:19Z
parent: T2477
---

## Goal

The base system gives each output and input a short name of its kind from its twenty-third joint branch on: Headphones, Speakers, Digital Output, Microphone, Screen (T2477). A device with a name of its own keeps that.

These names are in English. To translate them the base says two more things beside the name, `rouge.sound.kind` and `rouge.sound.number`. The name shown is made from those two and never from the English text.

It is done once, in `@rouge-kit/system`, for the menu bar's sound menu and for the page in Settings.

## Done when

- [x] The sound reader tells each output's and input's kind and number, where the base system says them
- [x] One function of the package gives the name to show, in the person's language: from the kind and the number, and the device's own name where there is no kind; the menu bar's sound menu and Settings use it
- [x] A kind that is not known yet shows the name as it came; checks for each kind, for a number, and for a device without a kind

## Log

- 2026-12-28T22:53Z started: t2386-drawn-icons: reading the base's page and our reader first
- 2026-12-28T22:57Z The base's words are settled (os-coordinator): rouge.sound.kind, ten values, and rouge.sound.number, only on the second and later ones that read the same.
  - A number may be written as text or as a number; both are taken.
  - Two things with the same name of their own have a number and no kind: their name holds it already, so it is shown as it came and the number is not added again.
  - Plan: the reader tells both for each output and input; one function in @rouge-kit/system gives the name to show; the sound menu and tile use it; the stand-in sound server gets all ten kinds, two of a kind, and a device whose own name is Speakers.
- 2026-12-28T23:02Z Pushed: kit/t2492-sound-names, 8fe182cf2, one signed commit on kit/joint-67.
  - The reader tells kind and number for each device and for the output in use; soundDeviceName in @rouge-kit/system gives the name to show; the sound menu and the Sound tile use it; ten texts in seven languages, all drafts.
  - Seen on the Mac: the types of the whole tree, and the Node checks of the names, the menu and the database's copy; nine faults put in one at a time, each red in the check named for it.
  - Settings' own call is the apps' coordinator's, told how by message and by the change note.
  - Going: a hosted job with the reader's Rust tests, its check against the stand-in server, and the sound menu in German (gh-52404525789).
  - Seen once and not from this change: the database's test of the output (soundOutput.test.mjs) was red in its first run here, a second 'unknown' before the value; 3 more runs green, and 12 of 12 on the tree without this change.
- 2026-12-28T23:16Z The hosted job is green (gh-52404525789, arm64, at 8fe182cf2): the reader's 12 unit tests of sound, its check against the stand-in server 40 of 40, the sound menu's part 14 of 14.
  - In German all sixteen made-up devices read as wanted, among them 'Kopfhörer 2', a device really named 'Speakers', 'DELL U2720Q 2' and a kind that is not known; the tile says 'Kopfhörer 2' for the output in use.
  - Four faults, each red in the lines named for it before and nowhere else: a number written as text not taken; the output's line without its kind; the tile with the server's name; one German word changed. Green again after.
  - Settings' call is the apps' own commit (fd87a58477). Both are in kit/joint-68, whose run covers them on both processors.
  - Not seen: the base system's own words on an image; that is T498's comparison. The translations are drafts that no person has read.
- 2026-12-28T23:16Z checked: The sound reader tells each output's and input's kind and number, where the base system says them
- 2026-12-28T23:16Z checked: One function of the package gives the name to show, in the person's language: from the kind and the number, and the device's own name where there is no kind; the menu bar's sound menu and Settings use it
- 2026-12-28T23:16Z checked: A kind that is not known yet shows the name as it came; checks for each kind, for a number, and for a device without a kind
- 2026-12-28T23:24Z Read by the coordinator and in the 68th's joint tree (kit/joint-68).
- 2026-12-29T03:17Z On main with the 68th (c768688d63, fbf812412d); each file of its own is the same there. Its scratch and its node_modules are deleted; tools/folders keeps the worktree while the task is in progress.
- 2026-12-29T03:19Z done

## Result

A sound output or input has its name in the person's language.
On main with the desktop's 68th build (fbf812412d), whose whole run was read on arm64, x86_64 and macOS.
