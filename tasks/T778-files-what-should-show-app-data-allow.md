---
id: T778
title: Files — What should Show App Data allow?
status: done
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-23T23:46Z
parent: T771
---

## Goal

Decide which parts of one app’s storage a person can browse from the Apps location (Q31). The view applies to installed apps and apps removed with data retained. It does not change what other apps can open through Files.

## Choice

In Files → Apps, what should “Show App Data” let you do?

I recommend browsing and copying out data, settings and saved state. You could recover a document without changing files an app may be using. Removal and reset would stay separate actions.

The view would start at those folders and show all their contents. The installation and permissions record, caches and temporary files would stay outside it.

1. Browse and copy out saved data, settings and state.
2. Also allow changes to those files when the app is closed.
3. Show the apps and their storage size only. Leave out browsing.

Lean: 1

## Answer

- 2026-12-23T23:42Z wrote: Yes, let's provide readonly access by default. We will have an advanced settings for admins that will make it read-write. Let's also show a confirmation warning after clicking "Show App Data".

## Done when

- [x] Record the owner’s choice in the Files spec and tell OS for Q31 and T770. Keep the app list and launching independent.

## Log

- 2026-12-23T11:55Z started
- 2026-12-23T11:55Z asked: In Files → Apps, what should “Show App Data” let you do? I recommend browsing and copying out data, settings and saved state. You could recover a document without changing files an app may be using. Removal and reset would stay separate actions. The view would start at those folders and show all their contents. The installation and permissions record, caches and temporary files would stay outside it. (1: Browse and copy out saved data, settings and state.; 2: Also allow changes to those files when the app is closed.; 3: Show the apps and their storage size only. Leave out browsing.)
- 2026-12-23T23:42Z answered: Yes, let's provide readonly access by default. We will have an advanced settings for admins that will make it read-write. Let's also show a confirmation warning after clicking "Show App Data".
- 2026-12-23T23:43Z The owner, 2026-12-23, answering T778 — “Yes, let's provide readonly access by default. We will have an advanced settings for admins that will make it read-write. Let's also show a confirmation warning after clicking "Show App Data".”
- 2026-12-23T23:45Z Recorded D525 in the Files and Settings specs. OS and Kit were notified. OS confirmed Files can make its own view read-only without changing permissions or the limits on file dialogs. The setting’s scope is in T1115. T771 is preparing the warning for review.
- 2026-12-23T23:45Z checked: Record the owner’s choice in the Files spec and tell OS for Q31 and T770. Keep the app list and launching independent.
- 2026-12-23T23:46Z done

## Result

D525 records the warning and read-only default, plus an advanced option for administrators. OS and Kit received the decision. T771 covers the preview. T1115 asks about scope and duration. No permission changed.
