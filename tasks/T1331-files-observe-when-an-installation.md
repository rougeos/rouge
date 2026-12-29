---
id: T1331
title: Files — Observe when an installation changes even if its desktop entry stays the same
status: done
owner: coordinator
area: kit
created: 2026-12-24
updated: 2026-12-29T22:09Z
parent: T1327
---

## Goal

Files can be showing an app when the Store removes it and reinstalls the same build. In T1327 the desktop entry did not change. A delayed read could open the old removal question. A fresh confirmation prevented the write, but the old launcher press still reached the host.

Expose OS T770’s account records and changes to Files (T771 and T1152). A notification that retires the previous reading immediately followed by a reread can suffice. Keep the immediate launch path and the separate recovery policy in T1155.

## Done when

- [x] A reader distinguishes installed, retained, gone and incomplete readings. Carry each branch’s installation ID and source, image membership, data present, absent or unknown with a reason, and retained name, icon and removal date. Allow a fresh per-app reading.
- [x] Exercise both event orders and a same-build reinstall with identical desktop output. Retire older observations before batched renders, including pending reads. Keep unrelated apps usable. State what delivery must still check.

## Log

- 2026-12-24T18:07Z Taken in from Apps' trials for this reader (T1404, T1418, T1430, T1443, T1444):
  - Which apps are installed and what the disk holds for each come from different readings. A name is given only with evidence from the same reading; else the amount stays without a name.
  - After Remove App Only the app's data is still there and no list names it. An app that was removed can still be running, and an empty list of installed apps does not say that its data is gone.
  - So the reader tells three things apart: installed, removed with its data kept, and not known. Where the reading of the apps failed, nothing is split by app.
- 2026-12-29T19:50Z The base has a draft of its half (base/app-record, 4d040d170b), still in its trial in a virtual machine. What our reader takes from it:
  - `List.kept` is a list of its own beside `apps`: an app that was removed, with one entry for each branch (stable and beta can both be there), each with its branch, source and installation, the time of the removal, and the name and icon or the reason why they are missing.
  - Our `readList` drops `kept` today. It will hand it on apart from the installed apps.
  - An image that does not send `kept` leaves that list unknown, which is not the same as empty.
  - An entry alone says nothing about saved documents or their size. The base adds next whether data is there, and a fresh reading of one app.
  - Files (T771) and Settings (T802) wait for it. It is built here once the service is on main.
- 2026-12-29T19:50Z blocked: The base's service with the records of removed apps (branch base/app-record) is not on main yet.
- 2026-12-29T19:50Z The base plans the record for image 31. Whether data is there, and the fresh reading of one app, come after it as the next piece of T770. The base tells us when the record is on main and how far the second piece is; the reader waits until then.
- 2026-12-29T19:50Z Made exact by Apps: one removed app is one entry of `kept`, with its branches inside it (stable and beta are two). The name, the icon and the time of the removal belong to the app, and the branch, source and installation to each branch. Settings counts the home folder that the branches share once.
- 2026-12-29T20:30Z unblocked
- 2026-12-29T20:30Z started
- 2026-12-29T20:30Z The base's fields are there to read (base/app-record, 0c63c1eb3a, planned for image 31): what is kept of a removed app, whether data is there (yes, no, not known), one app read afresh, and how many are left out beyond 200. Our reader takes them first, so that the base can land; what tells a reinstall of the same build comes after it.
- 2026-12-29T20:30Z Apps asks the base for three more things: a fresh reading of one app that says when it is not complete, an unreadable index told apart from an empty one, and a way to more than 200 removed apps (later, by itself). Our reader gives "incomplete" and "failed" a place of their own from the start.
- 2026-12-29T20:32Z Step 1 pushed for the base to merge: kit/t1331-kept-apps 3915ce3f97.
  - The reader takes List's kept, kept_left_out and has_data.
  - appsService.test.mjs: 29 of 29 against today's interface file and against base/app-record 0c63c1eb3a's (with its recorded answers).
- 2026-12-29T20:40Z Small commit after step 1, for the base to merge: kit/t1331-kept-apps eb55f1b01b (on 3915ce3f97, which fails against base/app-record 9a28e1f2b6 on the unread kept_apps).
  - It adds List.kept_apps and Kept.running; an empty kept list from an index that was not read reads as not known.
  - appsService.test.mjs: 29 of 29 against today's interface file and against 9a28e1f2b6's. Kept.running is written from the coordinator's text: that commit was not on the base branch yet.
- 2026-12-29T20:42Z For the base to merge: kit/t1331-kept-apps 1b0a339222, which includes 3915ce3f97 and eb55f1b01b.
  - The reader takes List.kept_apps, Kept.running, and Read with image_apps, kept_apps and the open mark.
  - appsService.test.mjs: 32 of 32 against today's interface file and against base/app-record 08262fa425's, with its recorded answers.
- 2026-12-29T20:45Z Steps 2 and 3 are on kit/t1331-kept-apps at a537b565bc: readApp (installed, kept, neither, failed, with what was not seen) and followAppChanges.
  - Tests: the package 566 passed, 52 skipped here; Files 767 passed, 100 skipped; Store 269; Settings 123; no failures. The two apps service files are green against today's interface file and 08262fa425's. Types clean.
  - Still open, for the base: no job tells of a change made with the flatpak command or of a kept folder that was deleted, so followAppChanges cannot; an installations mark on List and Watch would.
  - Not checked: nothing was run against a real service or in an image.
- 2026-12-29T20:45Z checked: A reader distinguishes installed, retained, gone and incomplete readings. Carry each branch’s installation ID and source, image membership, data present, absent or unknown with a reason, and retained name, icon and removal date. Allow a fresh per-app reading.
- 2026-12-29T20:45Z checked: Exercise both event orders and a same-build reinstall with identical desktop output. Retire older observations before batched renders, including pending reads. Keep unrelated apps usable. State what delivery must still check.
- 2026-12-29T20:51Z The base has the commit for its landing (1b0a339222; 81 of 81 against its final interface file), and the whole piece is on kit/joint-76.
- 2026-12-29T22:09Z done

## Result

On main with the 76th (cbe2a7b0b6), and in the base's branch for image 31. Removed apps that keep their data, one app read afresh, and when a reading stops holding.
