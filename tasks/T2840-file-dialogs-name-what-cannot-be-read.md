---
id: T2840
title: File dialogs: name what cannot be read while the dialog is still open
status: done
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T03:47Z
parent: T659
---

## Goal

A dialog of Files can only explain that a chosen item cannot be read while it is still open. Today that is found after its answer, by the portal, when the dialog has gone.

pinChoice looks at the items as the person confirms. It is to name those that cannot be read, as it names those that are not allowed, so that Files can say it and keep the selection.

## Done when

- [x] pinChoice answers notReadable, with the items, for a chosen file or folder that the person may not read, and gives no choice
- [x] The portal's own look stays as it is
- [x] A change note tells Apps

## Log

- 2026-12-31T01:07Z started
- 2026-12-31T01:19Z Built: pinChoice answers notReadable, with the items; tested with files and folders of each kind, and a save over such a file is not held up. Joined in kit/joint-83 (the 83rd build).
- 2026-12-31T01:26Z The answer's type and the test app's text are in too (997a800d54 on kit/joint-83); type check clean. Lands with the 83rd build.
- 2026-12-31T03:47Z checked: pinChoice answers notReadable, with the items, for a chosen file or folder that the person may not read, and gives no choice
- 2026-12-31T03:47Z checked: The portal's own look stays as it is
- 2026-12-31T03:47Z checked: A change note tells Apps
- 2026-12-31T03:47Z done

## Result

On main with the 83rd build of the desktop (6d5310e686): pinChoice answers notReadable, with the items, while the dialog is still open. The portal's own look is as before.

The change note tells Apps.
