---
id: T1071
title: Check whether an app using its own Save dialog can lose a document on exit
status: done
owner: T807's agent
area: os
created: 2026-12-23
updated: 2026-12-28T19:17Z
parent: T277
---

## Goal

The hosted arm64 trial in T935 found that gedit saves to a temporary home even when the desktop offers a file chooser. It never asked the portal. The file disappeared when the test ended the app. The trial used Flatpak 1.18.6 and a forced stop. It did not cover the OS image or a normal exit.

Check on the image with the actual permission rules. Files cannot catch a Save that never reaches the desktop. Keep access to the real home unchanged. Use only generated documents in a disposable test account.

## Done when

- [x] Save unique contents in an app using its own dialog and a portal-aware control. Distinguish a failed Save from apparent success. Check the bytes after normal exit and relaunch separately from a forced stop.
- [x] If a successful Save vanishes, identify a way to avoid silent loss without giving access to the account home. Take any new storage or permissions decision to the owner. Tell Apps and Kit what the Store and Files can promise.

## Log

- 2026-12-23T21:56Z Kit pointed to the hosted scripts at 74f97dfc1 on kit/t935-flatpak-trial, under kit/tests/trial-t935. Use trial.sh and drive.py as references only. The branch is not for landing.
  - The scripts used sway and stock Flatpak, forced every stop and reused one filename. For the image, check normal exit first, with distinct names and contents per editor. Confirm after relaunch.
- 2026-12-23T21:58Z Delivery check at 21:58 UTC found the OS board listener had exited at 17:34 UTC. The OS mailbox had 55 pending messages, including the T1071 handoff. Asked Kit and the Store service agent about coverage.
  - The hosted result is a warning. Normal exit and the installed image remain unverified.
- 2026-12-23T21:59Z At 21:59 UTC the T807 agent confirmed both OS listeners were down and relayed the T1071 request directly to the OS session through its own reporting channel. No acknowledgment from the coordinator yet.
- 2026-12-23T21:59Z Kit also reached the OS session directly. Asked the hosted trial team to check normal exit and relaunch independently under T935. The result on the installed image still belongs here.
- 2026-12-23T22:22Z Kit repeated the hosted trial on arm64 in gh-51450850037. All three normal exits and three forced stops lost the generated documents. A normal close returned code 0 with no warning. The name remained in Recent, but reopening the editor could not find the saved bytes.
  - The private app folder retained the control file in every case. An editor using the portal saved to Documents with the chooser available. gedit 51.1 requested no chooser in any of the six cases.
  - See T935 and desktop/portal/docs/file-dialogs.md at a5aba1086. Stock Flatpak 1.18.6 was used. Check the patched image independently before any platform decision.
- 2026-12-23T22:23Z The Store service agent relayed the normal exit results and image request directly to the OS session at 22:22 UTC. The OS coordinator has not acknowledged either relay. The hosted result does not cover the patched image.
- 2026-12-23T22:25Z T1082 asks about the user experience if this occurs on the image. Continue the comparison while the question is open. No change to storage or access is approved.
- 2026-12-23T23:27Z started: Taken up on the OS coordinator's word. The question: on our image, with our Flatpak and its permission rules, does a document that gedit saves in its own dialog outlive the app? Normal exit first, then a new start; the forced stop after that, apart. A control file in the app's own folder, and an app that asks for the desktop's file dialog.
- 2026-12-24T00:06Z Tried on our image (aarch64 TEST image of run 51387649102, in a VM, our own desktop): the file is lost, also after a normal exit.
  - gedit 51.1's own Save dialog opens on "Home". A file saved there goes to the sandbox's home, which is in memory. gedit's title then shows it as saved.
  - Two normal exits (code 0, no question, no warning) and one forced stop: the bytes are nowhere on the machine's disks, and a new start does not find them. Only the name stays, in the list of recent files.
  - Saved in user/Documents through the same dialog, the file was on the disk and stayed. Every app may use that folder on our image.
  - gedit never asked for the desktop's file dialog.
  - Left: the control file again, an app that does ask, main's newest image, and the half page for the owner.
- 2026-12-24T00:39Z The three choices are being tried by hand in the VM, with seven common apps (three text editors, an office suite, a code editor, an image editor, a video player).
  - With the top of the home read-only, gedit says "Could not save the file", keeps the text in its window, and asks before it closes.
  - With Flatpak's own kept home (persistent=.) the file is there after an exit and a new start, in the dialog too. It lies in the app's data folder, among the app's own files.
  - Found on the way: LibreOffice does not start on our image, and says nothing. Our rules refuse it a name on the session bus that it asks for, and it ends. Without the need for that name it opens.
