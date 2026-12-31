---
id: T2646
title: Preview: PDF files in the packaged viewer
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-29
updated: 2026-12-31T00:28Z
---

## Goal

The packaged picture viewer opens PDF files too.

The way a confined helper gets one file is settled and seen (T701). For PDF the framework's package lacks the two commands of Poppler that the helper calls.

- What the package needs, its size and its license are written before it is added.
- kit/docs/proposals/pictures.md names this task instead of T701.

## Log

- 2026-12-29T19:10Z started: T701 answered the file access question. Checking what the confined PDF reader needs beyond the image decoders in T1017 and where to measure the added size on both architectures.
- 2026-12-29T19:12Z The extension already ships the picture helper. It omits the page decoder, and the helper returns unsupported for every PDF in a Flatpak. The decoder currently runs the two image commands by absolute path.
  - T675 measured 5.2 MB of Poppler files on arm64. That excludes the existing image readers. Checking the pinned builds for page, the two commands, their library and any further files the stock Platform needs.
- 2026-12-29T19:14Z Verified the December 27 arm64 test image, manifest 062bdb24817c. Its freedesktop-sdk pin selects Poppler 26.11.0. The two GPL programs run separately from the MIT page decoder.
  - pdfinfo was 137,256 bytes, pdftoppm 70,952 and libpoppler.so.166.0.0 was 4,960,824. The three total 5,169,032 bytes. That revision of page added 484,944 for 5,653,976 bytes of files.
  - The decoder changed after this build. This excludes notices and any other missing libraries. Sent OS the figures and the absolute link from Poppler’s COPYING to the common license directory. The package needs the actual text.
- 2026-12-29T19:14Z Updated the Apps plan, T103 and the picture proposal to distinguish delivered images from packaged PDF support. OS accepted T2647 to measure the current package on both architectures. Lead has the preliminary size and license information.
- 2026-12-29T19:14Z blocked: Waiting for OS T2647 to report current sizes and licenses, then deliver the shared decoder. Check a two-page PDF in packaged Preview with the read-only document grant from T844.
- 2026-12-29T19:23Z OS measured the planned package in T2647. Poppler 26.11.0, its license texts and the page decoder together cost about 5.69 MB installed and 2.15 MB compressed on arm64. The x86_64 estimates are 6.07 and 2.39 MB, using the arm64 size for the decoder.
  - OS found the remaining libraries by name on both Platforms. Running there and measuring the final builds remain open. OS will show the figures before packaging. Poppler stays separate with its own notices.
- 2026-12-29T19:23Z blocked: Waiting for the built extension and the two-page check in T2647. Preview also needs the installed read-only grant from T844.
- 2026-12-29T19:24Z The lead coordinator approved the shared package on December 29 with Poppler as separate programs and their own NOTICE under D477. OS received the approval too. Keep the installed and download estimates separate from the measurements of the eventual build.
- 2026-12-29T20:32Z OS reports both pages rendered on the stock arm64 Platform. Reviewed the trial at ac2066db2e. It checks page numbers, different colors on each page, a damaged PDF without pixels, JPEG, PNG and AVIF. The measured increase was 5,709,374 bytes installed and 2,180,226 compressed.
  - The x86_64 script stopped at a missing folder and is being retried. Asked OS for evidence of cancellation followed by a successful read. The tested script creates an abort signal without triggering it.
  - Preview needs a build using the new extension, planned for image 31. Opening a document through Files with the installed read grant still depends on T844.
- 2026-12-29T20:32Z OS confirmed the earlier cancellation checks used a substitute helper. The new trial will interrupt a real packaged PDF read, measure how long the helper and renderer take to exit and then open a page from another file.
- 2026-12-29T21:53Z OS measured the x86_64 addition at 6.13 MB installed and 2.38 MB compressed. It reports that the 3d1b5c90ba repair stops PDF drawing within two seconds of closing the output on both architectures. The next page opens in those trials.
  - I traced Preview’s cleanup through readPicture. It aborts the request, and the Flatpak helper closes its output stream. OS exercised askHelper. Check readPicture with the native module on image 31 by aborting while a page is drawing, then reading a different document. The installed grant still needs T844.
- 2026-12-29T21:53Z blocked: Waiting for image 31 and its matching extension in T2647. Run the mid-page cancellation and subsequent page read through readPicture on both processors. Opening a PDF from Files in packaged Preview also needs T844.
- 2026-12-30T14:41Z OS confirmed 52733309392 as the image 31 build to use. Verified on main that the framework package copies the page decoder and Poppler separately and includes 3d1b5c90ba for cancellation.
  - The application still needs to exercise readPicture with the matching native module. A delivery test alone does not check cancellation through the viewer.
- 2026-12-30T14:41Z blocked: Use the image 31 extension for cancellation followed by a second PDF on both processors. The installed launch from Files with a read-only grant still needs T844.
- 2026-12-31T00:23Z unblocked: OS supplied the packaged PDF helper in run 52733309392. Check whether it and the matching module are accessible together for the real reader trial.
- 2026-12-31T00:23Z started: Locate the packaged reader, helper and native module for cancellation and a page-one timing. The installed launch from Files still requires T844.
- 2026-12-31T00:25Z OS recommends the image 33 artifacts from 52833758607. They include the same decoder repair and the installed framework from f148979be1. The hosted workflow provides the TEST image on both processors. Its command cannot download a different artifact on its own. Use the packaged app and the matching reader in a disposable environment. Keep the installed launch from Files separate.
- 2026-12-31T00:25Z Image 33 at fc3f451f9a packages the TEST app, Platform 26.08, Kit f148979be186, its native module and the PDF helper together. The pictures source matches the Preview trial at 625d1102d7.
  - The hosted command cannot fetch the separate app repositories directly. The OS job can fetch a TEST image by run number on both processors before starting the command.
  - A trial on the runner would need a working Flatpak portal and Landlock version 6 or later. The existing stock Platform test calls askHelper. The full readPicture trial remains open.
- 2026-12-31T00:26Z The package sources for readPicture, decodedImage and native file opening match the image 33 pin. Preparing a hosted x86_64 trial that watches for Poppler drawing before cancellation and checks that the next document yields a native image.
- 2026-12-31T00:28Z Started x86_64 trial 52870625691 on 625d1102d7 with TEST image 33. Expect 3 to 5 minutes, with a deadline of 00:43 UTC.
  - The bundle uses the exact picture, native file and React package sources from f148979be1. It opens generated PDFs through Preview’s documentSource and uses the shared readDocumentPages for a second scan read.
