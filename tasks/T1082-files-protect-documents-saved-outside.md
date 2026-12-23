---
id: T1082
title: Files — Protect documents saved outside the system dialog
status: in-progress
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-23T22:25Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T659
---

## Goal

Some apps use their own Save dialog. Without access to the real Home folder they may show an empty, temporary one. A person can see a successful save and lose the document when the app closes.

In T935, gedit 51.1 lost six distinct test files on stock Flatpak on arm64. Three exits were normal, three were forced. The app made no system file request. T1071 checks the actual image separately.

Decide what people should be able to recover in Files. Keep the current permissions. OS owns the feasibility check and how to implement it.

## Choice

If an app uses its own Save dialog and has no access to your Home, what should happen to files it writes in its private home?

In a hosted test, gedit appeared to save normally. All three documents vanished on a clean exit. We still need to test the actual image in T1071.

I recommend keeping those files private to the app, with a way to retrieve them in Files before deleting the app’s data. This uses disk space and may retain files the app meant to discard.

No option grants access to your real Home.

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
