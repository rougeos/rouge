---
id: T1180
title: Apps — Check the existing windows and Quick Look shadows after the Kit changes
status: done
owner: Apps compatibility review
area: apps
created: 2026-12-24
updated: 2026-12-24T02:36Z
parent: T854
---

## Goal

Kit changed how windows attach to a caller, how Escape reaches a preview panel and how shadows draw around clipped content. Check the existing apps and registered designs against b6fe0bf4e. Give Quick Look first priority.

Use a clean workspace for the new lock file. Leave the owner’s preview targets intact.

## Done when

- [x] Check the window roots, parent and Escape handling in existing and pending apps. Distinguish missing live integration from code that needs changing. Check the new workspace dependency graph in an isolated install.
- [x] Locate Quick Look panels affected by the new shadow rule. Compare a copy of the current design off screen when possible, recording the limits of the comparison. Keep visual verification with the owner’s design round.

## Log

- 2026-12-24T02:28Z started
- 2026-12-24T02:30Z Installed b6fe0bf4e from an isolated archive and private local npm cache in offline mode. The workspace graph resolves both new shell links. T650 has the comparison panel, with separate shadow and clipping views. T659 is using the T1079 chooser design.
  - Checking their command and overlay paths against the current shared controls before proposing any changes.
- 2026-12-24T02:34Z Reviewed 156 branch and reference snapshots plus 31 registered or changed worktree snapshots, including all 19 Apps registrations. No real Window was nested under a layout element. Files carries the request parent and modality through its controller, with no live chooser window yet.
  - The T659 inline preview uses a command and disables the Cancel shortcut while a picture is up. Its eventual live window should use the current Kit panel outside Preview, a normal Cancel button and the original request parent and modality.
  - The final T1047 Linux light and dark pairs show the outside shadow around the clipped Kit example. None of 88 available native stamps contained the new clipping module. No claim about the new renderer on the Files samples.
- 2026-12-24T02:35Z checked: Check the window roots, parent and Escape handling in existing and pending apps. Distinguish missing live integration from code that needs changing. Check the new workspace dependency graph in an isolated install.
- 2026-12-24T02:35Z checked: Locate Quick Look panels affected by the new shadow rule. Compare a copy of the current design off screen when possible, recording the limits of the comparison. Keep visual verification with the owner’s design round.
- 2026-12-24T02:36Z done

## Result

Reviewed all 19 Apps preview registrations and checked the workspace dependencies from a clean, offline install. No native Window was inside a layout element. The existing Quick Look comparison still needs its callback for the displayed item. The inline chooser and the live dialog have different Escape handling.

Recorded both findings in T650 and T659. The Linux examples show the restored shadow. No matching Mac renderer was available for a fresh drawing of the Files designs. The registered previews are unchanged.
