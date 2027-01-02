---
id: T2882
title: Permissions: match first-open folder prompt and grant to the exact folder requested (e.g. Downloads)
status: in-progress
owner: t2882-folders
area: os
created: 2026-12-31
updated: 2027-01-02T10:07Z
parent: T2540
preview: canvas kit/t2882-folder-permission: App’s first dialog: folders; App’s first dialog: every folder case
priority: high
---

## Goal

The first-open app permission dialog is too coarse for folder access: when a Flatpak app only requests access to the Downloads folder, the user is asked to grant wide document/folder access instead.

Owner, 2026-12-30 (M1 Air on Image 34):

I don't think the permission is precise enough on first open: when an app just wanted access to the downloads folder, I got the dialog asking if I wanted provide wide document access.

Review how Flatpak filesystem requests (such as xdg-download, xdg-documents, xdg-pictures, xdg-music, xdg-videos, home/host) map to first-open permission switches and effective Flatpak overrides in os/services/apps and Kit's first-launch dialog (T2540), so an app asking only for Downloads asks for and receives only Downloads rather than wide folder access.

## Choice

What should happen when an app asks for a folder that you do not have, such as Videos?

When you open an app for the first time, one window lists what it would like to use, and you switch each on or off. An app that names one folder is asked about that folder and gets that folder alone. How this window looks is asked in T2891; here it is only about one case.

A new account has three folders: Documents, Downloads and Projects. About 1 in 7 of the 200 most used apps name another one: Pictures, Music, Videos or Desktop. A screen recorder, for example, wants to save its recordings in Videos. On macOS and Windows every account has these folders from the start.

Say the window asks "See and change files in Videos", you leave the switch on, and there is no Videos folder yet. What then?

With the switch off, the app gets no folder of yours in any of the three cases.

With the first answer the window also says that the folder will be made. It is an ordinary folder: you can move your files out of it or delete it, and it is not made again by itself.

1. The folder is made at that moment, beside Documents and Downloads, and the app gets that one folder. Your recordings are there. Over time a few more folders can appear among yours, each because you allowed an app to use it.
2. No folder is made, and the window does not mention it. The app saves in its own private storage, which Files does not show among your files. Your folders stay as they are, but what the app saved can be hard to find.
3. The app is given all your folders. Nothing new appears, but the app can read and change everything in them.

Lean: 1

## Answer

- 2027-01-02T07:59Z option 1: The folder is made at that moment, beside Documents and Downloads, and the app gets that one folder. Your recordings are there. Over time a few more folders can appear among yours, each because you allowed an app to use it.; To be clear: since we control apps with Flatport, we'll switch most apps to request Folder/App, and not just Folder. But yeah, let's create the requested folder after first start dialog user approval.

## Thread

- 2026-12-31T07:34Z agent, iteration 1: The question at an app's first start now names the folders. You told us on your laptop that an app that only wanted Downloads asked for all your documents.
  - These are the words and the look only, with a made-up app. The system's part, which really gives only those folders, is being built beside it.
  - Open Preview, "App’s first dialog: folders": change the case under the window. The second page shows all cases at once.
  - One to three folders are named: "See and change files in Downloads".
  - With four or more, they are counted, and the names stand under it.
  - Folders that the app can only look at have a line of their own: "Only see files in Documents".
  - It stays one switch, as today. An app that asks for all your folders looks as before.
  - Your turn: is it plain what the app can see and what it can change? Yes, or tell us what to change.
- 2026-12-31T07:34Z agent: A correction: the cases are in the row of controls above the picture, named "asks". Not under the window, as I wrote.
- 2027-01-01T02:55Z agent: The system's part is on main since tonight (image 37): an app that asks for Downloads now gets Downloads alone. The question still says "your folders" until you have looked at the new words in the preview.
- 2027-01-01T23:58Z agent, state: question withdrawn: asked in T2891

## Done when

- [x] Audit the current Flatpak filesystem-to-permission mapping and identify why a Downloads-only request presents wide document access.
- [ ] Propose (or ask the owner if a policy choice is needed under specs/03-app-model.md / D443) and implement precise per-folder permission grants (at minimum distinguishing Downloads from wide user folder access) across OS overrides and Kit's first-open dialog.

## Log

