---
id: T1738
title: License texts on the image: what is inside the framework's native module and the compositor comes with its own
status: done
owner: t1595-notices
area: kit
created: 2026-12-26
updated: 2026-12-28T06:04Z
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

- [x] The license texts of what is compiled into the framework's native module and into the compositor, and is not in their crates' own files, lie beside the others in the image: the renderer's pictures from another project, its character tables, the texts inside single crates, the protocols' heads, and the texts of crates that ship none
- [x] The build stops when such a text is missing, seen red once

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
- 2026-12-26T19:22Z Branch kit/t1738-license-texts: os/files/license-texts (index, texts, collect), the check of the index in notices.py, and the two elements' step as a last commit.
  - On a hosted runner, without compiling: the module's 118 and the compositor's 141 crates all have a text; 8 faults of 8 stop collect.
  - The elements' commit goes in with a move of their pins, and no image build has run it.
  - Kit run 51996400285 is started.
- 2026-12-26T19:23Z The coordinator read the branch up to b59b7bab2: each copyright line of the index was held against the renderer's sources and is there. Accepted with one repair: the script stops when a crate is built in another version than a line names, which two programs with two versions of one crate would run into.
  - The folder, the check and the page go into the build after the thirty-first. The two elements that run the script go in with the next move of the base's pins, by the base's coordinator.
- 2026-12-26T20:09Z Kit run 51996400285 (on b59b7bab2) passed: 27 jobs, arm64, x86_64 and macOS.
  - The coordinator's point is repaired (a line for a version that one program does not build stops no build), seen in gh-51996652199.
  - The branch ends at 06be0a298, the elements' commit last.
- 2026-12-26T20:09Z The coordinator read the whole framework run (51996400285), 27 jobs on both processor types and macOS, no red line, and the trial of the repair. Accepted: it is in the tree of the build after the thirty-first.
  - The step in the two elements goes in with the base's next move of the pins. No image has been built with it yet, so both items stay open.
- 2026-12-26T21:05Z The texts, their index and the script that gathers them are on main (29a9b5617). What is left is the step in the two elements, with the base's next move of its pins.
- 2026-12-28T02:39Z blocked: The texts are on main. Left is the base's step that refuses an image without them; asked of the OS coordinator.
- 2026-12-28T03:27Z The module's element runs the step and stops when a text is missing; the compositor's element does not yet. Asked of the base's coordinator for its next move of the pin.
- 2026-12-28T03:27Z blocked: The module's build in the image stops when a text is missing. Left is the same step in the compositor's element, with the base's next move of the desktop's pin.
- 2026-12-28T04:17Z The compositor's element has the step already: it stands in the file that both compositor elements take, and the base's sixteenth image was built with it. Nothing is left to add.
- 2026-12-28T04:17Z blocked: The base's sixteenth image on main, which was built with the step in both elements. Then this is closed.
- 2026-12-28T06:04Z checked: The license texts of what is compiled into the framework's native module and into the compositor, and is not in their crates' own files, lie beside the others in the image: the renderer's pictures from another project, its character tables, the texts inside single crates, the protocols' heads, and the texts of crates that ship none
- 2026-12-28T06:04Z checked: The build stops when such a text is missing, seen red once
- 2026-12-28T06:04Z done

## Result

On main with the sixteenth joint branch. The license texts of what is compiled into the framework's module and the compositor lie in the image, and the build stops when one is missing.
