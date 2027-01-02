---
id: T3097
title: Dialogs: review all dialogs with Cancel as primary action and fix destructive dialog pattern
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T21:48Z
---

## Goal

Review every dialog across kit/ and apps/ where 'Cancel' is styled or treated as the primary action, and update Dialog's destructive-dialog button pattern so 'Cancel' is never the primary action button.

Owner (2027-01-01): "Also, I see we still have dialogs where the primary action is 'Cancel', I don't think that's a good pattern and we should review all of them."

Root cause spotted in kit/packages/components/src/dialog.tsx (lines 375–376):
- Whenever a Dialog sets isDestructive (without hasNoDefaultButton), Dialog currently marks the Cancel button isDefault={true}, which makes Cancel render/behave as the primary action while demoting the confirm button to variant='base'.

Scope:
- Inventory every dialog across kit/ (shell, lock, etc.) and apps/ (Files, Settings, Software, Task Manager, Terminal, Notes, Cosmos, etc.) that currently sets Cancel as primary/default — both via Dialog's isDestructive prop and any custom button rows.
- Propose and preview the updated destructive-dialog button pattern with the owner (e.g. Cancel always stays a base/secondary button; destructive action uses a red/danger button or explicit non-primary emphasis, and clarify Return-key behavior — e.g. Return does not trigger destructive confirm, or requires explicit click/selection without making Cancel look like the bright primary CTA).
- Update Dialog (kit/packages/components/src/dialog.tsx), kit/design/components.md, kit/docs/component-style.md, and kit/docs/review-checklist.md, and add a deterministic check (connecting to T2928) ensuring Cancel is never styled as primary in any dialog.

## Done when

- [ ] Full audit of all dialogs across kit/ and apps/ where Cancel is primary/default is completed and shared with the owner alongside a clear design recommendation/preview for destructive dialogs
- [ ] Dialog (dialog.tsx) and every affected dialog in kit/ and apps/ updated per the owner's decision so Cancel is never the primary button
- [x] Deterministic check and updated guidelines (component-style.md / review-checklist.md) added to prevent any future dialog from making Cancel primary

## Log

- 2027-01-01T19:19Z started
- 2027-01-01T19:19Z The question to the owner is T2938, asked since yesterday and made shorter today; it is not asked a second time here.
  - Settled by the owner's word: Cancel is highlighted nowhere. That part is built now. Until the answer, a dialog marked destructive highlights no button at all, and Return does nothing there: the careful one of the two forms.
  - Places found in a first look (the library's Dialog with isDestructive): Software, Files' dialog for saving, Settings (Bluetooth, developer mode, unlinking an app, learned words), Task Manager, Terminal's paste warning, Setup's recovery key, the desktop's questions (eject, a program that hangs), the template and a canvas example. Buttons set by hand are gone through too
- 2027-01-01T19:20Z Inventory of every dialog done and sent to the coordinator with a proposed prop: a dialog says whether its loss was chosen by name or only warned of. Checks first.
- 2027-01-01T19:20Z Every dialog of the library, the apps and the desktop is listed and has its kind; the coordinator has decided the unsure ones.
  - Chosen by name, the main button highlighted: remove an app, unlink an app, forget learned words, Force Quit in Task Manager, turn developer mode off
  - A warning, no button highlighted until the owner's answer (T2938): replace a file, close an app to update it, paste many lines, a program that hangs, turn Bluetooth off with the keyboard on it, eject a disk in use, go back in Setup when that ends the recovery key
  - Nothing is lost, unchanged: all others. Drawn by hand: no Cancel is highlighted there, but for one example in the canvas
  - A button with words has no red look today. It gets one, and the owner sees it in the pictures
- 2027-01-01T19:29Z Library, callers, guidelines and the check are built on the branch (commit cbc8c017e plus documents); type check and package tests pass. Waiting for the macOS module to take the canvas stills.
- 2027-01-01T19:41Z The coordinator looked at the pictures in light and dark: right as intended. Hosted checks go on
- 2027-01-01T19:42Z Stills looked at by the coordinator. The full kit run with both processors is started on the branch (run 53189512333); no kit run had built these sources, so the part-only hosted jobs were stopped.
- 2027-01-01T20:14Z Read by the coordinator at 6da9224f4a and joined into desktop 94. The two reds of its own run are mended: a line missing in a list of checks, and a picture 4 points taller than stated. The whole runs of 94 go on both processors
- 2027-01-01T20:23Z First full run read (53189512333, arm64): two faults of this work fixed (the canvas entry's height, one more Tab in the stuck check). The branch is joined for desktop 94, whose whole run is 53193442232. The stuck check alone runs on both processors at b0e0d02977.
- 2027-01-01T20:51Z The stuck check passes alone on both processors at b0e0d02977 (16 of 16 each, runs 53195997462 and 53196018386). A search of the other checks found none that goes through one of these dialogs by Return or by a count of Tabs. Left: the owner's answer to T2938, after which the canvas entry's third picture goes.
- 2027-01-01T20:51Z checked: Deterministic check and updated guidelines (component-style.md / review-checklist.md) added to prevent any future dialog from making Cancel primary
- 2027-01-01T20:52Z The repaired check of the message on an app that does not answer is green alone on both processors, 16 of 16 (53195997462, 53196018386), and is in desktop 94.
  - A change the owner should know: in that message, Return used to mean Wait. Now Return does nothing there and Escape waits, as in every dialog that warns of a loss. The owner had approved the message as it was. It follows T2938's answer
- 2027-01-01T21:48Z On main with desktop 94 (8bb87493d5), green on both processors. Open until it has been seen on image 44