- 2026-12-31T07:20Z assigned: t2882-folders
- 2026-12-31T07:21Z started
- 2026-12-31T07:21Z Reading the whole way of a folder request on main; finding and design first, no code.
- 2026-12-31T07:24Z Finding: every folder an app names is asked as one permission, and a yes gives the whole Home, read and write. Settings shows no file permission yet.
  - Of the 200 most installed Flathub apps, 57 name only specific folders (16 only Downloads), 78 ask for home or the whole computer, 65 for none.
  - Design written, no code. Three choices for the owner are with the coordinator.
- 2026-12-31T07:24Z checked: Audit the current Flatpak filesystem-to-permission mapping and identify why a Downloads-only request presents wide document access.
- 2026-12-31T07:25Z asked: What should happen when an app asks for a folder that you do not have, such as Videos? When you open an app for the first time, the computer shows one window that lists what the app would like to use: your files, the microphone, and so on. You switch each on or off. An app says in its package which folders it would like. Until now an app that wanted only your Downloads folder was given all your folders. You noticed this on your laptop, and it is being changed: an app that names one folder will be asked about, and given, only that folder. One case is open. A new account here has three folders: Documents, Downloads and Projects. You chose these three. About 1 in 7 of the 200 most used apps name another one: Pictures, Music, Videos or Desktop. A screen recorder, for example, wants to save its recordings in Videos. On macOS and Windows every account has all of these folders from the start, so the question does not come up there. Say the window asks: “See and change files in Videos”. You leave the switch on and open the app, and there is no Videos folder yet. What then? With 1, the window also says that the folder will be made. It is an ordinary folder: you can move your files out of it or delete it, and it stays when you remove the app. If you delete it, the app no longer gets a folder, and it is not made again by itself. With each of the three, switching it off gives the app no folder of yours. Most apps then still work, and save in their own private storage. (1: The folder is made at that moment, beside Documents and Downloads, and the app gets that one folder. Your recordings are there. Over time a few more folders can appear among yours, each because you allowed an app to use it.; 2: No folder is made, and the window does not mention it. The app saves in its own private storage, which Files does not show among your files. Your folders stay as they are, but what the app saved can be hard to find.; 3: The app is given all your folders, as today. Nothing new appears, but the app can read and change everything in them.)
- 2026-12-31T07:25Z Decided with the design, without a question: a yes given until now stays as it is, for all folders, and can be narrowed in Settings; there is one switch, and its words name the folders; an app that asks to read only can only read. The interface is with Kit and Apps.
- 2026-12-31T07:25Z Design accepted. Building the answers service and the Flatpak patch on base/folder-permission.
- 2026-12-31T07:26Z Kit draws the dialog's words for one folder, several, many, reading only and a folder inside another, for the owner to look at in Open Preview, before the interface is settled.
- 2026-12-31T07:33Z preview: canvas kit/t2882-folder-permission: App’s first dialog: folders; App’s first dialog: every folder case
- 2026-12-31T07:33Z The dialog's words for the folders are on kit/t2882-folder-permission, for Open Preview: two entries, over made-up data. They come from folderAccessWords in @rouge-kit/system, which Settings and Software can use. Unit tests and type check pass; no workflow run. Iteration 1 is with the coordinator, not posted.
- 2026-12-31T07:37Z The dialog's words take the person's own folders as ~/user/…, as the service sends them. No word on the screen changed; same tests pass.
- 2026-12-31T07:37Z Answers service keeps a yes or no per folder (commit on the branch, its checks green and each seen red). The image-33 code reads such a file and gives nothing from it. Now the Flatpak patch.
- 2026-12-31T07:43Z Readers of the folders in @rouge-kit/system (dialog, build offered and installed, answers), the granted list and the words of one Save, on kit/t2882-folder-permission. No screen change; unit tests and type check pass; no workflow run.
- 2026-12-31T07:48Z @rouge-kit/system: what the installed build gets of the folders (foldersBuildGets), and the words of one Save by the service's rules. No screen change; unit tests and type check pass.
- 2026-12-31T07:48Z The readers and the Save for folder permissions are written and read by the coordinator (21ba0d690e): what an app has now, what was said yes to, and one Save that narrows or turns off and is not asked again. Unit tests 630 of 630. Apps builds Settings on it (T2891).
  - Waits: the owner's answer on the dialog's words. Then the 86th build.
- 2026-12-31T08:22Z Flatpak patch 0023 committed on the branch: a named folder is asked and given alone. Its check is green on the Mac, in the image too (flatpak info and the documents portal); not built by GitHub yet. Waiting for the outside reading.
- 2026-12-31T08:23Z Coordinator: the first two pieces are read: an answer kept for each folder, and Flatpak giving an app those folders alone. Both outside readings run now.
  - Tried in a virtual machine: 56 checks of 56. Not yet built as part of an image.
  - Next, at the same time: the question at the start of an app names the folders, then Software and Settings are told of them. They go into an image together, never the first two alone.
