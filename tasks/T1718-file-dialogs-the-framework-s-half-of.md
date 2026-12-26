---
id: T1718
title: File dialogs: the framework's half of folders and of reading only
status: in-progress
owner: t378-toolkit-look
area: kit
created: 2026-12-26
updated: 2026-12-26T16:04Z
blocked: the apps coordinator's answer to two questions on the interface (message #11532); the code then starts from main, once the twenty-ninth build has landed
parent: T935
---

## Goal

The service that answers other apps' file dialogs can give a folder, and can let the person choose between reading only and saving (T935). The framework cannot say either yet, so no app can draw it.

This is the framework's half: what Files is asked, and what it may answer. Drawing it in Files is T659.

It comes before an image offers the dialogs: today the framework refuses a request that holds a word it does not know, so every Open of an app in a sandbox would fail.

## Done when

- [x] The page section: what a request and an answer carry in @rouge-kit/apps for folders and for access, agreed with the apps coordinator before code
- [ ] A request for folders and one with the choice reach the app that serves dialogs, and its answer goes back whole; an app that does not know the choice answers as the request asked
- [ ] Checked with the real service, both halves from one tree, and with an app built before the change
- [ ] The example dialog shows the choice and picks a folder, looked at in light and dark

## Log

- 2026-12-26T15:58Z started
- 2026-12-26T16:01Z The interface is written as a proposal, before any code: section 13 of desktop/portal/docs/file-dialogs.md, on kit/t1718-dialog-access.
  - A request can hold access (what the choice begins with; where it is there it may be changed), and a chosen answer holds what the person left it at. Files says in serves whether it draws the choice.
  - Folders are in the interface already. New: pinChoice refuses a folder that no app is given while the dialog is still open.
  - A key that the framework does not know is passed over with one log line; a kind or a value of picks is refused.
  - Sent to the apps and the kit coordinator, with two questions for Apps.
- 2026-12-26T16:01Z blocked: The apps and the kit coordinator's word on the interface, before any code
- 2026-12-26T16:02Z The kit coordinator agrees with the interface. The page now has the rule for new words as a rule, and says that Files shows nothing about reading only where a request has no choice.
  - Open: the two questions to the apps coordinator.
- 2026-12-26T16:02Z blocked: the apps coordinator's answer to two questions on the interface (message #11532); the code then starts from main, once the twenty-ninth build has landed
- 2026-12-26T16:04Z started
- 2026-12-26T16:04Z The apps coordinator agrees too: Files asks the disk itself whether a selected item can be written, for what it draws only; a refusal by pinChoice after the press on Open is enough; no choice in the request means no sentence.
  - Writing the code now on my branch. Checks run once the twenty-ninth build is on main and merged in.
- 2026-12-26T16:04Z checked: The page section: what a request and an answer carry in @rouge-kit/apps for folders and for access, agreed with the apps coordinator before code
