---
id: T2476
title: Dialog: a screen reader meets one dialog, with its name
status: done
owner: t2200-system-menu
area: kit
created: 2026-12-28
updated: 2026-12-29T00:03Z
parent: T2200
---

## Goal

Found by T2200's trial on the test PC on 2026-12-28.

On Linux a screen reader meets each dialog of the library as two, one in the other. The outer one has no name.

The outer one is the dimmed ground behind the dialog. It is modal and has no role of its own, and the renderer calls a modal box without one a dialog.

## Done when

- [x] On Linux each dialog of the library is told as one dialog, with its title as its name, and as modal; seen red without the repair
- [x] The same is still so on macOS
- [x] Orca says the dialog once as it opens

## Log

- 2026-12-28T21:02Z started
- 2026-12-28T21:05Z The repair is written: kit/t2476-one-dialog e8644c14b2, from kit/joint-66.
  - What a dialog stands on (a modal overlay without a role or a name, with the dialog directly in it) is no longer told. The dialog is told as modal in its place; until now only the outer one was.
  - An app's own dialog on a ground of its own is covered too: the App Store's screenshots. Popovers, menus and lists are modal themselves and were told once already.
  - New check description.dialog, on Linux and macOS. gh-52385382077 runs it without the repair and with it, and the dialogs' own checks.
- 2026-12-28T21:14Z gh-52385382077 on e8644c14b2, arm64: description.dialog is red without the repair and green with it.
  - Without: two dialogs are told, one without a name and modal, and Erase Disk? inside it, not modal. With: Erase Disk? alone, modal. The inspect tree says the same.
  - With the repair the parts description, assistive, dialogs, dialog-choice and dialog-height all pass: 74 checks, none failed. They hold where the focus is at the opening and at Tab, so it is still kept inside.
  - Next: Orca without and with it, and one whole run for macOS.
- 2026-12-28T21:14Z A correction to the entry before: 85 checks passed with the repair in gh-52385382077, not 74. dialog-choice.tab is the one that holds Tab inside the dialog.
- 2026-12-28T21:22Z Heard with Orca 50.3 (gh-52386933088, 5c65a33e8d, a private session on a hosted arm64 machine), as the dialog opens.
  - Without the repair: dialog, Everything on it will be deleted. Erase Disk?, dialog, Everything on it will be deleted. Cancel, button.
  - With it: Erase Disk?, dialog, Everything on it will be deleted. Cancel, button.
  - Tab goes round inside the dialog in both, and Escape gives the focus back to the button it came from.
  - Left: the whole run with macOS, 52387001926.
- 2026-12-28T21:22Z checked: On Linux each dialog of the library is told as one dialog, with its title as its name, and as modal; seen red without the repair
- 2026-12-28T21:22Z checked: Orca says the dialog once as it opens
- 2026-12-28T21:44Z macOS: description.dialog passes in the whole run 52387001926 on 5c65a33e8d. Read through the system's own accessibility interface, there is one dialog, Erase Disk?, and it is modal. It was seen red without the repair on Linux only.
  - The run passed on arm64 and macOS, every part. Three lines there are no passes and not this task's: os.surface.closing (known, T621), and os.mac.display-scale.at-start and .changes (not judged, the display has one scale). macOS 27 and x86_64 still run.
  - Ready to be joined: kit/t2476-one-dialog 5c65a33e8d, two commits on kit/joint-66 24fb98fb29.
- 2026-12-28T21:44Z checked: The same is still so on macOS
- 2026-12-28T21:46Z On the tree of the 67th build (5c65a33e8d), read by the coordinator. The x86_64 and macOS 27 jobs of its whole run have not ended; the 67th's own run has them again.
- 2026-12-28T23:09Z In the 67th's joint tree (kit/joint-67), whose whole runs are going; closed once it is on main.
- 2026-12-29T00:03Z done

## Result

On main with the sixty-seventh build (d3b0f05777). A screen reader meets one dialog, by its name and as modal.
