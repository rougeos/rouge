---
id: T1738
title: License texts on the image: what is inside the framework's native module and the compositor comes with its own
status: in-progress
owner: t1595-notices
area: kit
created: 2026-12-26
updated: 2026-12-26T19:06Z
parent: T1595
---

## Goal

The image carries the license files of the framework's crates and of the desktop's. A few things inside the two programs are not covered by them.

- The renderer holds a few pointer pictures from another project under a license of its own. Its text lies at the top of the renderer's repository and is not copied.
- Tables made from the character standard's data, in the renderer and in two libraries, have a notice of their own.
- Some crates keep the text for a part of theirs in a folder below, and only the files at the top are copied.
- Many crates ship no license file at all, the renderer's among them. The image then has the name of the license and not its text.
- The compositor holds two descriptions of protocols whose terms are in the head of the file (added on 2026-12-26).

Found while the list for Settings was made (T1595). The elements that build the two copy the texts, so they are changed there, together with the base system's coordinator.

## Done when

- [ ] The license texts of what is compiled into the framework's native module and into the compositor, and is not in their crates' own files, lie beside the others in the image: the renderer's pictures from another project, its character tables, the texts inside single crates, the protocols' heads, and the texts of crates that ship none
- [ ] The build stops when such a text is missing, seen red once

## Log

- 2026-12-26T18:16Z reworded the title; it was: Framework on the image: every license text of what is inside the native module comes with it
- 2026-12-26T18:16Z reworded the goal; it was:
  - The image carries the license files of the framework's crates. A few things inside the framework's native module are not covered by them.
  - The renderer holds a few pointer pictures from another project under a license of its own. Its text lies at the top of the renderer's repository and is not copied.
  - Tables made from the character standard's data, in the renderer and in two libraries, have a notice of their own.
  - Some crates keep the text for a part of theirs in a folder below, and only the files at the top are copied.
  - Found while the list for Settings was made (T1595). The element that builds the module copies the texts, so it is changed there, together with the base system's coordinator.
- 2026-12-26T18:16Z reworded item 1 of 'Done when'; it was: The license texts of what is compiled into the framework's native module, and is not the module's own crates' files, lie beside the others in the image: the renderer's pictures from another project, its character tables, the texts inside single crates
- 2026-12-26T18:17Z Agreed with the base's coordinator: one way for crates that ship no license text, for the framework, the desktop and the base alike (T1730 has 27 of them).
  - A file in the repository holds the standard text of each license and the copyright line from the crate's own source, by crate and version. The elements of both kinds copy from it.
  - The proposal comes from this task, for it has the most; the base follows.
- 2026-12-26T19:01Z started
- 2026-12-26T19:03Z assigned: t1595-notices
- 2026-12-26T19:06Z Read what the two programs hold.
  - The native module: 59 of 118 crates ship no license file (54 of them the renderer's). The compositor: 10 of 142.
  - More third-party code in the renderer than the list of T1595 has: its accessibility, keyboard and drawing crates.
  - The proposal for the file and its form is with the framework's coordinator.
