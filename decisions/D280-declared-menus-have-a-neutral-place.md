---
id: D280
title: A package declares its app's menus in a file under a neutral name
status: decided
date: 2026-12-29
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D276]
specs: []
---

# D280: A package declares its app's menus in a file under a neutral name

An app that shows no menus of its own in the menu bar can have them declared by its package, in one file: `/app/share/desktop-menus/menus.json`. The folder is named after what it holds, not after our system or a store.

**Status:** decided by the owner on 2026-12-29 (task T2543).

## Context

Some apps, Chrome among them, give no menus to the desktop. A small file in their package can name the menus, and the desktop then draws them and presses the app's own shortcuts. The first draft kept that file in a folder with our system's working name. The system's final name is not settled, and the packages are kept in a public place that is meant to stay free of brands.

## The options

- **A neutral folder** (chosen): packages can carry the file today, and other desktops could read it too. It carries no brand of ours.
- **A folder named after the store:** also possible today. Packages from elsewhere would have to use the store's name.
- **Waiting for the system's final name:** the folder would match the system, but no package could carry a menu file until then.

## Why

Packages can ship their menus now, and the place does not move when the system gets its name. It leaves room for other desktops to take up the same file.

## What it costs

- The place says nothing of whose convention it is.
- Another project could use the same folder for something else; nothing reserves it.

## Links

- [declared-menus.md](../kit/docs/proposals/declared-menus.md)
- [D276](D276-apps-menus-go-one-common-way.md)
