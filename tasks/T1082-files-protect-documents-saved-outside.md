---
id: T1082
title: Files — Protect documents saved outside the system dialog
status: in-progress
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-24T00:11Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T659
---

## Goal

Some apps use their own Save dialog. Without access to the real Home folder they may show an empty, temporary one. A person can see a successful save and lose the document when the app closes.

In T935, gedit 51.1 lost six distinct test files on stock Flatpak on arm64. Three exits were normal, three were forced. The app made no system file request.

OS reproduced this on our arm64 test image in T1071. Two normal exits and a forced stop lost the documents saved to Home. A document saved under user/Documents in the same dialog survived.

Decide what people should be able to recover in Files. Keep the current permissions. OS owns the feasibility check and how to implement it.

## Choice

If an app uses its own Save dialog and has no access to your Home, what should happen to files it writes in its private home?

On our arm64 test image, gedit reported a successful save in Home. The file disappeared after each of two normal exits and one forced stop. Only the name remained in Recent. A file saved in user/Documents survived. The app never asked for the desktop dialog.

I recommend keeping these files private to the app and letting you retrieve them in Files before deleting its data. This costs space and may keep files that the app meant to discard. OS is measuring the cost and checking which apps can work with writes disabled.

All choices keep the same permissions on your real Home.

1. Keep the files privately and let me retrieve them in Files
2. Refuse writes to the temporary home so the app can report an error
3. Decide after the image test and a storage estimate

Lean: 1

## Done when

- [ ] Record the owner’s preference in Q529 and coordinate with OS T1071. Account for app removal in T771, retained documents and storage in Settings.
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
