---
id: T3205
title: The dialog at an app's first start says when a yes makes a folder
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T10:29Z
blocked: The dialog's design (T2891), which is with the owner, and the new word from the base system.
parent: T2882
---

## Goal

When an app asks for a folder that the person does not have, Videos for example, the first dialog says that saying yes makes it.

The owner answered T2882 on 2027-01-02: a yes makes the folder, and the app gets that folder alone. "Since we control apps with Flatport, we'll switch most apps to request Folder/App, and not just Folder."

- The system marks such a folder in its question (`will_be_made`). A folder the app may only read is never made.
- With several of them it is said once
- The words belong to the dialog that the owner is looking at in T2891, and go in with it

Meant for the image after 48.

## Done when

- [ ] For a folder the person does not have, the first dialog says once that it will be made; nothing is said for folders that are there
- [ ] On a base without the new word the dialog is as today
- [ ] Checked on both processors with the service's own examples, and looked at on an image

## Log

- 2027-01-02T08:00Z blocked: The dialog's design (T2891), which is with the owner, and the new word from the base system.
- 2027-01-02T08:01Z Agreed with Apps and proposed to the base system:
  - The line stands only when one of the person's own folders is made, such as Videos. An app's folder inside one that is there is not worth a line.
  - It goes away when the switch for files is off, since no folder is made then.
  - Words: "This creates your Videos folder." and, for several, "This creates the folders you don’t have yet."
- 2027-01-02T08:01Z The base system's word is 'top' (the person's own folder is missing and a yes makes it), 'inside' (only the app's folder in it is missing) or left out. The line stands only with 'top'.
- 2027-01-02T08:01Z Correction, the base system's last word: the mark is simply true when the person's own folder itself is missing and a yes makes it, and left out otherwise. Nothing is said of the app's own folder inside one that is there.
- 2027-01-02T09:02Z From Apps, 2027-01-02: the sentence becomes a second line in that folder's own row, as the owner asked for one row per folder in T2891. Apps draws it in that round; this task waits for it.
- 2027-01-02T10:01Z From the folder dialog's fifth round (T2891), not settled yet: the row itself says "Create folder “Videos/Photos”", which implies read and write. There is no second line "This folder will be created". Wait for the owner's yes there before taking the words.
- 2027-01-02T10:29Z The folder dialog is approved (the owner, T2891, 2027-01-02 10:26Z: "Yes. And design is good. Ship it!"). Its row says "Create folder ..." itself. This task can go on once that dialog is in the library (planned for desktop 101).
