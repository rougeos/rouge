---
id: T1082
title: Files — Protect documents saved outside the system dialog
status: in-progress
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-29T03:41Z
blocked: On an image with T2297, compare a normal Save and reopen in gedit with an editor that asks Files to save through the system dialog. The second case needs T659 and T1701. Compare actual file contents after relaunch.
parent: T659
---

## Goal

Some apps use their own Save dialog. Without access to the real Home folder they may show an empty, temporary one. A person can see a successful save and lose the document when the app closes.

In T935, gedit 51.1 lost six distinct test files on stock Flatpak on arm64. Three exits were normal, three were forced. The app made no system file request.

OS reproduced this on our arm64 test image in T1071. Two normal exits and a forced stop lost the documents saved to Home. A document saved under user/Documents in the same dialog survived.

Decide what people should be able to recover in Files. Keep the current permissions. OS owns the feasibility check and how to implement it.

## Choice

Some apps lose documents without a word. What should happen instead?

You asked what "keep a private home" means. That was unclear, so here it is again from the start.

What goes wrong today, seen on our test image:

- You write a text in gedit (a text editor) and press Save. It shows a folder called "Home", you save there, and it says the file is saved.
- That "Home" is not yours. An app in a sandbox is not allowed into your real one, so it gets an empty stand-in, and that stand-in is only in memory.
- You close the app. The stand-in goes away, and your document with it. KWrite and LibreOffice do the same.

Apps that use our own Save window are not touched by this: that window saves into your real folders. This is about apps that bring a Save window of their own.

The first way: the stand-in is written to the disk.

- It is one more folder in the app's own folder, beside its data, cache and tmp, for example apps/gedit/home. That is all a "private home" is.
- The document is still there the next time you open the app. You also find it in Files, in that app's folder.
- If you delete the app with its data, Files first says that there may be documents in it.
- In the trial all three apps kept their documents. GIMP also kept its settings, which it loses at every close today.

The second way: the app may not write there at all.

- It then says "Could not save the file" and keeps your text open, so you can pick another folder, such as Documents.
- GIMP no longer starts that way, and probably some other apps too.

In both, the app still sees nothing of your real files.

1. Write it to the disk, in a folder of the app's own, so the document is still there
2. Do not let the app save there: it shows an error and you pick another folder

Lean: 1

## Answer

- 2026-12-27T02:05Z option 2: Do not let the app save there: it shows an error and you pick another folder; Let's start with the more strict approach, and we'll then do more research to evaluate how many apps actually break and whether we need to relax it to the per-app home approach. Other apps that might benefit of the per-app home are all the apps that try to write to "~/.myapp" type folders. These I would rather they write within their own per-app home than in the real user's home anyway. Can you do some research on the impact of this? That might sway me to do per-app home from the start.

## Done when

- [x] Record the owner’s preference in Q529 and coordinate with OS T1071. Account for app removal in T771, retained documents and storage in Settings.
- [ ] Verify the chosen behavior against the image before claiming that these apps save reliably. Cover normal exit, relaunch and a portal-aware control.

## Log

- 2026-12-23T22:25Z started
- 2026-12-23T22:25Z asked: If an app uses its own Save dialog and has no access to your Home, what should happen to files it writes in its private home? In a hosted test, gedit appeared to save normally. All three documents vanished on a clean exit. OS is checking our image separately. I recommend keeping those files private to the app, with a way to retrieve them in Files before deleting the app’s data. This uses disk space and may retain files the app meant to discard. No option grants access to your real Home. (1: Keep the files privately and let me retrieve them in Files; 2: Refuse writes to the temporary home so the app can report an error; 3: Decide after the image test and a storage estimate)
- 2026-12-23T22:25Z reworded: If an app uses its own Save dialog and has no access to your Home, what should happen to files it writes in its private home? In a hosted test, gedit appeared to save normally. All three documents vanished on a clean exit. We still need to test the actual image in T1071. I recommend keeping those files private to the app, with a way to retrieve them in Files before deleting the app’s data. This uses disk space and may retain files the app meant to discard. No option grants access to your real Home. (1: Keep the files privately and let me retrieve them in Files; 2: Refuse writes to the temporary home so the app can report an error; 3: Decide after the image test and a storage estimate)
- 2026-12-24T00:11Z reworded the goal; it was:
  - Some apps use their own Save dialog. Without access to the real Home folder they may show an empty, temporary one. A person can see a successful save and lose the document when the app closes.
  - In T935, gedit 51.1 lost six distinct test files on stock Flatpak on arm64. Three exits were normal, three were forced. The app made no system file request. T1071 checks the actual image separately.
  - Decide what people should be able to recover in Files. Keep the current permissions. OS owns the feasibility check and how to implement it.
