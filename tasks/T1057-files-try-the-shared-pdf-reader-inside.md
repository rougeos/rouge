---
id: T1057
title: Files — Try the shared PDF reader inside the Quick Look selection path
status: done
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-23T21:34Z
parent: T650
---

## Goal

T1010 measured the reader separately. The current panel stops before opening a PDF. Try one page through the existing Quick Look path in an isolated copy. Use the same public reader as Preview.

This is a feasibility check for Q163. Leave the design round, file type choices and any public Kit changes open.

## Done when

- [x] Compare the existing path with the trial using generated documents and images. Record what opens and how long it takes to hand over the first page.
- [x] Follow a rapid selection change, same-name replacement, closing, an unreadable page and an unsupported file. Check that no old result appears under a new name and resources are released.
- [x] Identify any missing public interface and the smallest next step. Record repeatable evidence and what remains unmeasured in a window.

## Log

- 2026-12-23T21:27Z started: Checking the existing T1010 inputs and reader. The rehearsal stays under build/t1057 with generated files, no network and no visible preview.
- 2026-12-23T21:28Z T1010 kept the signed page and JPEG decoders, generated inputs and measured traces. Its Poppler tools were on a temporary mount that disappeared. No local pdfinfo or pdftoppm is present in the existing Linux guest or project build tree.
  - Checking the real acceptance path and helper failure first. I will label controlled page results separately if no offline runtime is available.
- 2026-12-23T21:29Z Apps approved a repeat of T1010’s temporary Fedora 44 Poppler setup. I will check the missing runtime first, verify the signed packages before extraction and run the actual measurements without network access.
- 2026-12-23T21:31Z The unchanged Quick Look hook refused both generated PDF selections before opening either one. The trial accepts application/pdf at that guard and requests page 1 with the PDF format alone. Both failed as unreadable without pdfinfo. The ordinary JPEG succeeded in both setups. The unsupported text fixture supplies text/plain explicitly because Files has no preview MIME for it.
  - The private trial now has signed Fedora 44 Poppler packages. The hook sends the selected handle to the same readPicture call Preview uses. The hook and the item key are under test without a window.
- 2026-12-23T21:32Z Linux arm64, 152 measured sessions. Quick Look declined 128 PDF selections before opening. Under the isolated change all 128 got page one, with the right page count and dimensions. The ordinary JPEG opened in all 128 selections across the two paths.
  - Idle medians for first reads were 19.66 ms for the vector page and 128.77 ms for the multipage file with a large photo first. With two thumbnail workers they were 17.38 and 133.19 ms. All 64 heavy samples exceeded 100 ms. Median time from helper spawn to the first pipe byte was 123.13 ms.
- 2026-12-23T21:32Z checked: Compare the existing path with the trial using generated documents and images. Record what opens and how long it takes to hand over the first page.
- 2026-12-23T21:32Z Canceled 48 live helpers on selection, replacement and close. Separately held 24 successful results at the reader boundary and returned them after cancellation. None appeared. All 16 replacements arrived through real folder watches with a new item key, inode and correct page.
  - Truncated PDFs were reported corrupt. Text was rejected before opening and misnamed image and PDF fixtures were refused. All 1,123 file opens closed. Quick Look released all 320 foreground images. Of 300 background images, the harness retired 281 after use.
- 2026-12-23T21:32Z checked: Follow a rapid selection change, same-name replacement, closing, an unreadable page and an unsupported file. Check that no old result appears under a new name and resources are released.
- 2026-12-23T21:33Z No public reader change is needed for this trial. If Q163 includes page one, Kit can accept the PDF hint and request only PDF for it in the existing hook. File identity and read-only access are already supplied. PDF sizes are points, while the panel type describes pixels. Review the size detail and failure wording with the design.
  - Replay steps, scoped diff, measured JSON and verified summary are in build/t1057. The test ends when the controller hands off a picture. Window presentation, input, accessibility and installed behavior stay open.
- 2026-12-23T21:33Z checked: Identify any missing public interface and the smallest next step. Record repeatable evidence and what remains unmeasured in a window.
- 2026-12-23T21:33Z blocked: Waiting for Apps review of the isolated first-page rehearsal. Release scope stays with Q163 and the design round.
- 2026-12-23T21:34Z unblocked: Verified the recorded hashes and replayed the report. All foreground results were accounted for. The background trial used explicit cleanup and the window was absent.
- 2026-12-23T21:34Z done

## Result

An isolated change returned the first page for all 128 selections through the existing reader. Closing or switching never published an obsolete result. All 1,123 file handles closed.

The current panel still declines PDFs. T1062 asks about scope. The actual screen timing and design stay with T650 and T102.
