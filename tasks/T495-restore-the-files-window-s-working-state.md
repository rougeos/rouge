---
id: T495
title: Restore the Files window’s working state from SQLite
status: done
owner: Files state agent
area: apps
created: 2026-12-22
updated: 2026-12-22T18:05Z
parent: T117
---

## Goal

Keep the folder, selected entries and sorting for each window across restarts. Use a stable window key and saved facts. The directory cache remains the source for current file listings.

Build the storage and test it against fixtures separately from the preview design. See D501, spec 10 and Kit T423.

## Done when

- [x] Two windows reopened in reverse order recover their own data. Retire a closed window without forgetting one that quit.
- [x] Show an edit is available immediately after commit. Verify rollback, reopening after interruption, and safe handling of unavailable folders and newer schemas.
- [x] Integrate with the actual app after the relevant design and Kit work. Check the result on main.

## Log

- 2026-12-22T13:35Z started
- 2026-12-22T13:36Z The current window tracks a Home-relative path, selected names and Name sort direction. Using one SQLite row per open window with a stable key. The folder cache still decides which selected names exist. The current Kit live query package supplies transactions and synchronous notifications.
- 2026-12-22T13:37Z Five tests passed on generated SQLite databases, including a process killed before and after commit. Two windows recover in reverse order. A missing folder preserves its own state, while missing names disappear from the visible selection. Checking rollback and live reader identity across turns.
- 2026-12-22T13:38Z Reported the LiveDb rollback case to Kit under T509. Existing readers outside the transaction work, so the app layer can continue.
- 2026-12-22T13:38Z T509 reproduction with Kit’s public API. Start with const db = await LiveDb.open(':memory:') and db.run('CREATE TABLE t (v TEXT)', [], ['t']). Use const read = () => db.current(db.entry('SELECT v FROM t', [], ['t'])).
  - Run try { db.transaction(() => { db.run("INSERT INTO t VALUES ('test')", [], ['t']); read(); throw Error('cancel'); }); } catch {}
  - Immediately afterward db.get('SELECT v FROM t') is undefined but read() still returns the tentative row until the next microtask. The first read happened during the transaction. A preexisting subscriber works.
  - Files reads the current SQLite row, memoizes only its immutable decoding and starts its live subscription outside the write. The new same-turn rollback test passes.
- 2026-12-22T13:38Z Signed c6f2efb3 on kit/files-state. All 15 nonvisual Files tests passed on macOS, including six window state tests. Strict ES2023 TypeScript and the workspace lock check passed. Confirmed the minimal T509 reproduction.
  - No real window, placement, power-loss test, push or CI. The third item remains for integration after design and Kit work.
- 2026-12-22T13:38Z checked: Two windows reopened in reverse order recover their own data. Retire a closed window without forgetting one that quit.
- 2026-12-22T13:38Z checked: Show an edit is available immediately after commit. Verify rollback, reopening after interruption, and safe handling of unavailable folders and newer schemas.
- 2026-12-22T13:39Z The data model is ready for a controller, with explicit window identity. Asked OS for the image app’s storage convention and Kit for its key handoff. Do not infer which window to restore from launch order.
- 2026-12-22T13:39Z Wiring a startup-injected LiveDb and explicit key to the Files controller. Kit reports the last window closing separately from quitting or session end. The launcher has no storage or key convention yet.
- 2026-12-22T13:40Z OS confirmed the app’s own data directory is under apps/<id>/data in the user’s encrypted folder. Kit confirmed an explicit window key is reserved for future launch support. Until then, only a caller supplying that key can restore a specific window.
- 2026-12-22T13:41Z The window controller now owns the saved folder, selection and sort. Back, forward and search remain transient. The OS team confirmed the app-private data folder. Adding that Linux startup default while keeping the preview isolated.
- 2026-12-22T13:42Z Signed 2c9dc334 on kit/files-state. Linux startup opens the private Files database, creates a fresh key by default and can take an exact restore key. The preview uses a fake controller. Only closing the last window retires its key. Quit or session end preserves it.
  - All 18 nonvisual Files tests passed on macOS. The controller rendered with no SQLite reads after binding. The first subscriber saw both windows’ committed views. Generated fixtures checked the private directory mode and restart behavior. Strict ES2023 typecheck passed on all Files sources.
  - No real launch, display check, push or CI. Kit session handoff and placement remain open, as does integration with the design and main.
