---
id: T2013
title: Check generated documents in the existing Linux office suite
status: in-progress
owner: Apps document formats agent
area: apps
created: 2026-12-27
updated: 2026-12-27T09:02Z
blocked: No exported files to review. Retry on the published image with its normal application permissions when T1138 reaches the windowed check. The cause of the conversion failure on the build machine is unknown.
parent: T1636
---

## Goal

Use the existing offline office suite from T1138 with copies of the three generated T1636 documents. Check what it can open and save again, what changes, and whether it can reopen the result. Preserve the originals. Keep Q536 open.

## Done when

- [x] Record a reproducible check using generated files only. Distinguish an import and export from an edit, and an extra editor from the two we intend to compare.
- [ ] Review the resulting files and tell OS when the trial installation can be released.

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
