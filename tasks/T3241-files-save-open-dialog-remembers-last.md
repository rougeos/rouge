---
id: T3241
title: Files: Save/Open dialog remembers last folder per app and picks MIME-based defaults
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T11:18Z
---

## Goal

Improve the initial folder chosen by Files' FileChooser portal dialog (apps/files/src/dialogRequest.ts / fileDialog.tsx) instead of always defaulting to root 'Files' when an app omits current_folder.

The owner, 2027-01-02:
1. Remember last per app.
2. Have good default based on file types (from our mime db).

Initial folder resolution order (strictly honoring explicit app hints first):
1. Explicit folder/file hint from the portal request (current_folder / current_file, as today).
2. Last-used folder remembered for that requesting app ID (persisted in Files' SQLite database per D501; updated when the user accepts an Open or Save dialog — not on Cancel; if the remembered folder no longer exists or is unreadable/unmounted, fall through cleanly to step 3). Note: keep anonymous/empty app IDs from polluting other apps.
3. Smart MIME-based default folder derived from the portal request's filters / current_filter / current_name extension looked up via our MIME database (including T3138 app-defined file kinds where available) and mapped to existing folders from user-dirs.dirs:
   - Documents, office files, PDFs, rich/plain text, spreadsheets, presentations -> XDG_DOCUMENTS_DIR (~/files/Documents)
   - Source code / dev project files (and project folder picks where appropriate) -> XDG_PROJECTS_DIR (~/files/Projects)
   - Images -> XDG_PICTURES_DIR (falls back to Files/Documents if unset or pointing to ~/files)
   - Audio -> XDG_MUSIC_DIR; Video -> XDG_VIDEOS_DIR
   - Generic / unknown Save fallback -> XDG_DOCUMENTS_DIR if it exists, else root ~/files ('Files').

Verify whether desktop/portal already forwards everything needed (app, folder, file, name, filters, filter in desktop/portal/src/dialogs/request.rs — it appears to already send all of them!) and coordinate with kit-coordinator only if any missing field or MIME lookup helper is needed.

## Done when

- [ ] Files' Open/Save portal dialog persists and restores the last-used folder per app ID (only on confirm, falling back cleanly if deleted/unmounted)
- [ ] When no explicit folder or per-app history exists, Files picks a sensible default folder from user-dirs.dirs based on MIME type (filters / current_filter / current_name against our MIME DB, e.g. Documents for .docx/.odt/.pdf, Projects for code, Pictures/Music/Videos when configured)
- [ ] Automated tests cover priority order (explicit hint > per-app memory > MIME default > fallback), missing/deleted remembered folders, anonymous callers, and both architectures

## Log

- 2027-01-02T10:36Z started
- 2027-01-02T10:53Z Built on branch kit/t3241-dialog-folder, head 7e14f7e715.
  - Order in apps/files/src/dialogStart.ts (pure), reading and writing in dialogFolders.ts; memory in a table dialog_folders beside the versioned schema (no migration, so no clash with T3208 or T2985).
  - Kit: folders.standard also gives pictures, music and videos where set.
  - Node tests and types pass locally; new window part files-dialog-folder; hosted runs next.
- 2027-01-02T10:53Z Hosted runs started at 7e14f7e715: gh-53287325063 (arm64), gh-53287333946 (x86_64).
- 2027-01-02T11:18Z Done. Branch kit/t3241-dialog-folder, head e32c323e1c, committed and pushed; no run is still going.
  - gh-53287325063 (arm64) and gh-53287333946 (x86_64) at 7e14f7e715: tsc, Files' node tests, standardFolders test, parts files-home, files-drag, launches, show-in-files, app-menus, window-parent passed.
  - The new part files-dialog-folder failed there on its restart step (a wait on a closed window, a fault in the check); fixed in e32c323e1c and green in gh-53289234901 (arm64) and gh-53289533525 (x86_64).
  - UNJUDGED there: the four launches namespace checks and files-drag.gtk, as the job's box cannot decide them.
  - Not done: unit-first (tests/ci/suite.sh unit-first, kit/docs/ci.md) and a workflow run to land on. Next step: run unit-first, then the coordinator's review and landing.
