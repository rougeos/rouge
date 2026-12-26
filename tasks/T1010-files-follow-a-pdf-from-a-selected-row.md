---
id: T1010
title: Files — Follow a PDF from a selected row into Quick Look
status: done
owner: t1010-files-pdf
area: apps
created: 2026-12-23
updated: 2026-12-23T20:14Z
parent: T650
---

## Goal

T988 measured the full picture read for JPEGs. Check the first page of an ordinary PDF and a slower multipage document with generated data on Linux. Find what is missing before drawing. Keep the existing design under review in T650.

## Done when

- [x] Follow the Files selection through the real read and the sandboxed helper. Measure first page and switches with idle and busy thumbnail slots. Identify which stages actually ran and report any missing dependency.
- [x] Check rapid changes of selection, closing during a read and same-name replacement while a page is loading. Check that the current selection gets its own page and that the earlier reads release their resources. Leave real window verification with T102.

## Log

- 2026-12-23T20:03Z started: Checking the local Linux helper and selection path before measuring first-page reads on generated PDFs.
- 2026-12-23T20:04Z Quick Look deliberately omits PDF from its requested formats pending T650. Files recognizes PDF and invalidates changed rows. I will measure the untouched refusal separately from the public page reader.
  - The T988 setup has JPEG. T675 includes an arm64 page decoder, but none of the five local project Linux guests has /usr/bin/pdfinfo or /usr/bin/pdftoppm. Checking existing project artifacts for those required Poppler programs.
- 2026-12-23T20:07Z Built only the matching page decoder from d19269902 with Fedora’s existing rustc and cargo, offline with its locked libc and the network namespace disabled. The public reader returned failed for both generated PDFs, with the helper reporting missing /usr/bin/pdfinfo.
  - Looking for a signed Fedora runtime in a private guest mount. The Quick Look format list stays unchanged.
- 2026-12-23T20:08Z The two generated documents now decode through public readPicture and the matched sandboxed helper. The first page reports 1 or 24 total pages as expected. Fedora 44 poppler-utils 26.01.0-6 and its dependencies were signature checked and extracted only inside a private guest tmpfs.
  - Next I am comparing the real Quick Look refusal with a separate reader on the selected Files item, without enabling PDFs in the panel.
- 2026-12-23T20:10Z The untouched panel refuses application/pdf before calling item.open. Eight smoke sessions, including two occupied thumbnail slots, gave unsupported with no PDF file open or foreground helper. The panel also excludes PDF from its allowed formats.
  - The independent page trial passes the committed Files item to Preview’s existing useDocument with page 1, calling readPicture unchanged. Keeping the two results separate.
- 2026-12-23T20:11Z Measured 140 sessions on Linux arm64 after warmup. The unmodified panel rejected all 128 selections before opening a PDF.
  - Separately, Preview’s useDocument on the committed Files item returned all 128 first pages. Idle and busy medians were 17.29 and 16.71 ms for a vector page, 114.63 and 117.58 ms for a multipage document starting with a 12 MP photo. Both thumbnail helpers were live on every busy first read. The heavy page exceeded 100 ms before drawing in 64 of 64 reads.
  - All 96 interrupted reads exited before completion without publishing. Twelve same-name replacements received the new page by watch. All 844 handles closed and 386 registrations released, including 222 published thumbnails retired by the harness. Evidence in build/t1010/README.md and measured.jsonl. T650 design and T102 drawing remain separate.
- 2026-12-23T20:11Z checked: Follow the Files selection through the real read and the sandboxed helper. Measure first page and switches with idle and busy thumbnail slots. Identify which stages actually ran and report any missing dependency.
- 2026-12-23T20:11Z checked: Check rapid changes of selection, closing during a read and same-name replacement while a page is loading. Check that the current selection gets its own page and that the earlier reads release their resources. Leave real window verification with T102.
- 2026-12-23T20:14Z done

## Result

The current panel declines PDFs before opening them. I verified the recorded samples and reproduced the timing summary. The separate Preview reader returned the correct page in all 128 reads and handled 12 same-name replacements.

The heavy page missed 100 ms on all 64 reads before drawing. T650 and T102 cover the actual panel and screen timing.