- 2026-12-24T00:11Z reworded: If an app uses its own Save dialog and has no access to your Home, what should happen to files it writes in its private home? On our arm64 test image, gedit reported a successful save in Home. The file disappeared after each of two normal exits and one forced stop. Only the name remained in Recent. A file saved in user/Documents survived. The app never asked for the desktop dialog. I recommend keeping these files private to the app and letting you retrieve them in Files before deleting its data. This costs space and may keep files that the app meant to discard. OS is measuring the cost and checking which apps can work with writes disabled. All choices keep the same permissions on your real Home. (1: Keep the files privately and let me retrieve them in Files; 2: Refuse writes to the temporary home so the app can report an error; 3: Decide after the image test and a storage estimate)
- 2026-12-24T00:11Z T1071 confirmed data loss on the arm64 test image from run 51387649102. The desktop chooser never saw a request. The owner question now includes the result. Waiting for the comparison of storage costs and compatibility.
- 2026-12-24T02:16Z reworded: Should each app keep a private Home on disk so you can recover documents it saves there? On our arm64 test image, gedit, KWrite and LibreOffice reported a successful save and lost the file on normal exit. The system dialog cannot help when an app uses its own. I recommend keeping a private Home. All three documents survived in the trial. All six apps started and GIMP kept its settings. Refusing writes made the three apps report errors and prevented GIMP from starting. Keeping these files uses space and can retain temporary files. Removing just the app would leave them available. Before deleting app data, Files would warn that it can include documents and let you inspect and copy them out. Neither approach gives an app more access to your own Home. (1: Keep a private Home and let me retrieve its files in Files; 2: Refuse writes even if some apps cannot start; 3: Wait for an estimate of the extra storage)
- 2026-12-24T02:16Z T1071 compared these choices with a stand-in on the arm64 image. Reinstalling gedit with data retained exposed the document again. Erasing its data also erased the document. The location helps identify documents but cannot distinguish every file an app creates.
  - The trial needed a launch workaround for LibreOffice. It did not test x86_64 or the current main image. Asked OS for any existing storage measurement.
