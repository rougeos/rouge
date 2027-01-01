---
id: T2984
title: Kit & Desktop — Adopt ~/files (Files) and ~/trash under read-only Home (~/) across framework, portal, and dock
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T11:44Z
parent: T2983
---

## Goal

Update Kit, desktop services, portals, Dock Trash, and UI wording to match the owner's unified account layout (~/files named "Files" in UI, ~/trash visibly beside files/apps/config under read-only ~/ "Home").

Owner, 2026-12-31:

"And let's call it files. Both the folder and in the UI. This way you have Apps and Files. Which makes sense. And Home is in the go menu, it's one level up and is the root of what the user can see. That also can't write anything in home, nor delete/rename anything."

Coordinate exact paths and cutover timing with OS (T2983) and Apps:
- Update framework fs/trash/chooser/permission paths and labels from ~/user and /home/.volume/<uid> to ~/files and ~/trash.
- Update desktop permission prompts, file chooser, and Dock Trash wording so personal files are called "Files" (beside "Apps") and ~/ is "Home".

## Done when

- [x] Update all Kit and desktop code, tests, and prompts from ~/user + /home/.volume/<uid> to ~/files + ~/trash
- [x] Coordinate paired landing with OS (T2983) and Apps so images cut over cleanly

## Log

- 2027-01-01T02:25Z Counted on build 88: 37 files of the framework, the desktop and the apps name the old folders. Of the framework's and the desktop's own code it is about five: the standard folders, the file dialogs, the judge of what a dialog may hand out, and the dock's Open Folder. The rest is tests, trials and pages.
  - What today's words call Home is the folder that becomes Files, so every such word is read again, in all languages.
  - It waits for the exact paths from OS (T2983). It can be built in a day and has to land in the same image as the other two halves.
- 2027-01-01T02:25Z Agreed with Apps, to be confirmed by OS:
  - Open and Save dialogs do not offer Home. The portal refuses Home itself, the settings folder, the apps' folders and the Trash in any case, each with a check.
  - The dock opens the Trash by its path, as any folder, and Files shows its Trash view for it. No new request between the two.
  - Proposed: desktop 90, with the image that carries the new layout.
- 2027-01-01T02:27Z The layout is settled by OS and tried (T2983): one mount at ~, in it files, trash, apps and config; a move to the Trash is one rename; Home cannot be changed by anybody.
  - An account from before is not opened by the new image and is left untouched. The sign-in screen says so, which is the desktop's to draw. Asked OS for its reason, and for the way on where a computer has one person.
  - Work starts on kit/home-files.
- 2027-01-01T02:27Z started
- 2027-01-01T02:29Z OS's answer: an account of the old layout is known by the word old_layout, in the list of people and in the answer to a sign-in, before a password is typed. The screen says one sentence, with no button.
  - Only the two test machines can meet it: no product image has been given to anyone. They are reset by hand, each on the owner's word.
- 2027-01-01T02:47Z Built on kit/home-files: one name for the folder in each language, the dialogs' refusal of everything in Home outside Files (both halves), and the Trash opened by its path. kit-core tests pass on arm64 in a Linux machine and the new ones fail with the rules taken out; the portal's are running.
- 2027-01-01T02:49Z First commit pushed to kit/home-files. Unit tests green, both new dialog tests seen failing with their rule taken out. Behaviour parts on hosted runners wait for 04:00Z. Now: the sign-in's sentence for an account of an earlier version.
- 2027-01-01T04:02Z Head d95c644110 pushed: sign-in sentence for an account of an earlier version, services' folder words, OS's interface matched. Hosted jobs started: parts gh-53085574582 (arm64), gh-53085596921 (x86_64); rust gh-53085585450 (arm64), gh-53085607957 (x86_64).
- 2027-01-01T05:49Z Head a90f14213c. Framework parts (dialogs, folders, dock, file requests) green on arm64 gh-53094190224 and x86_64 gh-53094200585; kit-core, portal and compositor greeter checks in gh-53088092109 and gh-53088102073. Not a whole workflow run: to be joined with the base's and the apps' halves.
- 2027-01-01T05:52Z Coordinator: our half is read and accepted, and joined onto the small build after the 89th: kit/joint-90k, 33869c726e. Quick checks pass but for three tests of Files and Settings, which still have the old folder name and change with Apps' half. The base system's coordinator makes the joint branch of the three halves.
- 2027-01-01T05:52Z assigned: kit-coordinator
- 2027-01-01T06:21Z The launchers' check said the old sentence (only what is in Home); repaired on kit/joint-90k, 9823dbb1e5. Parts launchers and launches pass on arm64 (gh-53098491940): 214 checks, 4 not judged on that runner. The joined head of framework and apps is kit/apps-90, 7c06c93ecd; the whole runs start after the small build has landed.
- 2027-01-01T11:15Z checked: Update all Kit and desktop code, tests, and prompts from ~/user + /home/.volume/<uid> to ~/files + ~/trash
- 2027-01-01T11:15Z On main with desktop 90 (411d25c039). No code of the framework or the desktop reads the old folders any more.
  - The base's half comes with image 40. This closes when that image is on main and was looked at.
- 2027-01-01T11:44Z checked: Coordinate paired landing with OS (T2983) and Apps so images cut over cleanly
- 2027-01-01T11:44Z Both halves are on main: desktop 90 (411d25c039) and image 40 (4699e2b22a), tested together in run 53119802786. Kit's readers pass on the new base.
  - It is done once image 40 was looked at on an installed machine.
