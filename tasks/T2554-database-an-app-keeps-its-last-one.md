---
id: T2554
title: Database: an app keeps its last one before a change of its shape (D282)
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T14:08Z
---

## Goal

Owner, answering T1868 on 2026-12-29: "Yes to both; […] And yes, it's cheap to keep db backups on migration."

Before a new version of an app changes the shape of its database, it keeps the one it had until the next such change (D282). An older version of the app can then offer to go on with it.

It belongs in the framework's database package, so that no app builds it by itself. What the older version shows the person, and that the two are not merged, is in the decision.

The copy shares on disk what is the same, so it takes little room. That is to be measured on our file system, also for a file in write-ahead log mode.

## Done when

- [x] Before a migration that changes a database's shape, the framework keeps the one it had, and the next such change replaces it
- [x] A full disk or a power cut during the copy leaves the app with a database that opens, shown by a check
- [x] An older version that meets a newer database is told that a copy it can read is there
- [x] Files uses it, with the apps' coordinator

## Log

- 2026-12-29T10:36Z assigned: t2554-keep-database
- 2026-12-29T10:39Z started
- 2026-12-29T10:39Z No migration runner in Kit, apps migrate after LiveDb.open. So the copy is made inside LiveDb.open before the app gets the database, when its version is below shapeVersion (default: newestVersion). No room: the database is not opened for migration; the app is answered noRoom.
- 2026-12-29T10:43Z Built and pushed (52e08f8bc3): keep-before-change, noRoom answer, kept copy named to an older version, kept.test.mjs. Waiting for hosted job gh-52503599992 (checks, faults) and a measurement on the build machine.
- 2026-12-29T10:52Z 52e08f8bc3 checked: gh-52503599992 kept 15/15, 7 of 8 faults seen (the 8th was a syntax error in the fault), suites and typecheck green; gh-52504373245 the 8th fault seen. Shared-block room on btrfs not measured (hosted ext4 and the build machine's fuse cannot share blocks). Files: handle noRoom apart from newer.
- 2026-12-29T10:54Z assigned: kit-coordinator
- 2026-12-29T10:54Z Written on kit/t2554-keep-database (52e08f8bc3) and read by the coordinator. Before a change of shape the database is copied beside itself, whole and flushed, and only then is it opened for the change.
  - Where there is no room for the copy, the database is not opened and nothing in it changes. The desktop's own program then keeps its rows in memory and starts as always.
  - Fifteen tests are green, and eight faults put back were each seen red (gh-52503599992, gh-52504373245).
  - Not measured: how much room a copy takes on our own file system, where it should share its blocks. That needs an image.
  - It joins the 72nd build together with Files' words for a full disk.
- 2026-12-29T10:54Z Apps is checking Files on top of 52e08f8bc3 for desktop 72. Opening a newer database and failing to keep a copy need separate answers. Leave the copy alone on rollback.
- 2026-12-29T10:59Z Files checks every migration through version 7 in one transaction. Version 7 adds a column and a table, so the default copy rule applies. The Linux entry now explains low space or the need for a newer version in a window that will not be restored. Warmup alone draws no window.
  - The local type check and bundle passed. Of 167 launch and window tests, 148 passed locally and 19 need the Linux or native setup. Added a Linux trial with a failed copy, a later successful upgrade and a rollback with a readable previous copy.
- 2026-12-29T10:59Z Signed 9092d9c2af on kit/t2554-files is directly above 52e08f8bc3. Both Files catalogs have all 133 messages, and the six structure checks passed. Running the Files start and restore checks on both Linux architectures.
- 2026-12-29T11:04Z The combined Files tree at f2243c7556 builds with the disk service and all 151 messages in both catalogs. Kit accepted that tree for desktop 72. The hosted trials of startup on 9092d9c2af are 52506123169 and 52506133301.
- 2026-12-29T11:07Z Both hosted runs passed 167 launch and window tests each. The new trial then showed Home on both. A local worker probe confirmed the simulated disk error reached the launcher alone. A CommonJS preload produced ENOSPC in the database worker. Signed 65d2a9cf16 changes the test only, on top of the combined Files tree. Rerunning with disk checks included.
- 2026-12-29T11:13Z On arm64, 52507428574 passed 867 tests and 192 behavior checks at 65d2a9cf16. Read the two startup pictures. Both gave the correct instruction and Quit. Background startup stayed quiet. A simulated full disk left the original bytes intact. The next start kept the old version and saved folder. An incompatible database and its readable backup both stayed unchanged.
- 2026-12-29T11:15Z The x86_64 trial 52507440778 at 65d2a9cf16 passed the same 867 tests and 192 behavior checks as arm64, including six startup and 24 disk cases. The two pictures and two accessibility trees were byte-identical on both architectures. The one macOS-only test passed locally.
  - Sent Kit the combined Files branch and results for desktop 72. The test simulated a full disk at the copy step. Installed checks and physical space measurements remain separate.
- 2026-12-29T11:16Z Files' half is in (65d2a9cf16 on kit/t2554-files-72), read by the coordinator: a full disk has its own words, and the saved windows stay as they are.
  - Apps checked it on both processors, 867 tests and 192 behavior checks each (52507428574, 52507440778).
  - Both halves go into the 72nd build together. A temporary window of Files on a full disk is T2370.
- 2026-12-29T14:08Z checked: Before a migration that changes a database's shape, the framework keeps the one it had, and the next such change replaces it
- 2026-12-29T14:08Z checked: A full disk or a power cut during the copy leaves the app with a database that opens, shown by a check
- 2026-12-29T14:08Z checked: An older version that meets a newer database is told that a copy it can read is there
- 2026-12-29T14:08Z checked: Files uses it, with the apps' coordinator
- 2026-12-29T14:08Z done

## Result

On main with the 72nd desktop build (5d1470103d). The framework keeps an app's database as it was before a change of its shape, and Files uses it.