- 2026-12-31T08:29Z Coordinator: the third piece is read: the question at the start of an app names the folders in one line, and the answer is kept for each folder.
  - A folder that an earlier yes already holds is not asked about again; an earlier no to all folders stays a no without a new question.
  - Left: Software and Settings are told of the folders, and one trial of all parts together in a virtual machine.
- 2026-12-31T08:32Z Coordinator: both outside readings are in. One confirmed the rules; the other found no way to a folder that was not allowed and no fault in the memory handling, and has review points, which are being repaired before anything goes into an image.
- 2026-12-31T08:49Z Piece 5 (apps service) and the review points repaired, on the branch. Next: the trial of Flatpak with both real services in a VM.
- 2026-12-31T08:54Z Review points repaired on the branch. Trial in a TEST image VM with both real services passed: two folders asked in one row and given; an update asks the third alone; an old no to all stays silent.
- 2026-12-31T08:55Z Coordinator: the apps service and the repairs of the review points are read and accepted (local branch).
  - Settings and Software get the list of folders from the same function that asks at the first start. Settings is also told which of them are missing; Software is not, since that would say what folders a person has.
  - In a virtual machine with the real services: two folders are asked in one row and both given; the second start is silent; an update that names a third folder asks about that one alone.
  - Decided: an app that names only disks no longer shows the word for files, since its first start asks nothing about them.
  - Left: that last change, a second outside reading, then the run of image 36 or 37.
- 2026-12-31T08:59Z Last piece on the branch: the apps service lists files as asked only where folders are asked about. Text for a second outside reading is ready.
- 2026-12-31T08:59Z Coordinator: decided, before the second outside reading: an earlier yes to all files gives nothing to an app that names only disks.
  - It would otherwise keep the whole folder of the person, which it never asks for, with no switch to take it back.
  - The answer stays kept, and counts again if a later version of the app names a folder.
- 2026-12-31T09:01Z A yes to files now counts only where a first start asks about folders. Text for the second outside reading remade from the new tip.
- 2026-12-31T09:11Z Coordinator: the second outside reading is in and judged. Its points are being repaired, and there is no third round: the coordinator reads the repairs.
  - An earlier yes to all files already gives nothing to an app that names only disks (repaired before the reading).
- 2026-12-31T09:38Z Review points being repaired on the branch; folder, service and apps checks run, the linked-app check in a VM next.
- 2026-12-31T10:35Z Review points repaired on the branch (local). Folder, service and apps checks and the linked-app check in a VM pass; three apps tests fail on this machine with and without the change.
- 2026-12-31T10:35Z Coordinator: the last review points are repaired and I have read the change; accepted (6b2eaef10b, not pushed yet).
  - An app that names one folder is asked about that folder and gets it alone. What you set yourself for an app still wins, for each folder.
  - It goes into image 37, not 36: the desktop that shows the question by folder comes with build 86, and the two must arrive together.
  - Left: its run on GitHub on both processors, and the owner's answer about a folder that is not there.
