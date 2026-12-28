---
id: T2069
title: Software — Check a signed catalog import on both Linux targets
status: queued
owner: Apps coordinator
area: apps
created: 2026-12-27
updated: 2026-12-28T12:37Z
blocked: The helper worked in an OS test app. Waiting for Software’s signed package with T516 stage C access to catalog data on both Linux architectures.
parent: T1003
---

## Goal

Follow T1003 and T516 from a clean install. Use the packaged streaming reader on an open local catalog, under the app’s existing access. Keep all reads off the search path. Compare both supported Linux architectures.

Verify the display and search against a known catalog, including the language and developer-package differences in T1721. Close the app mid-import and check its processes and saved rows on return.

## Done when

- [ ] On x86_64 and aarch64, check access, the reader’s memory limit and termination on cancel and app exit, including a partial response.
- [ ] Confirm a complete index survives cancellation, one shared read follows a changed catalog and unchanged sources need no read. Measure the installed cost including the importer and SQLite.

## Log

- 2026-12-27T13:19Z blocked: Waiting for the reader, Kit T2067 and OS T2068 to deliver a signed package with T516 access.
- 2026-12-27T13:22Z The generated catalog in T2070 lets package work proceed independently. The installed import still needs T516 stage C, which waits for T527.
- 2026-12-27T13:56Z Kit accepted the T2067 package interface at 10e282c51 for joint build 42. Pass the cancellation signal to the helper explicitly. Verify the child has ended after cancellation and a worker exit. A worker ending does not guarantee that by itself.
- 2026-12-27T14:37Z OS reports that 9bfb635d2 read a catalog and rejected a truncated one inside a test sandbox on both targets. The reader was 476 KB on x86_64 and 464 KB on arm64.
  - After Kit 42, use the helper and license files from delivery/app-store-catalog-reader.bst. Discovery in the signed Software package and access to the service remain open.
- 2026-12-27T14:47Z Kit confirmed that the reader source at 9bfb635d2 and the helper packaging work are both on the joint branch for 42. Wait for the verified release to try the signed installation.
- 2026-12-27T15:20Z T2106 checked cancellation and replacement with the Mac reader on generated data. The helper exited, incomplete results stayed private and both readers saw one complete refresh.
  - Repeat on both signed Linux builds with a real catalog. Include worker exit, an interrupted stream and the case where the old catalog stays on disk but no longer matches the service.
- 2026-12-27T15:39Z T2112 found that the index test fixture owns the current row writer. When connecting the importer, keep the schema, key and publication transaction together in Software. Run the test against that implementation. T2116 will compare updates with two readers.
- 2026-12-27T16:23Z On the Mac in T2125 the helper exited when its parser worker stopped but stayed in the process table until the app exited. The app collected it promptly when it owned the handle.
  - T2126 checks the nested worker case on Linux. On the installed app, distinguish helper exit from collection and check both the parser and app worker ending.
- 2026-12-27T16:26Z Kit’s launcher starts a JavaScript worker and holds its main thread in host.run. A visible window can stay busy after that worker dies (T062). Without a window the host exits (T809).
  - Test both cases separately. A child left after the last window closes matters for replacing the old sandbox. A zombie under a still-open window has already stopped.
- 2026-12-27T16:29Z T2126 repeated the nested worker case with the checkout reader on Linux arm64. A surviving worker with a live event loop collected its own helper reliably. Ending the owner could leave a zombie even after the helper stopped.
  - Check child disappearance separately from its exit status with the real launcher. Test the visible window and the windowless exit on both targets. The separate worker was a control, not an architecture choice.
- 2026-12-27T17:13Z T2142 supplied a private shared writer and two-reader test. On failure the previous data remained intact. The test caught a partial update with the transaction removed.
  - Hand over only a complete import from the current request after checking the open source, current inventory, branch, architecture, locale and reader format. A valid key alone cannot identify a late result.
- 2026-12-27T17:24Z T2148 connects the T2106 trial reader to the T2142 index writer on generated input. Check the previous reader cannot overwrite the new catalog if the same source returns. The signed package still needs its own run.
- 2026-12-27T17:30Z In T2148 both search readers retained the prior catalog through cancellation at 128 records, truncation after 3,430 records and a failed write. A complete empty catalog removed only its own rows. A stale answer after a newer publication made no change.
  - The trial used the Mac helper on generated input. Confirm delivery of invalidations and actual shutdown of readers under the installed app on both Linux targets.
- 2026-12-27T18:53Z OS T2068 passed the installed test app on ea1fbd859 in 52150532855. The packaged helper returned two records and exited with status 1 on truncated input. Never publish the rows before a successful exit.
  - Kit c8de522f3 or later supplies appHelper. The test app does not provide Software its access to real catalog data. T516 stage C and installation on both architectures remain open.
- 2026-12-27T18:53Z blocked: The helper worked in an OS test app. Waiting for Software’s signed package with T516 stage C access to catalog data on both Linux architectures.
- 2026-12-27T19:03Z T2167 reopened complete catalogs without launching a reader, even when the catalog contained no listings. Commit the completion record and the listings together.
  - Five failed attempts each retried once on restart. Readers and counts came from a private trial with generated catalogs. The storage choice and installed checks remain open.
- 2026-12-27T20:20Z T2188 reproduced a missing catalog on return. Removing only its rows left a completion record that hid 25 results. Retiring both together fixed both removal and replacement in the generated trial.
  - On the installed package, check returning to a previous generation and removing a verified empty catalog. Storage and eviction choices remain open.
- 2026-12-27T20:54Z OS group 14 landed in 8cfe21dde. The launcher supplies the packaged catalog reader through appHelper(). A checkout without a built helper can still return undefined.
  - The signed Software package, access to catalog data in T516 stage C and installed readings on both Linux architectures remain open.
- 2026-12-28T12:22Z T2377 tracks the Kit bindings for T516 stage C. Verify the service supplies one complete marked catalog to Software and replace a catalog during the read. The Store gets no access to the source folder.
- 2026-12-28T12:37Z T508 now passes a compressed example from OS through the native Mac reader to SQLite. Both catalog entries and their icon declarations matched. No source folder was used. A failed publication rolled back both tables. The installed checks remain open.
