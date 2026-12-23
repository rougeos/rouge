---
id: T849
title: Preview — Connect the reviewed viewer to the read-only document reader
status: in-progress
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T14:07Z
parent: T643
---

## Goal

Use the T643 design with the T738 and T765 reader on a separate branch. The owner selected the wider title spacing and prefers one point per image pixel. Work with the shared toolbar and Kit’s read-only viewer declaration. A document should be viewable without access to its siblings.

Keep the sample preview available. A second document’s window policy, the first PDF window size and restoring a window are separate from this viewer.

## Done when

- [ ] Draw the shared viewer from the document controller. Verify image dimensions and zoom at 1× and 2×, small pictures, PDF page changes, unreadable files and late replies.
- [ ] Check the read-only declaration and launch requirements with Kit and OS. Report missing integration explicitly. Verify both Linux targets before landing and keep installed opening checks in T643.

## Log

- 2026-12-23T14:06Z started: Comparing the owner-reviewed design against the Files-independent document reader and Kit’s current title, sizing and read-only launch support. Preserving all T643 sample entries.
- 2026-12-23T14:07Z The current Kit on main can draw decoded pixels, but lacks T668 initialContentSize, T667 title spacing and the D239 read-only declaration. Requested the checked revisions for independent integration checks. Keeping launch policy separate from the viewer.
