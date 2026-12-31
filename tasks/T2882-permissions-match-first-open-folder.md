---
id: T2882
title: Permissions: match first-open folder prompt and grant to the exact folder requested (e.g. Downloads)
status: in-progress
owner: t2882-folders
area: os
created: 2026-12-31
updated: 2026-12-31T07:34Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T2540
preview: canvas kit/t2882-folder-permission: App’s first dialog: folders; App’s first dialog: every folder case
---

## Goal

The first-open app permission dialog is too coarse for folder access: when a Flatpak app only requests access to the Downloads folder, the user is asked to grant wide document/folder access instead.

Owner, 2026-12-30 (M1 Air on Image 34):

I don't think the permission is precise enough on first open: when an app just wanted access to the downloads folder, I got the dialog asking if I wanted provide wide document access.

Review how Flatpak filesystem requests (such as xdg-download, xdg-documents, xdg-pictures, xdg-music, xdg-videos, home/host) map to first-open permission switches and effective Flatpak overrides in os/services/apps and Kit's first-launch dialog (T2540), so an app asking only for Downloads asks for and receives only Downloads rather than wide folder access.

## Choice

What should happen when an app asks for a folder that you do not have, such as Videos?

When you open an app for the first time, the computer shows one window that lists what the app would like to use: your files, the microphone, and so on. You switch each on or off. An app says in its package which folders it would like.

Until now an app that wanted only your Downloads folder was given all your folders. You noticed this on your laptop, and it is being changed: an app that names one folder will be asked about, and given, only that folder.

One case is open. A new account here has three folders: Documents, Downloads and Projects. You chose these three. About 1 in 7 of the 200 most used apps name another one: Pictures, Music, Videos or Desktop. A screen recorder, for example, wants to save its recordings in Videos. On macOS and Windows every account has all of these folders from the start, so the question does not come up there.

Say the window asks: “See and change files in Videos”. You leave the switch on and open the app, and there is no Videos folder yet. What then?

With 1, the window also says that the folder will be made. It is an ordinary folder: you can move your files out of it or delete it, and it stays when you remove the app. If you delete it, the app no longer gets a folder, and it is not made again by itself.

With each of the three, switching it off gives the app no folder of yours. Most apps then still work, and save in their own private storage.

1. The folder is made at that moment, beside Documents and Downloads, and the app gets that one folder. Your recordings are there. Over time a few more folders can appear among yours, each because you allowed an app to use it.
2. No folder is made, and the window does not mention it. The app saves in its own private storage, which Files does not show among your files. Your folders stay as they are, but what the app saved can be hard to find.
3. The app is given all your folders, as today. Nothing new appears, but the app can read and change everything in them.

Lean: 1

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
