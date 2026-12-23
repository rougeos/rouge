---
id: T722
title: Files — Keep filename handling consistent across restore and file operations
status: queued
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T10:24Z
parent: T718
---

## Goal

Keep typed names distinct from internal keys for Linux byte names. Use the same validation wherever a given kind of input appears. Restore should never silently open another file when a name cannot be represented.

Start from T718’s comparison of restore, create, rename, Save and opening once. Preserve the existing format and valid selections. Coordinate with the changes on T706, T713 and T715.

## Done when

- [ ] Reproduce the differing treatment of an unpaired surrogate and check valid pairs, separators, dot names, NUL, literal escapes and byte keys.
- [ ] Use a shared rule in the affected entry points. An invalid value must not silently become a different selection or a file operation. Preserve readable existing window records.
- [ ] Review against the completed Files branches and land after hosted checks on both architectures.
