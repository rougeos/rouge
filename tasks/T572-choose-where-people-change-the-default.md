---
id: T572
title: Choose where people change the default app for a file type
status: in-progress
owner: apps coordinator
area: apps
created: 2026-12-22
updated: 2026-12-22T19:53Z
blocked: waiting for the owner's answer
waiting: the owner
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

## Done when

- [ ] Record the owner’s preferred scope and share it with Kit and the Settings design round.
- [ ] Review the proposal in T558 with Kit and OS for one-time opening, persistent choices and unavailable handlers.

## Log

- 2026-12-22T19:53Z started: Reviewed the T372 prototype and provided the Files and Settings requirements for Kit T558 as proposals. Kit and OS will review the design with Apps before implementation.
- 2026-12-22T19:53Z asked: Where should people be able to change which app opens a file type? The Settings prototype already has Web Browser, Mail and PDF Documents. I recommend keeping those shortcuts and adding a searchable list of file types so someone can change a default without first finding a sample file. In Files, Open With would apply once unless the person explicitly changes the default. For example, opening one photo in an editor would leave other photos opening in Preview. (1: Settings has common choices and a searchable list. Files can also change defaults.; 2: Settings has common choices only. Change other defaults from Files.; 3: Only Files changes defaults for local files. Settings keeps web and mail links.)
