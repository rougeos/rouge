---
id: D24
title: Apps reach their own folder and the user's files, not other apps or settings
status: decided
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D143]
specs:
  - specs/03-app-model.md
  - specs/04-state-model.md
---

# D24: Apps reach their own folder and the user's files, not other apps or settings

An app can reach its own folder and the user's files. It cannot reach other apps' folders or the user's settings.

**Status:** decided on 2026-12-10 by the owner. Whether "the user's files" means all of them or only files the user picks was settled by [D26](D026-apps-read-write-user-files.md).

## Context

The founding brief wants app files kept "close to how it works in iOS": one folder per app, removed with the app. Right after setting the rule for agents ([D23](D023-agent-access.md)), the owner said: "Same for apps: they can access their own folder and user files, but not other apps nor settings."

Flatpak apps ([D21](D021-flatpak.md)) can declare static permissions such as access to the whole home folder; 14% of Flathub apps ask for it.

## Options considered

None were recorded beyond the rule itself. The finer question of all files or picked files was open as Q45.

## Why

No reason was recorded beyond the statement, which applies the agents' rule to apps.

## Costs and accepted consequences

- A global Flatpak override, generated from the OS image, denies every app the home folder and the host and grants the user's files instead. Apps that assume wider access may break; this is to be measured.
- An app's manifest can still name a specific path in another app's folder or in the settings; the store negates such paths per app at install. Apps that ask to run commands on the host are refused by store policy (Q15).
- Inside its sandbox, an app sees its home folder as containing only the user's files and its own data folder.

## Supersedes and superseded by

Nothing. Confirmed and made precise by [D26](D026-apps-read-write-user-files.md).

## Where the detail lives

- [03-app-model.md](../specs/03-app-model.md) section 5 (access rules).
- [04-state-model.md](../specs/04-state-model.md) section 9.1.
