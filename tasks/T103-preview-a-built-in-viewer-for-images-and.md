---
id: T103
title: Preview: a built-in viewer for images and PDFs (D168)
status: in-progress
owner: apps coordinator
area: apps
created: 2026-12-17
updated: 2026-12-23T15:19Z
---

## Goal

For the desktop's vision, not for now.

The owner, 2026-12-17: "To add to the DE vision: quick look/preview equivalents." (D168).

This task is the Preview half: a built-in app that opens images and PDFs, the default for both, in the manner of Preview on macOS.

What it covers beyond viewing is not decided (Q163): on macOS, Preview also marks up and signs PDFs, fills forms, reorders and merges pages, crops, resizes and converts images.

It shares its rendering of each kind of file with Quick Look.

Created by the OS coordinator from the owner's message; the apps coordinator owns it.

## Choice

How far should the first release of Preview go?

I recommend opening images and PDFs with zoom, fit and page navigation first. This gets a viewer working in Files and gives Quick Look a shared rendering path.

Editing adds decisions about undo, saving and preserving the original. We can design the viewer while you choose.

1. Viewing first, choose editing features later
2. Include basic image editing, such as crop and rotate
3. Include PDF markup and forms
4. Include both image editing and PDF markup

Lean: 1

## Answer

- 2026-12-23T07:17Z option 1: Viewing first, choose editing features later

## Done when

- [x] The app's scope put to the owner: viewing only, or which editing
- [ ] Images and PDFs open in it by default, on both architectures

## Log

- 2026-12-17T23:27Z assigned: kit coordinator
- 2026-12-17T23:27Z Taken by the kit coordinator, who coordinates apps for now; queued, not started. It shares its rendering of each kind of file with Quick Look (T102).
- 2026-12-18T22:46Z Held, not worked on: the owner, 2026-12-18, "Actual apps will also be a different coordinator."
  - This task waits for the apps coordinator; the kit coordinator only keeps the watch on the area until then.
- 2026-12-22T03:16Z assigned: apps coordinator
- 2026-12-23T06:16Z started
- 2026-12-23T06:16Z The owner picked Preview after Files in T118. The first common work is displaying local images and PDFs. OS T640 is checking image decoding for Files, Quick Look and Preview.
- 2026-12-23T06:16Z asked: How far should the first release of Preview go? I recommend opening images and PDFs with zoom, fit and page navigation first. This gets a viewer working in Files and gives Quick Look a shared rendering path. Editing adds decisions about undo, saving and preserving the original. We can design the viewer while you choose. (1: Viewing first, choose editing features later; 2: Include basic image editing, such as crop and rotate; 3: Include PDF markup and forms; 4: Include both image editing and PDF markup)
- 2026-12-23T06:16Z checked: The app's scope put to the owner: viewing only, or which editing
- 2026-12-23T06:32Z The owner put Quick Look ahead of the standalone viewer in T118. Keep the design available and give T650 and Kit T102 priority for shared image and PDF work. This leaves the editing choice open.
- 2026-12-23T07:17Z answered: option 1 (Viewing first, choose editing features later)
- 2026-12-23T07:18Z The owner, 2026-12-23 UTC
  - “Viewing first, choose editing features later”
  - The first release covers images and PDFs, including zoom, fit and page navigation. The sample and the shared decoder can proceed. Opening real files by default on both architectures is still outstanding.
- 2026-12-23T07:21Z OS T675 proposes one confined helper for pictures and PDF pages. Requested original dimensions, page size and count with the first image to support a correctly sized window and navigation without a second decode.
- 2026-12-23T07:54Z T675’s Flatpak trial leaves a decision for the owner. OS proposes keeping one restricted environment per running app and starting one decoder per file inside it. The alternative is a fresh environment per file or a host service.
  - The stock runtime lacks the PDF commands. Asked OS and Kit to coordinate one owner question about that path. Preview’s viewing scope stays images and PDFs. This does not delay the Files design or the image path.
- 2026-12-23T07:57Z OS has since measured one new Flatpak sandbox for each file at 100 ms for the trial image. That fits the existing package model and avoids keeping files in the same sandbox. The OS coordinator is taking this route under the existing permissions. The earlier proposal for a persistent environment is dropped.
  - The common call is Kit T681. OS plans to carry the PDF command in the existing framework extension after the image helper, with size and speed still to check. If that requires new privileges, service or delivery choices, bring them to the owner before changing the design.
- 2026-12-23T09:30Z Proposed Preview as the first real app to check against OS delivery stage 2 (T245, 45370f859). Its test id is com.rougeos.Preview. Files and Settings stay in the image.
  - Asked OS whether the existing permissions cover reading the selected document on both cold and running launches and the confined decoder for images and PDFs. The viewer needs no network, access to all of Home or permission to edit the original.
  - The OS trial installed and updated a test app. It used test keys and did not publish Preview.
- 2026-12-23T09:31Z T701 tracks OS checks for the desktop entry and the actual document permissions. A stock Flatpak trial in Kit T661 found a second document remained readable by the running app after the second instance exited. The exported entry and the effective write grant on our image remain unverified. T625 is the existing owner question on Open dialogs.
- 2026-12-23T09:33Z OS tried an exported entry on the lab machine with a test app (T701). The running copy could read a second document, and adjacent files were hidden. Normal forwarding also allowed writes to the selected file. A grant made explicitly for reading prevented changes.
  - T625 now covers both the Open dialog and opening from Files. Preview only needs to read, but the current route can grant more. Leave that policy to the owner.
  - For the image trial, OS will remove the test image’s broad Home override for Preview. The PDF command is still missing from the extension. T702 checks only the inputs to packaging.
- 2026-12-23T11:12Z Preview has its own workspace on main at 810fae12e. T710 covers loading one document and switching pages with a controlled decoder. T738 connects the Kit reader. No viewer launch is available yet.
- 2026-12-23T11:17Z OS T245 is on main at 253cc2fef. The shared extension and app bundle were proven using test keys. Preview’s trial still needs its own launcher, original-file handoff and T701 on the image. No public registry or real signing key is in use.
- 2026-12-23T12:44Z T738 and T765 landed in 68cdcbc2f and 84ca90ec9. The reader now keeps a page tied to the document version and uses Kit for pictures and PDF pages. Both Linux unit jobs passed. Installed helper and Flatpak handoff remain in T701.
- 2026-12-23T13:55Z D239 requires Preview to declare that it only shows documents. Verify the file is readable and unchanged through Files and the Open dialog. Kit T625 is defining the declaration. Keep editing outside the current scope.
- 2026-12-23T13:57Z OS confirmed a prior write grant can outlive a change to a viewer declaration. The installed declaration must be in place from Preview’s first package. The two entry routes need independent tests with fresh grants.
- 2026-12-23T14:07Z Kit confirmed the declaration in D239. Preview will set opensReadOnly in its kit metadata from its first package. T849 connects the viewer to the existing reader. Both installed routes still need fresh grants and real files.
- 2026-12-23T15:19Z OS T527 reserves first-party IDs. The T702 input check remains valid for distribution. Use Kit T883 to package an account-installed trial under another ID, with corresponding desktop entry, bus name and private folders. T844 checks the read-only key. Verify Files and Open with fresh grants separately.