- 2026-12-24T02:17Z reworded: Should each app keep a private Home on disk so you can recover documents it saves there? On the arm64 test image, gedit, KWrite and LibreOffice reported a successful save and lost the file on normal exit. An app using its own dialog can skip the system dialog entirely. I recommend keeping a private Home. All three documents survived in the trial. All six apps started. Refusing writes made the three apps report errors and prevented GIMP from starting. Excluding documents, GIMP saved 313 KB of settings and the other five apps left only empty folders. This was a short trial. The space used can grow over time. Removing just the app would leave those files available. Before deleting app data, Files would warn that it can include documents and let you inspect and copy them out. Neither option gives an app more access to your own Home. (1: Keep a private Home and let me retrieve its files in Files; 2: Refuse writes even if some apps cannot start)
- 2026-12-24T02:17Z OS supplied the file sizes from the same trial. GIMP retained 312,979 bytes on first launch. Five apps had no file payload beyond the test documents. Empty directory allocation and growth over time were not measured. Updated the existing question with the estimate.
- 2026-12-26T10:29Z answered: What does "keep a private home" even mean?
- 2026-12-26T10:29Z asked: Some apps lose documents without a word. What should happen instead? You asked what "keep a private home" means. That was unclear, so here it is again from the start. What goes wrong today, seen on our test image: - You write a text in gedit (a text editor) and press Save. It shows a folder called "Home", you save there, and it says the file is saved. - That "Home" is not yours. An app in a sandbox is not allowed into your real one, so it gets an empty stand-in, and that stand-in is only in memory. - You close the app. The stand-in goes away, and your document with it. KWrite and LibreOffice do the same. Apps that use our own Save window are not touched by this: that window saves into your real folders. This is about apps that bring a Save window of their own. The first way: the stand-in is written to the disk. - It is one more folder in the app's own folder, beside its data, cache and tmp, for example apps/gedit/home. That is all a "private home" is. - The document is still there the next time you open the app. You also find it in Files, in that app's folder. - If you delete the app with its data, Files first says that there may be documents in it. - In the trial all three apps kept their documents. GIMP also kept its settings, which it loses at every close today. The second way: the app may not write there at all. - It then says "Could not save the file" and keeps your text open, so you can pick another folder, such as Documents. - GIMP no longer starts that way, and probably some other apps too. In both, the app still sees nothing of your real files. (1: Write it to the disk, in a folder of the app's own, so the document is still there; 2: Do not let the app save there: it shows an error and you pick another folder)
- 2026-12-26T10:29Z The OS coordinator asked the question again in plain words, because the owner asked what it meant and the Apps coordinator is away until this afternoon. The choices are the same two, with the same recommendation.
- 2026-12-27T02:05Z answered: option 2 (Do not let the app save there: it shows an error and you pick another folder); Let's start with the more strict approach, and we'll then do more research to evaluate how many apps actually break and whether we need to relax it to the per-app home approach. Other apps that might benefit of the per-app home are all the apps that try to write to "~/.myapp" type folders. These I would rather they write within their own per-app home than in the real user's home anyway. Can you do some research on the impact of this? That might sway me to do per-app home from the start.
- 2026-12-27T02:06Z The owner chose option 2 as the starting point and requested evidence on breakage, including apps that write hidden settings folders under Home. OS and Flatpak have the request. I will distinguish an app’s declared paths from observed failures and keep real Home access unchanged.
- 2026-12-27T02:09Z D545 records refusal as the starting point. Q529 remains under study. OS T1910 compares the three approaches on hosted x86_64. T1909 checks declarations on both platforms. I sent the Apps consequences to OS for one joint report.
  - Existing app data still survives app-only removal. If a persistent Home is chosen, allow inspection and copying even after removal. Warn before erasing documents and count this storage once under the app, including retained data.
- 2026-12-27T02:09Z checked: Record the owner’s preference in Q529 and coordinate with OS T1071. Account for app removal in T771, retained documents and storage in Settings.
- 2026-12-27T02:11Z T1909 found 82 apps asking to write directly under Home to a hidden name beyond .config, .cache, .local and .var, with neither broad writes nor persistence. All four problem cases from T1071 fall outside that subset. OS T1910 is running the broader comparison and owns the joint report.
- 2026-12-27T02:11Z blocked: Waiting on OS T1910 for comparative trials and T1071 for an image check of the selected behavior. The launcher has not changed.
- 2026-12-27T02:11Z OS T1910 will compare 150 popular free apps with a separate sample of about 15 from the 82. I supplied the exact list. A failure in that targeted sample should not be counted toward the rate among popular apps.
- 2026-12-27T05:19Z In OS T1910, naming the person’s Downloads folder had the same effect under all three Home arrangements. Firefox, Chromium and Zen saved there. Brave, LibreWolf and ungoogled-chromium proposed it in Save. Waterfox asked what to do first, so its destination is unknown.
  - That result concerns the folder mapping alone. The installed image still needs the download and close check in T1958. Keep the other Home trials separate.
- 2026-12-27T05:22Z I checked the T1910 table. Of 141 comparable popular apps, five stopped with a read-only Home and all five opened with their own Home. One other app asked for a different folder. The 15 targeted apps are a separate sample. These trials cover opening apps, with limited interaction.
  - OS asked the owner in T1910. If private Homes are chosen, keep documents accessible after app-only removal and include them in the warning for removal with data.
- 2026-12-27T05:22Z blocked: Waiting on the owner’s choice in OS T1910 and an image check in T1071. D545 remains the starting point until the owner answers.
- 2026-12-27T08:57Z I checked the tenth OS merge, cea48e6ac. The launcher now tells apps with access to the person’s full user folder where Downloads is. In T1958 a file saved there survived. A browser on the test computer still needs to repeat that save and close.
  - T1138 lets LibreOffice use the extra name it needs to start. The headless test passed on Linux. Verify a window on the published image. Neither change settles how to handle writes in temporary Home.
- 2026-12-29T03:37Z unblocked
- 2026-12-29T03:37Z The owner chose a separate Home on disk for every app in T1910. D448 supersedes the earlier refusal in D545. T1071 and T2297 are complete. Checking the image evidence for exit, relaunch and an app that requests the system dialog.
- 2026-12-29T03:41Z T2297 landed in c679471ad3. I read F29 in x86_64 image run 52346729081, job 161947034730. The first launch lacked the document, Save exited normally and the next launch read the original contents. The disk and snapshot held them too. This row passed even though the job failed elsewhere.
  - The older arm64 trial in T1071 showed gedit keeping a document through reinstall with retained data. Text Editor kept a draft when the system dialog was unavailable. The successful portal comparison in T935 ran on stock Flatpak outside our image. Neither result demonstrates Save through Files on the installed desktop.
- 2026-12-29T03:41Z blocked: On an image with T2297, compare a normal Save and reopen in gedit with an editor that asks Files to save through the system dialog. The second case needs T659 and T1701. Compare actual file contents after relaunch.