- 2026-12-22T13:42Z On Linux arm64 at 2c9dc334 all nine cache tests passed. The state suite stopped before testing because the shared workspace only has the macOS esbuild binary. Looking for a matching preinstalled Linux binary.
- 2026-12-22T13:43Z All 18 tests passed in 4.44 s on Linux arm64 with Node 24.22.3 at 2c9dc334. Same behavior as macOS, including the test renderer deprecation warning. Used a disposable Linux esbuild 0.28.2 binary after verifying its archive against the workspace lockfile. No installation, source changes or fixtures left behind.
- 2026-12-22T13:43Z Integrated into kit/files-window. The preview fixture is unchanged. Automatic rebinding to restored windows needs Kit T423 and T426. Actual app verification follows the T484 design round.
- 2026-12-22T15:12Z Reviewed the Files commit at 47680d6e. Reported the missing ancestor-watch case, a pending refresh that can show stale rows on entry, and repeated row reconstruction to the Files agent. Source review only.
- 2026-12-22T15:13Z Sent the coordinator the proposed T486 handoff. Keep one process cache and bind a fresh window only on activation. Restoring an exact key still needs Kit.
  - The benchmark should check the first presented row names and count after a change with no window. The existing benchmark measures cache access.
  - Also flagged Linux filenames whose decoded labels collide as a selection and navigation case.
- 2026-12-22T15:44Z The owner, 2026-12-22, answering T528 about the app namespace
  - “For now: com.rougeos”
  - D227 names com.rougeos.Files. Align the app id, SQLite directory and test before landing. The previous development id has only been tested against generated folders.
- 2026-12-22T15:45Z Read T528’s answer and D227 naming. Updating Files on kit/files-window with the com.rougeos.Files manifest and private storage path, with normal and explicit-key fixture checks. No migration.
- 2026-12-22T15:47Z Signed 66963f2d on kit/files-window changes the id and private path to com.rougeos.Files. In a generated Home both fresh launch and explicit restore matched SQLite’s actual open file against the manifest id, with only the new private location created.
  - A separate fixture with old development data preserved the old bytes and directory contents after both opens. Workspace type checking and 25 local tests passed, one Linux-only test skipped. Kit still emits an advisory about the old namespace until T533. The bundle builds.
- 2026-12-22T16:26Z Kit reports the live-query rollback repair T509 on main at 1f3eed42. The Files app uses the same API. Recheck the failed-transaction case with that version during the shared Table integration.
- 2026-12-22T17:00Z Confirmed the T509 repair is an ancestor of 60b35564. The 25 applicable Files unit checks passed after the merge, including the failed first transaction and rollback cases. A check from main is still outstanding.
- 2026-12-22T17:00Z blocked: The remaining check needs the Files app on main after T484.
- 2026-12-22T17:59Z unblocked: Merged to main at 02a85204 after all jobs passed in 51116698218, including the x86_64 retry. Checking a clean install of that commit.
- 2026-12-22T18:00Z Verified all 26 unit checks on arm64 Linux at 02a85204 after a clean install. Two windows reopened in reverse order, rollback and a failed first transaction preserved the saved view, and a killed process restored its last committed change.
- 2026-12-22T18:05Z checked: Integrate with the actual app after the relevant design and Kit work. Check the result on main.
- 2026-12-22T18:05Z done

## Result

The Files window database is on main at 02a85204. On Linux I checked that session end preserved the selected file and descending order, a fresh launch used a separate key, and closing that window retired only its own key. SQLite integrity passed.
Explicit restore keys work in tests. Relaunch into a saved window by the desktop still needs T423 and T426.
