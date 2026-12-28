---
id: T1734
title: The dialog that asks for an app's permissions the first time it starts: its look, then the real one
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-28T15:12Z
blocked: Waits for the base: the service that keeps the answers has to be in the image. The question is on main, switched off. After that: seen with a real app on an image, and answered through assistive technology.
parent: T1733
preview: canvas kit/t1734-first-dialog: App's first dialog
---

## Goal

An app asks for its permissions once: at its first start, one dialog says where the app comes from, whether there is a risk, and every permission it asks for, each with a switch (D143). An app may give a short reason for each (D204).

Later there are two more cases: an update that asks for more shows the dialog again, and an app may ask once more, alone, for one permission that was refused.

The service that holds the first start and keeps the answers is the base's (T1733). This is the drawing, first in the canvas for the owner, then the real dialog over that service.

Notifications of apps wait for it on a product image (D190, T1599).

Open and to be settled with T1733: how each permission is named in plain words, what the source line calls a risk (Q141).

## Choice

Which look should the first-start dialog have?

Changed since you looked: the files row now names Documents, Downloads and other folders, and says it does not give what other apps keep for themselves. The app's reason is now only in quotation marks.

1. A: the warning stands with the app, before the switches
2. B: the icon at the right, the warning just above the buttons
3. Neither yet, I say what to change

Lean: 1

## Answer

- 2026-12-28T08:42Z wrote: I gave feedback.

## Thread

- 2026-12-27T14:34Z agent, iteration 1: The dialog that opens when you start an app for the first time. It asks once, for everything the app declares.
  - Files and notifications are on when somebody has confirmed the publisher; camera, microphone and location are always off until you turn them on.
  - When nobody has confirmed who publishes the app, the dialog says so, everything starts off, and neither button is suggested.
  - A press counts only half a second after the dialog appears. Return opens the app only when you started it yourself and the publisher is confirmed.
  - Below the desktop you choose the case and the look. "Asked later" is the small question an app gets once more when it wants something you refused, here the microphone.
  - your turn: which look, or what to change (the question is in your inbox).
- 2026-12-28T07:58Z owner: Looking good overall. "The app says" is a little heavy. Let's make sure we have a single control shared by dock/store/etc to show app icons so they have the same look everywhere.
  - See and change "all your files". Does that include other app files? It's a little vague.
- 2026-12-28T07:58Z agent, state: seen
- 2026-12-28T07:59Z agent, iteration 2: Words changed, in both looks:
  - The files row now says "See and change your Documents, Downloads and other folders", with "Not what other apps keep for themselves" under it. That answers your question: a yes gives your own folders, including a document you saved there from another app. It does not give other apps' settings and data, the system's settings, or external drives.
  - "The app says" is gone: the app's reason is only in quotation marks under its row.
  - App icons: the library already has one control for them (AppIcon), which the launcher and notices use and the real dialog will use; the coloured tiles here only stand in for made-up apps. Making store and dock look the same through it goes to the coordinator as its own task.
  - I have not looked at it on a screen. Waiting for: these words, and which look (A or B), or what else to change.
- 2026-12-28T08:42Z owner: - That's too big of an item for the files. We need to keep the single line look.
  - The quote works.
  - A look.
- 2026-12-28T08:42Z agent, state: seen
- 2026-12-28T08:46Z agent, iteration 3: The files row is one line again: "See and change files in your folders".
  - Your quote stays under its row, with nothing else.
  - I now build A. Nothing to answer.