- 2026-12-24T00:40Z LibreOffice, which does not start on our image for another reason, has a task of its own (T1138).
- 2026-12-24T01:59Z The home's top level read-only, tried with a real save in five apps (same image, in a VM):
  - gedit, KWrite, LibreOffice and VSCodium each say that the file could not be saved, and keep the text in the window. Text Editor opens no dialog, as today, and keeps the text as a draft.
  - Removing gedit and installing it again: a file kept in the app's folder is still there, and the app shows it again. Removing it with its data takes the file too.
  - GTK_USE_PORTAL=1 changes nothing for gedit: its own dialog opens, and the file is lost.
  - Left: GIMP with its settings in its own folder, the kept home for KWrite, LibreOffice and VSCodium, and the half page.
- 2026-12-24T02:04Z Correction to the entry before: VSCodium's error is not about the home. Its dialog opens in its own program folder, which is read-only, so it shows that error today as well. With the home's top level read-only, three apps say that the save failed and keep the text: gedit, KWrite and LibreOffice.
  - GIMP keeps its settings in the home by a permission it asks for (its own folder under the person's settings). So they are lost at every exit today, and with the home refused GIMP does not start.
  - 204 of Flathub's 4,224 apps ask to write in such a folder without asking for the whole home. How many of them would fail is not known.
  - The half page is written; the choice it leans on (a folder of the app's own as its home) is being tried with five more apps first.
- 2026-12-24T02:12Z The half page is ready for the coordinator (untracked: build/t1071/page.md). What the trials showed, on the arm64 test image of run 51387649102 in a VM:
  - Kept, in a folder of the app's own that it sees as its home: documents of gedit, KWrite and LibreOffice stay on the disk. Six apps start with it, and GIMP keeps its settings, which it loses today.
  - Refused: those three say that the save failed and keep the text. GIMP does not start.
  - Led to Documents: nothing that was set moves where the dialog opens. The user folders can be put in the side list of gedit's dialog.
  - Lean: keep them, in a folder of their own, so that Files can show them and name them before an app's data is erased.
  - Not tried: x86_64, an image of today's main, removing an app other than gedit, Firefox and VLC. The VM is shut down.
- 2026-12-24T02:15Z The half page is read by the coordinator. Lean: keep what an app saves in its own Home, in a folder of its own beside data, cache and tmp.
  - It keeps the documents of all three apps, repairs GIMP's lost settings, and gives no app more of the person's files.
  - Sent to the apps coordinator for the owner's question in T1082. Nothing is built before the owner's answer.
- 2026-12-24T02:15Z checked: Save unique contents in an app using its own dialog and a portal-aware control. Distinguish a failed Save from apparent success. Check the bytes after normal exit and relaunch separately from a forced stop.
- 2026-12-24T02:16Z How much disk the kept home takes, asked by the apps coordinator for the owner's question. From the trial's outputs, the documents I made left out:
  - GIMP 312,979 bytes after its first start, all of it its settings. gedit, Text Editor, KWrite, LibreOffice and VSCodium 0 bytes: only empty folders.
  - These are the files' sizes added up, after a short start with nothing done in the app. How the folder grows with use was not measured.
- 2026-12-24T03:56Z blocked: the owner's answer in T1082: whether the documents that an app saves in its own Home are kept, in a folder of their own
- 2026-12-27T02:08Z The owner chose to refuse for now, and asked for numbers first (T1082). They are measured in T1910. Nothing is built in the image until the owner has seen them.
- 2026-12-27T05:22Z blocked: The owner's answer in T1910: a Home of its own for every app, or refusing. What was measured is there.
- 2026-12-28T05:49Z blocked: T2297, which builds the owner's choice (D448): every app has a Home of its own on the disk, so what an app saves there stays. This closes with it.
- 2026-12-28T05:49Z Answered in T1910: a Home of its own for every app. Apps know it, and what the Store and Files say about it is in T771 and T802.
- 2026-12-28T19:17Z checked: If a successful Save vanishes, identify a way to avoid silent loss without giving access to the account home. Take any new storage or permissions decision to the owner. Tell Apps and Kit what the Store and Files can promise.
- 2026-12-28T19:17Z Answered by the owner's choice (D448) and on main since tonight (T2297, c679471ad): every app has a Home of its own that is kept, so what an app saves there with its own dialog is there after a restart of the app. Apps and Kit were told.
- 2026-12-28T19:17Z done

## Result

What an app saves in its own Home stays (T2297, D448), shown on an image. Apps know what the Store and Files can promise (T771, T802).