- 2026-12-31T22:31Z priority: high
- 2027-01-01T00:40Z Image 37's full run: two checks of the apps service were red because the tests still asked its rules program in the old form, without the new field. Repaired, and running again on the built image.
- 2027-01-01T01:19Z The apps service's checks pass on image 37 with the questions in their new form (F14, 97 checks, run 53063707336).
- 2027-01-01T02:30Z On main with image 37 (02c7e56a1a).
- 2027-01-01T02:53Z Kit: the readers of the folders, and the words for them, are in the 89th desktop build (kit/joint-89). The dialog at an app's first start keeps its words for all folders until the owner has answered here.
- 2027-01-01T05:42Z Coordinator of the desktop: this part is on main in the 89th desktop build (e791e30872).
- 2027-01-01T19:28Z Flatpak audit (2027-01-01): 9 Flatport apps currently request xdg-videos/music/pictures (OBS Studio, Isocast, Shutter Encoder, Shortwave, Meld, Metrolist, Sonora, gThumb, LightCraft). Also caught a separate 0012 vs 0023 user-dirs.dirs mismatch (apps granted ~/files/Videos still get XDG_VIDEOS_DIR="$HOME/files" which is read-only tmpfs) — filed as a child OS bug task.
- 2027-01-01T23:58Z question withdrawn: asked in T2891
- 2027-01-01T23:58Z The question about the dialog's words is asked in T2891 now, with its second round of pictures, so it is taken back here. What stays here is the one choice above: an app asks for a folder that you do not have.
- 2027-01-01T23:59Z asked: What should happen when an app asks for a folder that you do not have, such as Videos? When you open an app for the first time, one window lists what it would like to use, and you switch each on or off. An app that names one folder is asked about that folder and gets that folder alone. How this window looks is asked in T2891; here it is only about one case. A new account has three folders: Documents, Downloads and Projects. About 1 in 7 of the 200 most used apps name another one: Pictures, Music, Videos or Desktop. A screen recorder, for example, wants to save its recordings in Videos. On macOS and Windows every account has these folders from the start. Say the window asks "See and change files in Videos", you leave the switch on, and there is no Videos folder yet. What then? With the switch off, the app gets no folder of yours in any of the three cases. With the first answer the window also says that the folder will be made. It is an ordinary folder: you can move your files out of it or delete it, and it is not made again by itself. (1: The folder is made at that moment, beside Documents and Downloads, and the app gets that one folder. Your recordings are there. Over time a few more folders can appear among yours, each because you allowed an app to use it.; 2: No folder is made, and the window does not mention it. The app saves in its own private storage, which Files does not show among your files. Your folders stay as they are, but what the app saved can be hard to find.; 3: The app is given all your folders. Nothing new appears, but the app can read and change everything in them.)
- 2027-01-02T07:59Z answered: option 1 (The folder is made at that moment, beside Documents and Downloads, and the app gets that one folder. Your recordings are there. Over time a few more folders can appear among yours, each because you allowed an app to use it.); To be clear: since we control apps with Flatport, we'll switch most apps to request Folder/App, and not just Folder. But yeah, let's create the requested folder after first start dialog user approval.
- 2027-01-02T08:00Z The owner's answer is recorded as D586. The system's piece is being built: a yes in the first dialog makes the folder that the app names, and the app gets that one alone. The dialog's words come with T2891, and Flatport's apps move to a folder of their own inside, as Videos/OBS, once an image can do it.
- 2027-01-02T08:01Z Which of Flatport's apps move to a folder of their own, by its coordinator's list: 34 of 179 apps name one of the person's folders.
  - To a folder of their own, once the image is out: OBS Studio, Isocast and Shortwave; Meld and Metrolist after a look at what they use the folder for. Shutter Encoder does it already.
  - They keep the whole folder: photo, music and video apps that work with files that are already there, and browsers, chat and download apps, which save into Downloads.
  - So it is fewer than "most", because most of the 34 need files that the person already has.
- 2027-01-02T08:01Z Making the folder: checked first whether the permissions service can do it. Its sandbox shows it none of the person's files, so it needs a new right; no code until the coordinator has decided.
- 2027-01-02T08:01Z blocked: The coordinator decides which file right the permissions service gets for making folders.
- 2027-01-02T08:01Z unblocked
- 2027-01-02T08:01Z Who makes the folder is settled: the program that starts the app, which runs as the person and waits for the answer anyway. No service gets a wider right for it.
- 2027-01-02T08:01Z New form from the coordinator: Flatpak makes the folder, no unit gets a wider right. Building it.
- 2027-01-02T08:01Z started
- 2027-01-02T08:27Z A folder that an app names is made after the person's yes: built on the work branch (local, not pushed). Flatpak makes it; no service gets a new right. Checked with a built Flatpak and the real permissions service; the image test row is written, not yet run.
- 2027-01-02T08:27Z The system's piece is built and read by the coordinator: the folder is made after a yes, and one that the person deletes stays deleted. One case is being repaired, an app that got a yes to all files before folders were asked about one by one. Then it goes into the image after 48, where the whole way is tested.
- 2027-01-02T08:37Z After the reading: a test that an old yes to all files makes no folder. Still local; the image row runs with a later image.
- 2027-01-02T08:37Z After the reading: a test that an old yes to all files makes no folder. Still local; the image row runs with a later image.
- 2027-01-02T08:37Z The system's piece is accepted. The case that was to be repaired cannot happen; a test now shows that an old yes to all files makes no folder. Left: a reading by two outside reviewers together with T3202, which changes the same service, and the whole way on image 49.
- 2027-01-02T09:54Z Joined with T3202 for image 49. Two readers from outside read it now.
- 2027-01-02T10:07Z the readings are done
