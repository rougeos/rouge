---
id: T2647
title: Preview — Deliver the PDF page decoder in the shared Flatpak extension
status: done
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-31T00:36Z
parent: T2646
---

## Goal

Preview needs to open a PDF from Files with the same document grant as a picture. The shared extension in T1017 reads pictures. The helper currently refuses every PDF inside Flatpak.

Before adding files, measure the additional installed bytes on both architectures against the stock Platform. Include the page decoder, pdfinfo, pdftoppm, libpoppler, any other missing dependencies and the license files. T675 reported 5.2 MB for the Poppler files on arm64. Send the breakdown to Apps for T2646 and the owner first.

Keep the PDF programs separate as in the image. Use the same confined helper and the document already opened for the app. T844 separately covers the installed read-only grant.

## Done when

- [x] Report the pinned versions, licenses and extra installed bytes on arm64 and x86_64 before changing the package. Identify any additional libraries the stock Platform lacks.
- [x] With the package change, check a generated two-page PDF through the Kit reader on both stock Platforms. Check page count, distinct pages, cancellation and the existing image formats without broader access.
- [x] Record the build Apps can use for the installed Preview check in T2646.

## Log

- 2026-12-29T19:12Z started
- 2026-12-29T19:21Z Measured, nothing changed: PDF pages would add about 5.7 MB installed on arm64 and 6.1 MB on x86_64 (download about 2.2 and 2.4 MB). The stock Platform has every library Poppler needs.
- 2026-12-29T19:21Z Recommended: Poppler's two commands and library in a folder of their own with its license texts as real files. x86_64 size of our page decoder is estimated, not measured.
- 2026-12-29T19:22Z Coordinator: the sizes are read. Poppler's three files, our page decoder and the license texts add 5.7 MB installed and 2.2 MB to the download on arm64, about 6.1 and 2.4 MB on x86_64 (there our decoder's size is taken from arm64).
  - The stock Platform lacks no further library.
  - Poppler (26.11.0, GPL-2.0 or GPL-3.0) stays a separate program in a folder of its own, with its license texts as real files.
  - Nothing is added before the owner has been told.
- 2026-12-29T19:33Z The lead coordinator approved adding Poppler to the shared package (2026-12-29): a separate GPL program with its own notice. Packaging is next.
- 2026-12-29T20:18Z Built on a work branch: Poppler's two commands and library in a folder of their own in the shared package. On arm64 a page of a two-page PDF is drawn inside a sandboxed app on the stock Platform, a broken PDF is refused, and the page decoder's tools open no file they were not given. Added: 5.71 MB installed, 2.18 MB compressed.
- 2026-12-29T20:29Z Read by the coordinator and accepted. The first x86_64 trial failed on its own script (a missing folder), and is run again.
- 2026-12-29T20:42Z Tried an aborted read in the sandboxed app on arm64: the next request works, but Poppler's drawing program goes on for up to about 18 seconds after the abort. A repair is being proposed before anything lands.
- 2026-12-29T20:48Z The x86_64 trial passed: a PDF page drawn and a broken one refused in a sandboxed app. Added there: 6.13 MB installed, 2.38 MB compressed. The repair for the drawing program that goes on after an abort is not committed yet.
- 2026-12-29T21:51Z Repaired on the work branch: Poppler's commands now end with the page decoder. On both architectures, an aborted read in a sandboxed app leaves nothing running within 2 s, and the next read works.
- 2026-12-29T21:52Z Coordinator: the repair for a cancelled PDF page is read and accepted. When an app gives up on a page, nothing of the drawing is left within two seconds, and the next page opens; seen in a sandboxed app on both architectures.
  - An app cancels by closing the output. Ending the command it started cancels nothing: the drawing then goes on until its own limit of 10 s.
  - Next: the extension in the base's own build, with the app delivery test, is running. Not run yet: the apps' own readPicture call on it.
- 2026-12-30T01:19Z The extension was built whole on x86_64 and its delivery test passes: an app that uses it installs, updates and starts. The run's one red check was a known fault of the check itself, repaired since. It lands with image 31.
- 2026-12-30T03:19Z Built and accepted; it waits in image 31, which goes out for its full run once image 30 is on main.
- 2026-12-30T04:53Z In image 31, whose full run goes since 04:35Z. Nobody works on it meanwhile.
- 2026-12-30T14:39Z checked: Report the pinned versions, licenses and extra installed bytes on arm64 and x86_64 before changing the package. Identify any additional libraries the stock Platform lacks.
- 2026-12-30T14:39Z checked: Record the build Apps can use for the installed Preview check in T2646.
- 2026-12-30T14:39Z On main with image 31 (302c7af90c, run 52733309392): this is the build Apps can use for the installed Preview check in T2646. Open here: the two-page PDF read through the apps' own reader.
- 2026-12-31T00:36Z checked: With the package change, check a generated two-page PDF through the Kit reader on both stock Platforms. Check page count, distinct pages, cancellation and the existing image formats without broader access.
- 2026-12-31T00:36Z done

## Result

PDF pages open in packaged apps on both processors, with the decoder that every app shares.
  - On the stock Platform, inside an app's sandbox, both pages of a two-page document are read through the apps' own reader, and another document opens after one was cancelled (Apps, hosted runs 52870625691 and 52871143387, image 33).
  - After a cancellation all three programs behind it were gone in 12 ms on x86_64 and in under 4 ms on arm64.
  - JPEG, PNG and AVIF and the closed sandbox were checked with the same package before it landed.
  - Not part of this: opening a document from Files in installed Preview (T844).
