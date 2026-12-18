---
id: D90
title: The Files app has no hidden files
status: decided
date: 2026-12-17
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/16-files-app.md
---

# D90: The Files app has no hidden files

The Files app has no concept of hidden files: it shows everything that is in a folder, and there is no setting, key or naming rule that hides an entry.

**Status:** decided on 2026-12-17 by the owner, as a requirement for the future Files app. What it means for the files that programs keep in a user's home is open (Q205).

## Context

Other file managers hide entries whose name starts with a dot, and some hide system folders, behind a setting or a key. Programs rely on that to keep their settings and caches in the user's home without the user seeing them. In this operating system a user's folder already holds exactly `apps`, `config` and `user`, and nothing writes to the folder itself (the vision, `specs/00-vision.md`), so much of what is hidden elsewhere already has a place of its own here.

## Options considered

- **Hide dot-files by default,** with a way to show them. What other file managers do.
- **Show everything** (chosen).

## Why this option

The owner, 2026-12-17: "No concept of hidden files. The user should feel in control and always see what's there. For flatpak apps, I think we'll put their home inside the folder mounted in their own app data or something."

The second sentence is the owner's leaning, not a decision ("I think", "or something"): a containerized app's home would be a folder inside that app's own data, so that what the app writes to its home does not appear among the user's files.

## Costs and consequences accepted

- Whatever a program writes among the user's files is seen. So the system has to keep programs from writing there what the user should not have to see, instead of hiding it afterwards: that is what the leaning above is for.
- Folders that tools create inside a user's own projects (a version-control folder, an editor's settings, an environment file) are shown like anything else.

## Open

Q205: where a containerized app's home goes (the app model's, with the OS coordinator), what is done for programs that run outside a container (development environments, command-line tools) and write dot-files to a home, and whether "nothing hidden" also covers the other places files are shown (open and save panels, the desktop).

## Links

- [specs/16-files-app.md](../specs/16-files-app.md): the Files app.
- `specs/03-app-model.md` and `specs/04-state-model.md`: where apps and their data live.
- Task T117.
