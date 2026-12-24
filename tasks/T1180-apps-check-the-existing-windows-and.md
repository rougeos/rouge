---
id: T1180
title: Apps — Check the existing windows and Quick Look shadows after the Kit changes
status: in-progress
owner: Apps compatibility review
area: apps
created: 2026-12-24
updated: 2026-12-24T02:28Z
parent: T854
---

## Goal

Kit changed how windows attach to a caller, how Escape reaches a preview panel and how shadows draw around clipped content. Check the existing apps and registered designs against b6fe0bf4e. Give Quick Look first priority.

Use a clean workspace for the new lock file. Leave the owner’s preview targets intact.

## Done when

- [ ] Check the window roots, parent and Escape handling in existing and pending apps. Distinguish missing live integration from code that needs changing. Check the new workspace dependency graph in an isolated install.
- [ ] Locate Quick Look panels affected by the new shadow rule. Compare a copy of the current design off screen when possible, recording the limits of the comparison. Keep visual verification with the owner’s design round.

## Log

- 2026-12-24T02:28Z started
