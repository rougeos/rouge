---
id: T2994
title: Open With: a system app asks the desktop's dialog about a file
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T07:52Z
parent: T625
---

## Goal

Files asks the desktop's Open With dialog about a document, where several apps could open it and nobody has chosen one. Asked for by the apps coordinator, 2027-01-01 (T2992): on image 37 Files opens no document at all.

The dialog has its look and is used for links (T2658). Nothing calls it for a file yet. This is what is left of step 2 of T625.

- A system app asks for one file, or for several of one kind.
- The answer says two things apart: what came of opening, and what came of keeping the choice as the default. A file that opened is never told as failed because the choice could not be kept.
- Cancel changes nothing.

## Done when

- [ ] A call of the library that Files can use from its own place on the image, with its outcomes written down for app authors
- [x] Opening and keeping the default end as two outcomes, each of them tried: chosen, cancelled, no app, the app did not start, the choice could not be kept
- [x] Only the apps that are allowed to may have the dialog shown, and it stands above the window that asked
- [ ] Seen in a real window on both processors, with Files' half by Apps

## Log

- 2027-01-01T04:29Z started
- 2027-01-01T04:30Z Read through: Files on the image is not in a sandbox (os/elements/apps/files.bst, D203). Design half being written: the dialog drawn by Files in its own window, no channel between programs.
- 2027-01-01T04:30Z Design of the first half written; sent to kit-coordinator, waiting for the answer before building.
- 2027-01-01T04:31Z First commit pushed: the package desktop/apps/open-with with its types, and the changes entry for apps' authors (kit/docs/changes/2027-01-01-T2994.md).
- 2027-01-01T04:35Z Built: <OpenWithFiles> in desktop/apps/open-with, the dialog and its translations moved there from shell-questions.
  - Node checks of the flow pass; the one for a choice that cannot be kept and the one for the open going first were each seen red with a fault put in.
  - The window checks (590-open-with-files) go to hosted runners next.
- 2027-01-01T05:13Z Checked on hosted runners, head fd1ac63902.
  - The window checks of Open With over a file pass on arm64 (run 53091217089) and x86_64 (run 53091512055): 24 lines each.
  - The link checks and the earlier dialog trial pass on both; the dialog's canvas stills are byte for byte the same as before on both.
  - A fault put in made the two 'choice could not be kept' checks red (run 53091525445).
  - Not tried: the image's build, and Files' own half (T2992).
- 2027-01-01T05:13Z checked: Opening and keeping the default end as two outcomes, each of them tried: chosen, cancelled, no app, the app did not start, the choice could not be kept
- 2027-01-01T05:13Z checked: Only the apps that are allowed to may have the dialog shown, and it stands above the window that asked
- 2027-01-01T05:14Z Coordinator: read whole, looked at the pictures, and joined into the small build after the 89th (kit/joint-89b). Left: with Files' half by Apps, on the image (T2992). The apps that do not list the kind are T2996.
- 2027-01-01T05:14Z assigned: kit-coordinator
- 2027-01-01T07:52Z On main in the small build after the 89th (58d9383cfd), green on both processors. Left: Files' half (T2992), and seen on image 39.
