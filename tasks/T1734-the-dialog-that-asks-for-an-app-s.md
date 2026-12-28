---
id: T1734
title: The dialog that asks for an app's permissions the first time it starts: its look, then the real one
status: in-progress
owner: t1734-first-dialog
area: kit
created: 2026-12-26
updated: 2026-12-28T07:04Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T1733
preview: canvas kit/t1734-first-dialog: App's first dialog
priority: high
---

## Goal

An app asks for its permissions once: at its first start, one dialog says where the app comes from, whether there is a risk, and every permission it asks for, each with a switch (D143). An app may give a short reason for each (D204).

Later there are two more cases: an update that asks for more shows the dialog again, and an app may ask once more, alone, for one permission that was refused.

The service that holds the first start and keeps the answers is the base's (T1733). This is the drawing, first in the canvas for the owner, then the real dialog over that service.

Notifications of apps wait for it on a product image (D190, T1599).

Open and to be settled with T1733: how each permission is named in plain words, what the source line calls a risk (Q141).

## Choice

Which look for the dialog?

1. A: the warning stands with the app, before the switches
2. B: the icon at the right, the warning just above the buttons
3. Neither yet, I say what to change

Lean: 1

## Thread

- 2026-12-27T14:34Z agent, iteration 1: The dialog that opens when you start an app for the first time. It asks once, for everything the app declares.
  - Files and notifications are on when somebody has confirmed the publisher; camera, microphone and location are always off until you turn them on.
  - When nobody has confirmed who publishes the app, the dialog says so, everything starts off, and neither button is suggested.
  - A press counts only half a second after the dialog appears. Return opens the app only when you started it yourself and the publisher is confirmed.
  - Below the desktop you choose the case and the look. "Asked later" is the small question an app gets once more when it wants something you refused, here the microphone.
  - your turn: which look, or what to change (the question is in your inbox).

## Done when

- [ ] The owner has chosen the look from candidates in the canvas: the app and its source, the risk, the permissions with their switches and reasons, and the later question for one permission alone
- [ ] An app that is not made for our system, an update that asks for more, and a person who closes the dialog without an answer are drawn too
- [ ] The dialog is built over the interface of the service that keeps the answers, and seen with a real app on an image

## Log

- 2026-12-26T17:45Z The base's design for the service that keeps the answers is read (T1733).
  - What the dialog must do beyond asking: the press on its button has to count for the app that waits, or its window opens behind. So it is given the start's own token, and the desktop tells the compositor to renew that one.
  - While the dialog stands the menu bar shows no app as opening; that begins again with the answer.
  - The question about notifications alone is no dialog: it comes while the person does something else, so it is a notice of ours with two buttons, and never takes the keyboard.
  - The app's own reason stands in quotes under the app's name, apart from our sentence.
  - The design round comes after the owner's four answers on T1733, which change what it shows.
- 2026-12-26T17:49Z The base has named how a start says that it must not ask: the desktop sets it for the apps started at sign-in and for windows brought back. It goes in with the first dialog.
- 2026-12-26T19:02Z For the question by itself (from the base's coordinator, T1733): when its app is removed while it is on the screen, it is taken down, and a press on it saves nothing. Otherwise the press would answer for the next install of that app.
- 2026-12-27T10:05Z A rule from the design of an agent's own desktop (T1927, section 6): every question of the system is drawn by a piece that the compositor itself started, never by a program of its own that something else starts. The compositor then knows such a question by its connection, and holds it back when it would open over an agent's window.
- 2026-12-27T14:02Z Design round started by t1734-first-dialog on kit/t1734-first-dialog. Read the decisions and the base's draft; plan sent to kit-coordinator.
- 2026-12-27T14:03Z started
- 2026-12-27T14:15Z assigned: t1734-first-dialog
- 2026-12-27T14:20Z Design round: entry "App's first dialog" (Prototypes/App permissions) on kit/t1734-first-dialog, two looks, nine cases; pictures sent to kit-coordinator. Type check and the 252 kit and prototype Node tests pass; live behaviour not driven yet.
  - The library's Dialog lacks, for the real build: an icon (beside the title or in an identity row), a way to have no default button, and opening without taking the keyboard.
  - Also not in it: a press counting only once the dialog has been in sight.
- 2026-12-27T14:34Z After kit-coordinator's first look (kit/t1734-first-dialog, head 364a6a869): 20 pt edges, warning with a triangle and plain ink, 'Asks for no permissions' in A, failure beside the buttons, who opens the app as a switch of two, Tab kept inside.
  - Hosted job gh-52122945501 drove the entry: 0 failures (arming, Return, Escape, Don't Open, typing while it comes by itself, Tab both ways).
  - With the arming taken out, the two 'at once' checks went red (gh-52123314096, which then broke off).
- 2026-12-27T14:34Z preview: canvas kit/t1734-first-dialog: App's first dialog
- 2026-12-27T14:34Z asked: Which look for the dialog? (1: A: the warning stands with the app, before the switches; 2: B: the icon at the right, the warning just above the buttons; 3: Neither yet, I say what to change)
- 2026-12-28T07:04Z priority: high
