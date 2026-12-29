---
id: T2647
title: Preview — Deliver the PDF page decoder in the shared Flatpak extension
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T19:33Z
parent: T2646
---

## Goal

Preview needs to open a PDF from Files with the same document grant as a picture. The shared extension in T1017 reads pictures. The helper currently refuses every PDF inside Flatpak.

Before adding files, measure the additional installed bytes on both architectures against the stock Platform. Include the page decoder, pdfinfo, pdftoppm, libpoppler, any other missing dependencies and the license files. T675 reported 5.2 MB for the Poppler files on arm64. Send the breakdown to Apps for T2646 and the owner first.

Keep the PDF programs separate as in the image. Use the same confined helper and the document already opened for the app. T844 separately covers the installed read-only grant.

## Done when

- [ ] Report the pinned versions, licenses and extra installed bytes on arm64 and x86_64 before changing the package. Identify any additional libraries the stock Platform lacks.
- [ ] With the package change, check a generated two-page PDF through the Kit reader on both stock Platforms. Check page count, distinct pages, cancellation and the existing image formats without broader access.
- [ ] Record the build Apps can use for the installed Preview check in T2646.

## Log

- 2026-12-29T19:12Z started
- 2026-12-29T19:21Z Measured, nothing changed: PDF pages would add about 5.7 MB installed on arm64 and 6.1 MB on x86_64 (download about 2.2 and 2.4 MB). The stock Platform has every library Poppler needs.
- 2026-12-29T19:21Z Recommended: Poppler's two commands and library in a folder of their own with its license texts as real files. x86_64 size of our page decoder is estimated, not measured.
- 2026-12-29T19:22Z Coordinator: the sizes are read. Poppler's three files, our page decoder and the license texts add 5.7 MB installed and 2.2 MB to the download on arm64, about 6.1 and 2.4 MB on x86_64 (there our decoder's size is taken from arm64).
  - The stock Platform lacks no further library.
  - Poppler (26.11.0, GPL-2.0 or GPL-3.0) stays a separate program in a folder of its own, with its license texts as real files.
  - Nothing is added before the owner has been told.
- 2026-12-29T19:33Z The lead coordinator approved adding Poppler to the shared package (2026-12-29): a separate GPL program with its own notice. Packaging is next.
