---
id: T572
title: Choose where people change the default app for a file type
status: done
owner: apps coordinator
area: apps
created: 2026-12-22
updated: 2026-12-23T06:18Z
parent: T117
---

## Goal

Agree on where people change which app opens a file. Kit is preparing the launch design in T558. The Settings design in T372 currently shows browser, mail and PDF choices.

In Files, choosing an app once should leave the default alone. A separate action could change it for every file of that type. The scope of Settings is open.

This task covers the design choice. Files folder requests and Kit’s launch checks can proceed independently.

## Choice

Where should people be able to change which app opens a file type?

The Settings prototype already has Web Browser, Mail and PDF Documents. I recommend keeping those shortcuts and adding a searchable list of file types so someone can change a default without first finding a sample file.

In Files, Open With would apply once unless the person explicitly changes the default. For example, opening one photo in an editor would leave other photos opening in Preview.

1. Settings has common choices and a searchable list. Files can also change defaults.
2. Settings has common choices only. Change other defaults from Files.
3. Only Files changes defaults for local files. Settings keeps web and mail links.

Lean: 1

## Answer

- 2026-12-23T06:16Z option 1: Settings has common choices and a searchable list. Files can also change defaults.; We will need to make sure that settings can be deeplinked by apps that want to invite the user to change a default app.

## Done when

- [x] Record the owner’s preferred scope and share it with Kit and the Settings design round.
- [x] Review the proposal in T558 with Kit and OS for one-time opening, persistent choices and unavailable handlers.

## Log

- 2026-12-22T19:53Z started: Reviewed the T372 prototype and provided the Files and Settings requirements for Kit T558 as proposals. Kit and OS will review the design with Apps before implementation.
- 2026-12-22T19:53Z asked: Where should people be able to change which app opens a file type? The Settings prototype already has Web Browser, Mail and PDF Documents. I recommend keeping those shortcuts and adding a searchable list of file types so someone can change a default without first finding a sample file. In Files, Open With would apply once unless the person explicitly changes the default. For example, opening one photo in an editor would leave other photos opening in Preview. (1: Settings has common choices and a searchable list. Files can also change defaults.; 2: Settings has common choices only. Change other defaults from Files.; 3: Only Files changes defaults for local files. Settings keeps web and mail links.)
- 2026-12-22T19:56Z Reviewed the T558 draft at b71a08f7 with the Files and Settings cases. Asked Kit and OS to distinguish delivery from confirmed opening, specify stale and inferred defaults, and verify reset and failure handling across both apps.
  - The scope of Settings is still open. The separate confirmation question belongs with Kit. This review leaves the owner’s choice and the launch checks independent.
- 2026-12-22T19:56Z OS agreed on the stale default and fallback cases. Its reading is that a saved choice can survive removal and return after reinstall. Reset might also clear additions and removals for the same type.
  - Asked Kit to verify both cases in an isolated account on the image and to keep unrelated types unchanged. This is design review. Runtime behavior is unverified.
- 2026-12-22T19:56Z checked: Review the proposal in T558 with Kit and OS for one-time opening, persistent choices and unavailable handlers.
- 2026-12-22T19:57Z Kit accepted all four review points for the next draft and owns the separate question about first-use confirmation. Files can reverse a default even if the owner chooses a narrower Settings scope.
- 2026-12-22T19:58Z OS tested the platform tool in a disposable account folder. Setting a default wrote both a default and an association. An unknown app was refused. Removing the selected app left both lines in place.
  - The installed command cannot reset a single type. Proposed offering a different app without a reset label until a real reset is supported. The fallback with another installed candidate awaits the image with the desktop entry cache.
- 2026-12-22T20:01Z Kit confirmed that the first version will offer another app and omit reset. Kit is tracking a real return to the system choice separately. The owner’s question about where to change defaults remains open.
- 2026-12-22T20:16Z Reviewed the second Kit draft at 8d5f3a7f. One-time choices preserve the default and failed or cancelled requests leave the Files selection alone. The installed app must declare the type.
  - Asked Kit to make a missing saved choice take precedence over automatic fallback, distinguish link schemes from local types and keep the placement of PDF choices open. OS observed the saved entry after removal. Actual fallback and reinstall are still untested.
- 2026-12-22T20:19Z The third draft aa17e74d includes the missing-default case, separate scheme checks and all three Settings options. Kit accepted the design. Restoring a system default is tracked separately in T575.
  - Kit chose no additional first-use confirmation when a person opens a file from Files. Sandboxed requests still follow the portal. The placement of controls remains the owner’s choice. No default-app implementation yet.
- 2026-12-23T06:06Z OS checked fallback on the image in T576. The saved choice survives removal, but GIO silently picks another app. Its registered list can include apps that never declared the type.
  - Use the Kit chooser and the declared types for Files and Settings. Kit is also planning the missing portal backend for sandboxed apps.
- 2026-12-23T06:16Z answered: option 1 (Settings has common choices and a searchable list. Files can also change defaults.); We will need to make sure that settings can be deeplinked by apps that want to invite the user to change a default app.
- 2026-12-23T06:17Z The owner chose option 1 on 2026-12-23 UTC.
  - “Settings has common choices and a searchable list. Files can also change defaults.”
  - “We will need to make sure that settings can be deeplinked by apps that want to invite the user to change a default app.”
- 2026-12-23T06:17Z Shared the owner’s answer with Kit, OS and the Settings design agent. T644 covers the Files actions, T645 the Settings page and T646 the invitation contract.
- 2026-12-23T06:17Z checked: Record the owner’s preferred scope and share it with Kit and the Settings design round.
- 2026-12-23T06:18Z done

## Result

D506 records the owner’s choice on main at b40d8a857. Settings gets shortcuts, a searchable list and direct links to an individual choice. Files can also change a default.

Kit, OS and the Settings design agent received the requirements. T644, T645 and T646 track delivery.
