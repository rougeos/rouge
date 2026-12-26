---
id: T1595
title: Notices: a list of everything whose license must be shown in Settings
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T08:29Z
---

## Goal

Much of what we ship asks that its notice goes with it: fonts, icons, word lists, libraries. They will be shown on a page in Settings, and nothing says today what belongs there.

The owner, 2026-12-26, answering T876: "Let's start an inventory in the repo of all the notices that will need to go in settings and that can get updated over time. Not with the actual notices, but the list to include."

So this is the list, not the texts.

## Done when

- [ ] One list in the repository names everything whose notice must be shown in Settings: what it is, its license, where its text lies, where it is used, and who keeps the line; first the framework's and the desktop's part
- [ ] The base system's part and the apps' part are in it, by their coordinators or with their word
- [ ] A check fails when a license or notice file, or a dependency, is in the repository and not on the list
- [ ] How it is kept up to date is one sentence in the working rules that cover adding a dependency; T372 (Settings) knows where the list is
