---
id: T1288
title: Files — Check Open With against the apps the desktop can actually launch
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T06:48Z
parent: T644
---

## Goal

The installed launcher showed apps it could not start without XDG_DATA_DIRS (Kit T1284). Files uses the desktop list in T968 and a separate handler list in T644. Check whether an installed viewer can go missing or be offered from the wrong location in the same environment.

Use isolated generated desktop entries. Keep real app launches, real defaults and the preview outside this check. Kit owns the lookup fix.

## Done when

- [x] Compare the actual paths that supply the Files app list, its launch action and Open With. Check a viewer in an account export, an image app, a duplicate app ID and a missing export. Exercise the empty environment and the normal search path with generated files only.
- [x] Give Kit a specific expectation for the Open With path. Distinguish a source comparison from a running controller, a recorded launch from a real one and a remote image from local samples. Report any remaining dependency for T644 and T771.

## Log

- 2026-12-24T06:40Z started
- 2026-12-24T06:41Z Found Kit’s 4bd14f384 candidate. The old app list includes Flatpak exports independently of XDG_DATA_DIRS. The launch and Open With readers depend on it. The installed Kit wrapper can also pass a partial list containing the session data folder.
  - Comparing actual folder discovery and handler lookup with a recording recipient in generated folders, then the Files controllers through the public JS calls. No launcher or desktop starts.
- 2026-12-24T06:44Z The isolated Linux reader and recorded delivery reproduced the gap on fe28042be. With the shell environment, five desktop IDs were listed and only one of four eligible PNG viewers was found. Kit 4bd14f384 found all four and the generated saved viewer.
  - With the account export removed, a duplicate ID could instead name the system copy. Checking how a held choice behaves as that changes.
- 2026-12-24T06:47Z Both revisions of the Files controllers and Kit JS calls passed a replay of 20 Linux lookup cases. The candidate found the same four PNG viewers across HOME alone, unset or empty search paths, full exports and the partial wrapper path. After removing the account export it found three and asked for a choice because the saved viewer was missing.
  - A held desktop row was refused after the list changed. With the PNG still selected, a held Open With choice sent the old ID. A unique missing viewer got appMissing. A duplicate ID now delivered to the system copy in the recorder. No app actually ran.
- 2026-12-24T06:47Z checked: Compare the actual paths that supply the Files app list, its launch action and Open With. Check a viewer in an account export, an image app, a duplicate app ID and a missing export. Exercise the empty environment and the normal search path with generated files only.
- 2026-12-24T06:48Z For Kit, fresh startApp, appsForFile, openFile and openFileWith should use the same winning desktop entry for an ID even on a partial search path. Only that entry’s declared types count. A text-only image app stayed ineligible despite a PNG export with its ID.
  - Replay and details in build/t1288/README.md. The local arm64 lookup used generated files, then mounted Files controllers replayed those replies with a recording host. Kit and OS still own real launches on the image.
  - T644 should retire choices when their viewer changes. An ID alone cannot guarantee a particular installation at delivery. T771 still needs the installed check and must not infer removal from a missing row.
- 2026-12-24T06:48Z checked: Give Kit a specific expectation for the Open With path. Distinguish a source comparison from a running controller, a recorded launch from a real one and a remote image from local samples. Report any remaining dependency for T644 and T771.
- 2026-12-24T06:48Z Reran all 20 Linux comparisons with both Files controller revisions. The candidate consistently found four eligible apps, then three after removal. The Files desktop row retired, but the old viewer choice could still name the system copy. Filed T1290 with Kit. The recipient was a recorder.
- 2026-12-24T06:48Z done

## Result

The T1284 candidate made fresh lookup agree across the tested environments. T1290 tracks a changed viewer while the chooser is open. Installed app launch and defaults were outside this generated comparison.
