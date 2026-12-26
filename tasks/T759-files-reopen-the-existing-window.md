---
id: T759
title: Files — Reopen the existing window database with per-app directories
status: done
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T11:26Z
parent: T682
---

## Goal

Check how the Files database and thumbnail cache will use the directories supplied by OS T756 and Kit T757. A change of launch environment must not leave a person with an empty window database.

First try existing and fresh accounts under generated homes. Use an isolated copy of Files and the actual SQLite database. Keep this trial separate from a change to the installed app. Do not invent a fallback to a shared cache.

## Done when

- [x] Reopen two saved windows under the proposed layout and check their folder, sort and exact selections. Switching launch environments must never copy or replace the database.
- [x] Try absent cache and temporary locations, the old session-wide cache and a restored placeholder. Check that window restoration still works and shared directories are untouched.
- [x] Report the minimum Kit interface and any gap in OS provisioning. Separate evidence from generated inputs from checks that require the image. Coordinate any production changes with T756 and T757.

## Log

- 2026-12-23T11:21Z OS is covering installed handlers and fonts after the directory change. This task checks the existing Files database. Use the supported Kit interface when available, keeping generated trial locations separate from production.
- 2026-12-23T11:22Z OS and Kit are checking how a launched program gets its own environment. Private data and cache paths must not carry over from Files to an unrelated app. The OS change waits for T625. The generated database trial can proceed independently.
- 2026-12-23T11:23Z started: Checking the actual Files SQLite path and saved selections under generated legacy and per-app launch environments. Asked Kit T757 for its proposed interface. No new directory discovery logic or live app changes.
- 2026-12-23T11:24Z Kit supplied appFolders() at 407e7c024 on its T757 branch. It checks the existing app-specific data and cache independently. The shared session directories yield no private path. TMPDIR still feeds the ordinary temporary-folder API.
  - The existing Files database path matches the intended layout. Verify a cache that disappears or refuses a write after a successful directory check. The check by itself does not prove snapshot exclusion.
- 2026-12-23T11:24Z Initial continuity check passed in 17 fresh processes over two generated homes using Files at 356f695dd and its actual SQLite store. Each home retained the same database device and inode through the legacy and proposed path. Both window keys, sort directions, folders and exact selections survived.
  - Kit supplied T757 at 407e7c024. Repeating with appFolders itself and a user-owned placeholder that refuses writes.
- 2026-12-23T11:25Z OS confirmed how it plans to handle an account restored from history. Replace the placeholder with a directory excluded from history before launch. If provisioning fails, expose no cache directory. OS will check this on a restored copy. The Files trial will still handle write failure.
- 2026-12-23T11:25Z Kit 407e7c024 appFolders and Files 356f695dd passed in 19 independent Mac processes. Two generated homes each kept one SQLite database and its original inode. Both windows reopened by key with their folder, opposite sorts and exact ordered selections including byte keys, a literal escape and two Unicode spellings. Integrity checks passed. WAL and shared memory stayed beside the database.
  - The shared session cache, another app’s data, absent variables and missing directories gave no usable cache. A user-owned read-only placeholder was returned by Kit, but SQLite rejected the attempted cache open with SQLITE_CANTOPEN. The trial used memory for thumbnails and restored both windows. All shared and unavailable locations remained unchanged.
- 2026-12-23T11:25Z checked: Reopen two saved windows under the proposed layout and check their folder, sort and exact selections. Switching launch environments must never copy or replace the database.
- 2026-12-23T11:25Z checked: Try absent cache and temporary locations, the old session-wide cache and a restored placeholder. Check that window restoration still works and shared directories are untouched.
- 2026-12-23T11:26Z Use Kit appFolders().data only when OS guarantees the app’s existing private data path. The current Files path already matches, so leave openFilesDb unchanged until that guarantee. Avoid any generic XDG data or cache fallback. An absent or failed cache must leave thumbnails only in memory.
  - The final 19-process pass also checked a generated memory item after refusal, the system temporary default when TMPDIR is absent and a missing directory named by TMPDIR. None affected restoration. OS confirmed a restored placeholder will be replaced with an excluded folder or omitted. The actual image, launch inheritance, restore and backup exclusions remain with T756 and T757.
- 2026-12-23T11:26Z checked: Report the minimum Kit interface and any gap in OS provisioning. Separate evidence from generated inputs from checks that require the image. Coordinate any production changes with T756 and T757.
- 2026-12-23T11:26Z Coordinator checked the Files modules against 356f695dd and the Kit directory reader and exports against 407e7c024. All five matched. All 19 process records show two windows and the same database within each generated home.
  - The fixture compared both exact selections, sorted locations, database identity and integrity. In both placeholder cases SQLite refused the cache and the fixture used a memory map. This confirms the fallback approach in the trial only. No production directory switch was made.
- 2026-12-23T11:26Z done

## Result

Verified in 19 isolated macOS processes over two generated homes. Files reused its existing window database through the launch environment changes, preserving both saved windows. The read-only cache test fell back to memory. Proof on main in 083d53720. OS T756 and Kit T757 still own platform provisioning and image checks.
