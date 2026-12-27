---
id: T2013
title: Check generated documents in the existing Linux office suite
status: done
owner: apps-documents
area: apps
created: 2026-12-27
updated: 2026-12-27T15:35Z
parent: T1636
---

## Goal

Use the existing offline office suite from T1138 with copies of the three generated T1636 documents. Check what it can open and save again, what changes, and whether it can reopen the result. Preserve the originals. Keep Q536 open.

## Done when

- [x] Record a reproducible check using generated files only. Distinguish an import and export from an edit, and an extra editor from the two we intend to compare.
- [x] Review the resulting files and tell OS when the trial installation can be released.

## Log

- 2026-12-27T08:59Z started: Reviewing the three generated documents and the existing Linux application. The trial will use an isolated profile and disposable copies inside the project.
- 2026-12-27T08:59Z The guest has the existing Linux LibreOffice installation and both Flatpak helpers. The earlier installation script will not run. Preparing three verified copies and a restricted headless conversion with isolated settings, no network, no session bus or portal.
- 2026-12-27T09:00Z All three generated copies matched the T1636 manifest. Flatpak reported that the guest permission ceiling is absent, grants nothing, and cannot enter the trial folder. No conversion started. I have notified Apps and will leave policy unchanged.
- 2026-12-27T09:01Z The existing Linux Flatpak printed LibreOffice 26.8.4.1 with a fresh private profile. The first DOCX conversion exited 1 with no output, including with the usual filtered session bus. The only launch diagnostic was a missing ceiling. The exact cause is unconfirmed. No other office CLI was on the guest path.
  - The planned same-format import and export is not an edit. LibreOffice is an extra comparison and cannot replace either intended editor. No preservation results for any of the three formats. Recheck on an image with the regular permission ceiling and D414 session rules.
  - The three original hashes passed after the attempts. All copies were unchanged and no Office process remained. Removed the disposable profiles and copies. Replay and evidence are in build/t2013. Apps can release this trial installation after review.
- 2026-12-27T09:02Z checked: Record a reproducible check using generated files only. Distinguish an import and export from an edit, and an extra editor from the two we intend to compare.
- 2026-12-27T09:02Z I checked the three originals and all nine copies against the original manifest. The export and PDF folders were empty and no LibreOffice process was left. I told OS the trial installation is no longer needed and supplied a generated example for T1138.
- 2026-12-27T09:02Z blocked: No exported files to review. Retry on the published image with its normal application permissions when T1138 reaches the windowed check. The cause of the conversion failure on the build machine is unknown.
- 2026-12-27T14:27Z unblocked: OS confirmed that LibreOffice edited and saved our generated document on image 6703. Checking what we can verify from that file and preparing the two remaining examples.
- 2026-12-27T14:27Z started: Review the generated Word document result, then prepare an equivalent edit and check for the spreadsheet and presentation.
- 2026-12-27T14:28Z The nine generated examples still match the manifest. The previous conversion produced no files. The existing controls require unchanged package structure, which a normal save can rewrite.
  - The new comparison will follow references, read visible content and check specific preserved features. Sent the coordinator the two remaining edits and reopen steps.
- 2026-12-27T14:29Z I checked the T1138 pictures. Writer showed the changed page header, table and format warning. OS confirmed the saved text outside the app. The copy was removed before comparing table properties.
  - I verified all three original hashes and supplied the same one-word edit for the next published image. OS will return the generated files after saving and reopening them.
- 2026-12-27T14:30Z The previous image trial edited the page header. No saved copy was retained for comparison. The new handoff asks for Draft to Final in the heading, cell or title box.
  - The comparison accepted changed relationship IDs, split text and shared cell strings. It caught missing repeat settings, a formula replaced by its cached 42 and disconnected notes. All nine controls and three handoff originals retain their hashes.
  - No returned files yet. These checks do not establish what LibreOffice preserved or whether it can reopen the results.
- 2026-12-27T14:30Z I replayed the 18 comparisons. Deliberately damaged copies were flagged and the empty return folder correctly reported all three files unavailable. The editor results are still open.
- 2026-12-27T14:30Z blocked: OS offered the next test PC session after a new image is published. Inspect and reopen the three saved copies, then record what survived the edit.
- 2026-12-27T14:31Z All 18 generated cases behaved as expected. The reporting command accepted three edited copies in isolated scratch and flagged the three deliberate losses separately. An empty return folder reports all three as unavailable.
  - Replay and instructions are in build/t2013-compare. The remaining evidence is an editor save, close and reopen for each format using the generated handoff. Q536 stays open.
- 2026-12-27T15:30Z blocked: OS published 90c7e62ba and scheduled the three edits on the test PC after network checks. All original checksums match. Waiting for the saved copies and observations after reopening.
- 2026-12-27T15:35Z unblocked
- 2026-12-27T15:35Z All three edited copies arrived. OS reopened each in LibreOffice. The first comparison deferred because of memory pressure.
- 2026-12-27T15:35Z On image 1.20261227.6806 the OS coordinator launched LibreOffice 26.8.4.1 with normal permissions, changed Draft to Final in each generated sample, saved and reopened all three. Each save asked to confirm the original format. Calibri and Arial were missing and substituted.
  - Writer kept the blue 18 pt heading, page header, table, column widths and repeat and row split flags. The unused footer distance changed from 720 to 0 twips. The body margins stayed the same. The sample did not span two pages.
  - Calc kept both sheets, the cross-sheet formula, the name UnitCost and the positive whole number rule. A second unsaved edit from 7 to 8 changed the total from 42 to 48. The returned copy holds 42.
  - Impress kept the slide master text and linked speaker notes. The layout title box moved or resized by at most 520 EMU per value and the slide now specifies its own box. The notes master changed from the shared blue accent to a separate green one. The notes were checked in the file only.
- 2026-12-27T15:35Z After memory pressure returned to normal I replayed all 18 controls and compared the returned copies. All 12 source hashes matched. I reviewed all four differences directly in the XML and released the test PC installation to OS.
- 2026-12-27T15:35Z checked: Review the resulting files and tell OS when the trial installation can be released.
- 2026-12-27T15:35Z done

## Result

All three generated files reopened after a one-word edit in LibreOffice. The workbook passed every selected check. The document kept the table flags but reset an unused footer distance. The deck kept the notes but changed the notes theme and added slide-level title positioning.

OS can release the installation. Both intended editors still need the comparison in T1636 before choosing default formats.
