---
id: T1738
title: Framework on the image: every license text of what is inside the native module comes with it
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T17:34Z
parent: T1595
---

## Goal

The image carries the license files of the framework's crates. A few things inside the framework's native module are not covered by them.

- The renderer holds a few pointer pictures from another project under a license of its own. Its text lies at the top of the renderer's repository and is not copied.
- Tables made from the character standard's data, in the renderer and in two libraries, have a notice of their own.
- Some crates keep the text for a part of theirs in a folder below, and only the files at the top are copied.

Found while the list for Settings was made (T1595). The element that builds the module copies the texts, so it is changed there, together with the base system's coordinator.

## Done when

- [ ] The license texts of what is compiled into the framework's native module, and is not the module's own crates' files, lie beside the others in the image: the renderer's pictures from another project, its character tables, the texts inside single crates
- [ ] The build stops when such a text is missing, seen red once
