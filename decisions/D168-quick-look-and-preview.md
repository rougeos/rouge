---
id: D168
title: Equivalents of Quick Look and Preview
status: decided
date: 2026-12-17
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D508, D510]
refines: []
specs:
  - specs/00-vision.md
---

# D168: Equivalents of Quick Look and Preview

The desktop has equivalents of two things macOS has: Quick Look, which shows a selected file at once without opening an app, and Preview, the built-in viewer for images and PDFs.

**Status:** decided on 2026-12-17 by the owner, as a goal in the desktop's vision. Not designed or built ([Q163](../specs/open-questions.md)).

## The decision, in the owner's words

> "To add to the DE vision: quick look/preview equivalents."

## Options considered, and why

The owner stated this as a goal and gave no reason with it. No options were compared. It fits the reference the desktop already follows for behaviour, the classic macOS interface guidelines ([D063](D063-the-classic-macos-guidelines-are-the-ux-reference.md)).

## What it costs, and what is not known

The orchestrator's observations.

- **Two things are named.** The sentence is read as both: a Quick Look (press a key on a file, see it, press again to dismiss) and a Preview (an app that images and PDFs open in). If the owner meant only the first, the second task falls away.
- **Quick Look is part of the desktop, not an app.** It has to work wherever files are shown: the Files app, open and save panels, the desktop, attachments in other apps. That makes it a service of the shell that apps call, with one panel drawn by the desktop.
- **Previewers read files the user has not opened.** A previewer parses whatever the user points at, including files from the network, so it is a place where a malformed file can do harm. Each previewer has to run confined: it gets the one file, read-only, and nothing else. An app that adds a previewer for its own kind of file adds code that runs on other files' data, which belongs with app permissions ([D143](D143-one-permission-dialog-at-first-launch.md)).
- **It has to be instant.** The value of Quick Look is that it appears at once. A previewer that starts a sandbox and a renderer for each file must still feel immediate; that sets requirements on how previewers are started and kept warm.
- **Preview's scope is open.** On macOS, Preview also marks up and signs PDFs, fills forms, reorders and merges pages, and crops, resizes and converts images. Whether ours only views at first is the owner's to say.
- **Shared rendering.** The same code should render a PDF or an image in Quick Look, in Preview, in the Files app's thumbnails and in the screenshot tool's preview ([D161](D161-screenshot-and-screen-capture.md)).

## Priority clarified on 2026-12-23

The owner confirmed the order in T118 after choosing Preview as the next standalone app.

> Quick look is more important than preview by the way. Even though they will probably share some code.

[Files](../specs/16-files-app.md) is the first place to try Quick Look (T650, Kit T102). The [Apps plan](../specs/apps-plan.md) keeps the standalone viewer behind it. [D507](D507-files-thumbnail-storage.md) places thumbnails in Files’ own storage. The details of sharing code remain open.

[D508](D508-files-quick-look-and-dialogs.md) settled delivery later that day. Files ships Quick Look and the native Open and Save dialogs. Other apps can use them through the desktop. The earlier suggestion that the shell itself draw the panel was a design assumption.

[D510](D510-preview-starts-with-viewing.md) set the first release of Preview on 2026-12-23. It opens images and PDFs for viewing. Editing decisions come later.

## Links

- The vision: [specs/00-vision.md](../specs/00-vision.md).
- Open design: tracker Q163; board tasks T102 (Quick Look) and T103 (Preview).
