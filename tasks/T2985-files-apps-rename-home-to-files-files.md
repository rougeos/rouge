---
id: T2985
title: Files & Apps — Rename Home to Files (~/files), add Go > Home (~/) read-only root, and use ~/trash
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T02:30Z
parent: T2983
---

## Goal

Update Files and first-party apps for the unified account hierarchy decided by the owner on 2026-12-31 (paired with OS T2983 and Kit T2984).

Owner, 2026-12-31:

"And let's call it files. Both the folder and in the UI. This way you have Apps and Files. Which makes sense. And Home is in the go menu, it's one level up and is the root of what the user can see. That also can't write anything in home, nor delete/rename anything."

Requirements:
- Rename the personal-files folder and sidebar item from "Home" (~/user) to "Files" (~/files) — sitting cleanly beside "Apps" (~/apps) in the sidebar.
- Add a non-removable "Home" item in Files' top Go menu (not a sidebar favorite) that navigates one level up to ~/ showing apps, config, files, and trash.
- Enforce/reflect that Home (~/) is read-only: users cannot create folders, drop/paste files, rename, or delete top-level entries inside ~/.
- Point Files' Trash operations and Trash view to ~/trash (matching OS T2983 and Kit T2984, replacing /home/.volume/<uid>/trash).
- Update Settings, Software, and Open/Save chooser wording where "Home" meant ~/user to "Files" (~/files).

## Done when

- [ ] Rename ~/user (Home) to ~/files (Files) across Files sidebar, Open/Save dialogs, Settings, and Software
- [ ] Add non-removable Go > Home (~/) in Files showing read-only root (apps, config, files, trash) with create/write/rename/delete disabled
- [ ] Point Files Trash to ~/trash in sync with OS (T2983) and Kit (T2984) and verify on both architectures

## Log

- 2027-01-01T02:25Z started
- 2027-01-01T02:25Z First reading of desktop 88 and the Trash view branch.
  - Few places hold the path: Files starts in ~/user, Settings finds the projects folder there, and Files reaches the Trash through /home/.volume. Files already expects files and trash side by side on one volume, so the new places suit it.
  - Work in two parts. First the names and paths: the sidebar, dialogs, Settings and Software say Files for ~/files. Then Home in the Go menu, which is new: Files has no Go menu today, and the root of its windows is the personal folder.
  - Nothing of this lands before the matching OS image. The Trash view itself still waits for the owner’s answer in T2885.
  - Asked OS and Kit: one mount for files and trash, what a person may change inside apps and config, and whether dialogs offer Home.
- 2027-01-01T02:25Z Agreed with Kit: the three parts land together in desktop 90 and its image, not in 88 or 89. Dialogs give apps only what is inside ~/files, never Home, config, apps or trash. Every program uses the same path.
  - The names and paths are in work on kit/t2985-files.
  - A machine that takes that image without a reset would show an empty Files, with its files still in ~/user. The reset comes first, by the owner’s word.
- 2027-01-01T02:26Z Agreed with Kit how the Trash opens: it is an ordinary place now, so the dock, Home and Show in Files all ask for the path ~/trash, and Files shows its Trash view for it. Files never shows the two folders inside as folders.
  - The Trash view on kit/t2885-view keeps its place with a marker of its own in the saved window. With the new layout the path replaces that marker.
  - The portal refuses Home, config, apps and trash by the folder really opened, so a link does not get round it. Kit tests each.
- 2027-01-01T02:27Z OS settled the layout and tried it. Everything stands under the account folder on one mount, and a move from files to trash and back is one rename. Nobody can change the top level. The system makes a missing Trash at a sign-in; no app does.
  - An account of the old form is left untouched, and the sign-in says so. So nothing looks empty after an update. This corrects the entry above.
  - Our part is brought onto desktop 89 and goes to OS, who makes the joint branch for desktop 90.
  - Open: whether Files lets a person change things inside apps and config, or only look. The system allows it. This is a question for the owner, with the design of Home.
- 2027-01-01T02:30Z Names and paths done on kit/t2985-files: files and trash under the account folder, the person's folder called Files, a folder icon. Local suites and types pass. Window checks running on both processors, with a job-only stand-in for Kit's half.
