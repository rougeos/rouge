---
id: D574
title: The section in which a package says that its app records has a name that is not ours
status: decided
date: 2026-12-31
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D450]
specs:
  - specs/03-app-model.md
  - specs/17-first-party-apps.md
---

# D574: A neutral name for the section on the microphone and the camera

A package says that its app records or films, and why, in the section `[X-Sandbox-Permissions]` of its metadata. Until now the section was called `[X-Rouge-Permissions]`. Only the name changes: the words in it, the languages and the rules of [D450](D450-a-package-names-the-microphone-in-a-section-of-ours.md) stay as they are.

**Status:** decided on 2026-12-31 by the owner, passed on by the lead coordinator. In the system from its thirty-sixth image.

## Context

D450 gave packages a small section of ours, since Flatpak has no word for the microphone. Packages from a public catalog, made for every Linux system, are now to say it as well. A section named after one system does not belong in them.

## Options

1. **A neutral name (chosen).** Any system may read it, and a public package names nobody's product.
2. **Keep our name.** Nothing to change, but each public package would carry the name of one system.

Reading both names for a while was considered and left out: no package with the old name has been given out.

## What it costs

- Images up to the thirty-fifth read only the old name. There, an app with the new one shows no reason, and nothing else changes.
- The `X-` says that it is no word of Flatpak's own. If Flatpak brings one, we read that too, as D450 says.

## Links

- [03-app-model.md](../specs/03-app-model.md), section 5.1. Tasks T1733, T2304.
