---
id: T526
title: Keep distinct Linux filenames separate in Files
status: done
owner: Files cache agent
area: apps
created: 2026-12-22
updated: 2026-12-22T18:05Z
parent: T117
---

## Goal

Files uses the decoded name for row identity, selection and navigation. Two distinct Linux names can decode to the same string. Check this with generated folders before the first version lands.

Preserve every directory entry and its identity through display, selection, opening and SQLite restoration. Keep ordinary names and existing saved state working. Follow D90 and spec 16.

## Done when

- [x] Show the issue or rule it out with generated Linux filenames, including a valid name containing the replacement character.
- [x] Prove each row stays distinct and opens the intended folder before and after restoring selection, without changing normal names.

## Log

- 2026-12-22T15:18Z started
- 2026-12-22T15:19Z Reproduced the collision on Linux arm64 in an isolated in-memory filesystem. Two invalid byte suffixes and a valid replacement character all decoded as the same Note- label. A literal escape name is also present.
- 2026-12-22T15:20Z Three of four distinct Linux names had identical labels. Preserve well-formed labels, use hex for undecodable bytes and disambiguate collisions with a slash marker attached to the invalid label only.
- 2026-12-22T15:20Z checked: Show the issue or rule it out with generated Linux filenames, including a valid name containing the replacement character.
- 2026-12-22T15:21Z Implemented a byte-preserving Linux fallback. The ordinary listing still uses string names. Only a replacement character causes a second enumeration with original bytes.
  - Invalid keys carry hex through the directory cache and JSON state. SQLite paths for those keys use a tagged JSON string in the same column. Labels are separate.
- 2026-12-22T15:22Z Linux arm64 test passed on native temporary storage. Restored five selected directories through SQLite and opened each marker file's parent correctly. Adding and removing a literal escape changed the invalid row’s label while preserving its selection.
- 2026-12-22T15:23Z Signed local 66b038a0 based on 5d80ace8. All 24 Files tests passed on Linux arm64. macOS passed 23 with one Linux-only skip. Type and whitespace checks passed.
  - Linux in-memory storage, 100 samples. Preloaded child lookup p50/p95 0.17 and 0.71 microseconds. Home plus resubscribe 1.00 and 5.04. No window timing.
  - The title uses available parent metadata or an escaped basename without a parent read. A mounted-window check belongs to T484.
- 2026-12-22T15:23Z checked: Prove each row stays distinct and opens the intended folder before and after restoring selection, without changing normal names.
- 2026-12-22T15:24Z The combined Linux check hit EEXIST creating a second generated name on a shared FUSE mount. The Files agent confirmed that Python and Node both read back the replacement character for a raw byte there.
  - Retesting that fixture on a native in-memory Linux filesystem. The first standalone Linux test already passed there.
- 2026-12-22T15:26Z Verified the native Linux window run on a4099354. All four names had distinct labels and keys. Each opened its own marker, and Back preserved the selected entry. The app branch still awaits shared Table integration and workflow verification.
- 2026-12-22T16:59Z blocked: The byte-name fixes are included in d2165f81. Waiting for the T484 workflow and landing on main.
- 2026-12-22T17:59Z unblocked: Merged to main at 02a85204 after all jobs passed in 51116698218, including the x86_64 retry. Checking a clean install of that commit.
- 2026-12-22T18:05Z Inspected the mounted Files check on main. Four colliding names had distinct labels and each opened the intended marker. Back restored its selected row. The separate five-name SQLite test also passed on Linux native storage.
- 2026-12-22T18:05Z done

## Result

Distinct byte names now survive selection, navigation and SQLite restoration at 02a85204. Verified on a native Linux filesystem. A Mac-backed test mount can translate filenames before they reach Files.