- 2026-12-28T08:47Z owner: Ok. Good. Ship it.
- 2026-12-28T08:47Z agent, state: seen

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
- 2026-12-28T07:16Z The look is still with the owner. What is the same in every look is built meanwhile: the calls to the base's service, the piece of the shell that draws a question, and the rules for a press. It stays switched off with the base's half.
- 2026-12-28T07:28Z Building what every look shares, on kit/t1734-questions: the client, the compositor's words, the start-without-questions setting, then the piece (plan accepted by kit-coordinator).
- 2026-12-28T07:31Z The client of the base's questions service is committed on kit/t1734-questions, with a stand-in and examples; 386 Node tests of the system package pass.
- 2026-12-28T07:59Z answered: option 3 (Neither yet, I say what to change); I gave feedback.
- 2026-12-28T07:59Z Owner, in the thread (07:58Z): "Looking good overall. \"The app says\" is a little heavy. Let's make sure we have a single control shared by dock/store/etc to show app icons so they have the same look everywhere. See and change \"all your files\". Does that include other app files? It's a little vague."
- 2026-12-28T08:01Z What every look shares is on kit/t1734-questions (bd850178b): the client, the compositor's words (its step green on a hosted run, 503 unit tests, 7 faults seen red), starts nobody pressed for tell flatpak run not to ask, and the desktop's part with a plain card, off where the image's ceiling asks nothing (18 Node tests). Its behaviour check under the compositor is running now; not yet passed.
- 2026-12-28T08:10Z asked: Which look should the first-start dialog have? Changed since you looked: the files row now names Documents, Downloads and other folders, and says it does not give what other apps keep for themselves. The app's reason is now only in quotation marks. (1: A: the warning stands with the app, before the switches; 2: B: the icon at the right, the warning just above the buttons; 3: Neither yet, I say what to change)
- 2026-12-28T08:42Z answered: I gave feedback.
- 2026-12-28T08:45Z Owner, in the thread (2026-12-28T08:42Z), the look is settled:
  - "- That's too big of an item for the files. We need to keep the single line look."
  - "The quote works."
  - "A look."
- 2026-12-28T08:47Z priority: cleared
- 2026-12-28T08:47Z Owner, in the thread (2026-12-28T08:47Z), on iteration 3:
  - "Ok. Good. Ship it."
  - The design is settled. The real card goes to that look on kit/t1734-questions, then checks, workflow run, hand-in.
- 2026-12-28T08:48Z Look A is on kit/t1734-questions (5dd5bff1a); hosted check with put-back faults running (gh-52259915015).
  - The design branch is at 5cbf445e6 (iteration 3).
- 2026-12-28T09:06Z Look A on kit/t1734-questions passed the hosted check, gh-52259915015: 16 behavior checks, and nine faults put back each turned its line red. The card and the notice were looked at under our compositor.
  - The arm64 runs on 58964eede had passed: kit (x86_64 was still running) and desktop 8 of 8.
  - Main merged; full run on the new head started.
- 2026-12-28T09:26Z Full run on a250197e9 passed: kit run 52262640203, every job that counts (x86_64 build still running, it does not decide); desktop run 52262640189, arm64 8 of 8 parts, x86_64 not run.
  - Ready for the coordinator's reading and the two outside readers.
- 2026-12-28T09:27Z The whole runs of a250197e9 are green (kit on arm64, desktop on arm64). Both outside readings received and judged; the repairs come before it lands.
- 2026-12-28T09:28Z Both readings received, judged.
- 2026-12-28T10:04Z Both readings judged; repairs under way on the work branch, hosted runs going.
- 2026-12-28T11:44Z Repairs in place on the work branch with main merged; the last compositor run is going. Full runs next.
- 2026-12-28T12:46Z Full kit and desktop runs passed on c12b41ae3, x86_64 and macOS included. Handed to kit-coordinator to read and land.
- 2026-12-28T12:46Z Branch kit/t1734-questions, head c12b41ae3, pushed; full kit and desktop runs passed on it.
  - Left: the coordinator reads and lands it.
- 2026-12-28T12:47Z Handed in: kit/t1734-questions c12b41ae3, kit 52291140997 and desktop 52291145114 green on every type.
  - It may land: the question stays switched off until the base's half is on
  - Before it is switched on: an answer given through assistive technology must count. Today only the pointer and the keyboard do
- 2026-12-28T13:00Z The compositor's and the program's halves (questions.rs, activation.rs, questionFlow.ts) are read by the coordinator at c12b41ae3: nothing to change. It joins the 58th build, switched off.
- 2026-12-28T13:31Z On main with the 58th build (658bf0896), switched off until the base's service that keeps the answers is in the image.
  - What is left: seeing it with a real app on an image, and answering it through assistive technology.
- 2026-12-28T15:11Z assigned: kit-coordinator
- 2026-12-28T15:11Z blocked: Waits for the base: the service that keeps the answers has to be in the image. The question is on main, switched off. After that: seen with a real app on an image, and answered through assistive technology.
- 2026-12-28T15:12Z The base's service is in the development image since its fifteenth landing, so the two tasks waited for each other. The switch is two lines of the base's own file.
  - Agreed with the base's coordinator: switched on in the development image once an app's first start was tried on a virtual machine, with yes, no, a second start, and the desktop's program ended meanwhile.
  - A press through a screen reader does not count yet: T2414, before an image for people.
