---
id: T2069
title: Software — Check a signed catalog import on both Linux targets
status: done
owner: apps-coordinator
area: apps
created: 2026-12-27
updated: 2026-12-31T07:00Z
parent: T1003
---

## Goal

Follow T1003 and T516 from a clean install. Use the packaged streaming reader on an open local catalog, under the app’s existing access. Keep all reads off the search path. Compare both supported Linux architectures.

Verify the display and search against a known catalog, including the language and developer-package differences in T1721. Close the app mid-import and check its processes and saved rows on return.

## Done when

- [x] On x86_64 and aarch64, check access, the reader’s memory limit and termination on cancel and app exit, including a partial response.
- [x] Confirm a complete index survives cancellation, one shared read follows a changed catalog and unchanged sources need no read. Measure the installed cost including the importer and SQLite.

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
- 2026-12-28T12:51Z OS specified xdg-run/rouge-apps/apps:ro for the signed Software manifest. Check that the socket works with this exact grant and that no folder grant is needed. Exercise a Busy reply for List and the limit of two Watch calls during a real import. OS has not yet tested this grant in Software.
- 2026-12-28T14:14Z The catalog client T2377 landed in Kit 60 at 720176b4a. Still need T516 stage C and the signed Software package before measuring a live import.
- 2026-12-28T14:24Z Kit 709d55482 writes Wayland and DRI access into a Flatpak. T516 also requires Software to request xdg-run/rouge-apps/apps:ro in the package metadata.
  - The image grant covers that socket only. Checking the actual package and helper in a hosted trial while the signed install remains blocked.
- 2026-12-28T14:24Z The package writer declares Wayland and DRI. The service also expects a request for its one read-only socket in Software’s metadata. Asked OS and Kit which step will add it before signing. No change to other apps.
- 2026-12-28T14:26Z OS and Kit agreed to use T2400 for the socket declaration, checked by the packaging tool. T516 allows List, Watch, Text and Art only. The first signed trial must omit Access as well as Look and the operations that change apps.
- 2026-12-28T14:27Z Hosted run 52314754350 built Software for Linux arm64 at 709d55482. All 12 reader tests passed against the executable inside the package.
  - The locked release build passed the OS library check. All 13 compiled crates had license texts. The SVG matched and the OS tools made the 64 and 128 pixel icons and a sample catalog entry.
  - This used the hosted toolchain and a trial framework declaration for Platform 26.08. Only Wayland and DRI were requested. T2400 is needed for the service socket. The signed installation and live catalog checks on both architectures remain open.
- 2026-12-28T14:34Z Repeated on 4bfac35df. In arm64 run 52316170987 the unsigned package occupied 1,170,192 bytes before installation. Its reader passed all 12 tests. I opened the packaged bundle with the helper on Linux, without the service. Its 1024 × 724 and 640 × 360 pictures matched both earlier drawings byte for byte. This used the trial framework and no socket declaration.
  - T2400 now has a testable branch with the request for the socket.
- 2026-12-28T14:36Z I packaged the same reader with T2400 from 92dc47e12. The entire metadata changed by one line, requesting only the apps service’s read-only socket. For a trial app ID the socket request was absent in both the metadata and packaged declaration. This checks what is requested, not what the installed image grants.
- 2026-12-28T15:03Z Both trial packages with the T2400 socket change declare follows-shortcut-key=true as required by Kit T1796. Use a freshly built package for the installed check.
  - The launcher change in T2404 agrees with T527 and the T515 image design. Verify the name, icon and launched copy of Software from the image installation. The launcher checks so far used fixtures. The signed app still needs T2397 and the T516 service.
- 2026-12-28T15:36Z OS reports all 11 F31 checks passed in a VM using image 17 with the T516 service and files added for the trial. The trial read 24 small pictures in about 10 ms and 8 MiB of text in 220 to 360 ms.
  - The signed Software app still needs the installed service and socket grant. Verify both processor types with the actual T2397 package.
- 2026-12-28T17:34Z Verified the catalog reader on main (T2377, Kit 60) and the packaged app declaration and launcher support (T2400 and T2404, Kit 63). Software requests the read-only apps service socket. The image supplies the grant.
  - T515 reports that image run 52339330723 stopped before tests on both architectures. T2397 still needs the image installation and the T516 grant before the signed catalog import can be measured.
- 2026-12-28T17:39Z Checked the image 20 branch at edfbc9e93. The read-only socket in the image grant matches the packaged declaration. T516 limits Software to List, Watch, Text and Art. The branch is still in testing. T2397 must deliver the signed app before checking the actual grant on both architectures.
- 2026-12-30T04:29Z The service has allowed catalog reads since c679471ad, checked in F31 with a stand-in. The signed Software app itself needs T2397. The new reader passed its separate release cases on both architectures in T2707.
- 2026-12-30T04:29Z blocked: Waiting for the real signed Software package from T2397 in the image installation (T515). Check the existing read grant on arm64 and x86_64 as soon as the package is there.
- 2026-12-31T04:51Z unblocked: OS closed T2397 at 04:34 UTC. The package and reader are now in the image on both architectures. Check the existing installed evidence first.
- 2026-12-31T04:51Z started: Trace the actual signed Software and catalog service in the installed checks. Identify the remaining import trials for the x86_64 TEST guest and arm64.
- 2026-12-31T04:52Z I read the installed x86_64 Software evidence from TEST run 52833758607. G7 opened the image’s own com.rougeos.Store on Platform 26.08. Its only filesystem grant was the read-only apps service socket. Search showed Aardvark Reader and its icon. T851 also reopened the app on the same inventory.
  - The 20 seconds covered the whole Software part with a prefetched catalog. This gives no import timing or memory measurement. Between f148979be1 and c21330eeac, only the permission display and its tests changed inside Software.
- 2026-12-31T04:52Z Traced image 35 to Kit c21330eeac and the G7 local signed source. Preparing an x86_64 trial that observes the installed reader, the SQLite cache and the search window through a catalog change.
- 2026-12-31T04:53Z The earlier 16 KiB arm64 guest recorded the signed Store on Platform 26.08 with only the read-only service socket. The old catalog picture check failed there. Rechecking the corrected search with the packaged app in a separate arm64 TEST guest. Preparing a disposable x86_64 trial to observe import, cancellation and a second search.
- 2026-12-31T04:53Z Verified image 33 from main run 52864449733 at c7b8a5e273 on arm64. Software and the catalog helper both pin f148979be1.
  - Preparing a separate TEST disk for G7. Two T2785 trials hold 3,072 of the shared 4,096 MB and another is queued.
- 2026-12-31T04:56Z The x86_64 trial now prepares two signed local catalogs with 3,430 expected search rows each. It compares the active source and catalog marks with the app’s SQLite cache.
  - A separate close experiment pauses only the guest reader after output has begun. It checks the old rows after exit and a complete replacement on restart.
- 2026-12-31T04:56Z The 3.79 GB arm64 download reached 45% in three minutes. G7 on main includes fa0069bbb9, which searches for Aardvark by name, and one newer Cosmos check that runs after Software.
- 2026-12-31T04:58Z Both x86_64 commands passed shell and Python syntax checks and the public job filters. Both generated catalogs matched 3,430 expected listings in mock SQLite copies using the pinned schema.
  - No VM was started. Installed measurements and arm64 remain open.
- 2026-12-31T04:58Z I verified the image 33 x86_64 TEST artifact at c7b8a5e273, the base/joint-35 helper revision c042363850 and both generated catalogs. Hosted trial 52905119993 started at 04:58 UTC. Allow about twelve minutes for the disposable VM and catalog comparison, then ten more before checking with OS.
- 2026-12-31T05:01Z The download matched GitHub’s checksum in 345 seconds. Disk preparation has waited 90 seconds for the shared build slot. One other trial still uses 1,536 MB of the VM allowance.
- 2026-12-31T05:03Z Four minutes into the build slot wait, T2785 also has two running VMs and a third queued. The fallback TEST disk matches the current recipe. Keeping the main image deadline of 05:17 UTC and checking disk space.
- 2026-12-31T05:08Z The arm64 disk build started at 05:08:48 UTC after about nine minutes in the shared queue. Keeping the first boot separate from the other tests.
- 2026-12-31T05:14Z Installed x86_64 TEST run 52905119993 passed on image 33 from main. I checked both editions of the signed local catalog and the cache. The only filesystem grant was the read-only apps socket.
  - For 3,430 entries, I measured 177 ms from the reader opening through the completed SQLite copy, including sampling. The reader was visible for 49 ms, with 2,624 KiB peak observed, 64 MiB address limit and 5 CPU seconds. The whole app reached 212,552 KiB. The database and write log were 4,096 and 3,275,432 bytes.
  - The changed catalog launched one reader. Searches and a fresh launch opened the unchanged catalog zero times. Aardvark Reader and its icon appeared with each new summary. Queries without a match showed Catalog Unavailable because other sources were offline.
- 2026-12-31T05:14Z In the separate close trial, the guest paused the reader after 24,458 output bytes while most of the second catalog was unread. Closing Software removed that process within 595 ms of the pause. The previous index kept its full digest. One reader on restart replaced it with all 3,430 entries.
  - This tests closing the installed app during a partial read. Independent cancellation with the app open, concurrent readers, a second locale and the equivalent arm64 measurements remain open.
- 2026-12-31T05:14Z Arm64 image 33 is ready after 1,204 seconds including the shared queue. The VM tool declined its first start because T2785 already needs the shared memory. Waiting for room before booting and running G7.
- 2026-12-31T05:19Z After five minutes waiting for VM room, the first boot started at 05:19 UTC with 2,048 MB. G7 accepts the same allowance alongside the remaining 1,536 MB trial.
- 2026-12-31T05:21Z The first boot reached the console in 95.9 seconds and SSH in 101 seconds, then shut down. G7 from b32ffd4860 queued for 2,048 MB at 05:21 UTC behind two 1,536 MB trials.
- 2026-12-31T05:23Z G7 started after 16 seconds in the VM queue. Sign-in exceeded the desktop timing limit. Checking the Software results independently.
- 2026-12-31T05:32Z The full arm64 desktop check measures access and search. For the remaining import timings and close trial, prepare a separate command that uses the same two catalogs and the regular Mac VM memory queue. No second VM while the OS trial needs the slot.
- 2026-12-31T05:33Z OS confirmed both trials fit beside the remaining 1,536 MB VM. Reuse the 2,048 MB slot for the changed-catalog and exit trial once G7 stops. Leave the image separate from both trials through disposable copies.
- 2026-12-31T05:33Z The Mac VM tool can run the installed import check in a private callback with the standard memory queue and disposable disk. The arm64 copy must switch both AppStream branches, the watched file and the cache key, and use x86_64 for the foreign entry.
- 2026-12-31T05:33Z G7 reached the launcher after about 12 minutes. The private disk will stay stopped after this run for the separate import measurement.
- 2026-12-31T05:35Z The private arm64 import command passed syntax and comparison checks against the x86 trial. The Store, helper, host and framework in image 33 all pin f148979be1. No VM started during preparation.
- 2026-12-31T05:38Z The importer drops a read when the inventory becomes stale. Search changes do not cancel it. To exercise cancellation with the window open, prepare a separate x86_64 guest check that interrupts the disposable account’s catalog service during partial output, then restores the service and checks the same window. Only the permission page differs between the two Software revisions.
- 2026-12-31T05:39Z Software receives one socket by file name. Replacing it could leave a running app bound to an old socket. The new trial will stop the guest account’s service while keeping its socket active.
- 2026-12-31T05:39Z I inspected the arm64 Software window. Searching for aardvark returned one app, Aardvark Reader, with its magenta icon, the description “Stands in for a catalogue” and the source “A test source”.
- 2026-12-31T05:41Z The open-window command now samples the guest service and the same window and Flatpak instance. It copies the cache after the paused reader disappears and before asking the service to start again.
  - The live socket can start the service early. The trial records whether the service was inactive at each sample and requires the old digest before a replacement reader.
- 2026-12-31T05:41Z The desktop VM stopped. Starting the 2,048 MB arm64 import and exit check on a fresh overlay of the same stopped image at 05:41 UTC. Allow 12 minutes for preflight and queue and 22 minutes for the guest including the ten-minute margin.
- 2026-12-31T05:42Z G7 stopped at 05:41 UTC after 1,210 seconds. I read the results. Software passed all three checks and G34 passed. I saw one result, with the right summary and icon. G7 failed the top bar count and a newer Cosmos check. G46 also failed. Sent the details to OS.
  - The next test matched the sealed image and queued behind two 1,536 MB trials.
- 2026-12-31T05:42Z The open-window trial passed offline checks for image 33 and 35 commands. Both mock SQLite copies matched all 3,430 expected rows. Setup matches the earlier x86_64 trial.
  - No VM or job was started. The installed cancellation and recovery checks await the coordinator’s run.
- 2026-12-31T05:42Z All five Software checks passed on arm64 image 33. Search showed 1,664 magenta pixels from zero. The installed com.rougeos.Store used Platform 26.08 with Wayland, DRI and only xdg-run/rouge-apps/apps:ro for files.
  - G7 fetched the signed one-entry source in advance. Its 21 seconds include setup and cleanup. Import duration, memory, cancellation and cache behavior still need a separate trial.
  - The full 1,210-second run failed unrelated G7 shell and Cosmos checks and G46. The VM stopped and the Software picture and results are saved.
- 2026-12-31T05:42Z The five Software checks passed on arm64, including the read-only socket grant and removal of the test source. The 21 seconds included setup and cleanup. OS is comparing the desktop and link results against image 34.
  - For the separate open-window check, I verified that both image versions have the same importer and Watch logic. Hosted x86_64 run 52910433658 began on image 33 at 05:42 UTC. Allow the prior 14 minutes plus ten, until 06:06 UTC. Use a normal stop and start of the disposable account’s service, keeping its socket active.
- 2026-12-31T05:45Z The arm64 import check has waited three minutes. OS confirmed T2069 is next when one of the two 1,536 MB guests stops. The queue deadline is 05:53 UTC. The x86_64 hosted job is independent.
- 2026-12-31T05:50Z The arm64 trial started around 05:50 UTC after about 8 minutes 40 seconds in the shared queue. Preflight confirmed the image matches the sealed disk. The command stops after 22 minutes. The other trial can still use 1,536 MB.
- 2026-12-31T05:53Z OS reports G7, G8, G34 and G46 all passed with these checks in the image 34 main run 52900441777. Keep the image 33 failures separate. Use image 34 or later for new desktop checks.
- 2026-12-31T05:55Z x86_64 image 33 run 52910433658 passed in 604 seconds after 43 seconds of preparation. I checked the app instance and window, pictures, file openings and cache digests. All five checks of the stopped service and its return used the same socket.
  - The reader had written 16,268 bytes when paused. It exited 13 ms after the request to stop the account service, 371 ms after the pause. The complete prior 3,430-row index remained while the service was inactive. After restart one replacement reader updated the same focused window from the juniper to the willow edition. No catalog opened on unchanged search or relaunch.
  - For the regular change the observed helper ran for 59 ms. The interval from opening the helper to copying the finished SQLite index was 236 ms, including observation. The reader peaked at 2,624 KiB observed. The app reached 221,208 KiB.
- 2026-12-31T05:55Z OS requests image 34 for cancellation while Software stays open. Use run 52900441777 and keep the x86 trial’s interruption and identity checks. Prepare a fresh disk separately. Return the current VM slot to OS before starting any further VM.
- 2026-12-31T05:56Z Verified image 34 on main at 7ce0fed8bb, artifact 18305312400 from base run 52900441777. The arm64 image and lint passed. The full run is still in progress.
  - Preparing the separate 32 GiB disk without booting. Allow 20 minutes plus ten, until 06:26 UTC.
- 2026-12-31T05:56Z The 4 KiB arm64 VM finished in 363 seconds on image 33. I read the pictures, index counts, digests and sampled limits and returned its memory slot to OS. One changed source started one reader. The helper ran for 78 ms observed at 2,032 KiB peak under the 64 MiB and five CPU second limits. Opening through completed SQLite copy took 345 ms including sampling. The app then showed 212,348 KiB peak. The database and write log were 4,096 and 3,296,032 bytes.
  - After 16,262 output bytes we paused the reader and closed Software. The reader ended 636 ms after the pause. The complete previous 3,430 rows survived unchanged and one replacement reader loaded all 3,430 new listings on reopen. The new summary appeared with the same icon. Searches and unchanged relaunch never opened the catalog.
  - The generated English case excludes a different language and an untyped developer entry. A second locale remains untested. The independent cancellation check while the app stays open on arm64 is next.
- 2026-12-31T05:59Z The 3.79 GB arm64 image 34 download reached 79% in just over three minutes. The disk build has yet to take the shared slot.
- 2026-12-31T06:02Z The arm64 image 34 download and extraction took 322 seconds. The checksum, artifact ID and commit matched GitHub. Disk preparation requested the shared build slot at 06:02 UTC.
- 2026-12-31T06:05Z Arm64 image 34 has waited three minutes for the single build slot. Base run 52900441777 is on its second attempt. The disk deadline remains 06:26 UTC.
- 2026-12-31T06:07Z The arm64 image 34 disk build started around 06:07:33 UTC after about 5½ minutes in the shared queue.
- 2026-12-31T06:11Z Loading image 34 for arm64 took 72 seconds and sealing took 170. The disk installer is running.
- 2026-12-31T06:13Z The disk is ready. Requested the agreed 2,048 MB slot from OS for first boot and the installed service interruption check on image 34.
- 2026-12-31T06:13Z Arm64 image 34 disk ready at 06:13 UTC in 1,021 seconds, including 116 seconds for installation. I verified the 32 GiB standalone disk against the sealed disk metadata and artifact checksum.
  - The VM is stopped and has never booted. The coordinator has the disk for the next trial.
- 2026-12-31T06:15Z The first image 34 boot queued for 2,048 MB at 06:15 UTC behind two OS trials. OS confirmed that the first slot goes to this check. Allow twelve minutes before rechecking the queue. The test uses a second boot with its own disposable copy.
- 2026-12-31T06:16Z First boot completed on image 34. Running the service interruption with the app open using a disposable disk copy. Queue deadline 12 minutes. The previous guest ran for six minutes. The test stops after 17 minutes in the guest.
- 2026-12-31T06:16Z First boot waited 12 seconds in the queue and reached SSH in 27.5 seconds. It stopped. The sealed-disk identity check passed. Another 1,536 MB trial started in the gap, leaving the measurement queued again at 06:16 UTC.
- 2026-12-31T06:19Z The new trial has waited another three minutes for the shared VM allowance. Two 1,536 MB guests leave 1,024 MB free. The next two boots could avoid this second wait if the test could reserve the same slot across first boot and its copy.
- 2026-12-31T07:00Z Image 34 from main run 52900441777 passed on installed arm64 with Software left open. I read the guest measurements, SQLite digests and pictures. The first changed catalog took 273 ms through the completed copy for 3,430 rows. The one reader lived 66 ms and peaked at 2,036 KiB with 64 MiB address space and 5 CPU seconds allowed.
  - The next reader paused with 24,450 bytes in the pipe. It disappeared 9 ms after the service stop request. The old complete digest survived until the service returned. One new reader replaced it, and the original window found willow instead of juniper.
  - The VM stopped after 377 seconds. I saved the 13 pictures and three result files and removed the stopped disk.
- 2026-12-31T07:00Z checked: On x86_64 and aarch64, check access, the reader’s memory limit and termination on cancel and app exit, including a partial response.
- 2026-12-31T07:00Z checked: Confirm a complete index survives cancellation, one shared read follows a changed catalog and unchanged sources need no read. Measure the installed cost including the importer and SQLite.
- 2026-12-31T07:00Z done

## Result

Installed Software passed on both Linux targets using local signed catalogs. Closing the app and stopping the service during separate partial reads both retired the reader and preserved the complete index. A change took one reader. Search and an unchanged relaunch opened no catalogs.

The measured import through SQLite took 177 ms on x86_64 and 273–345 ms on arm64. English search excluded the foreign translation and untyped development package. The installed checks covered one locale and a single window. The arm64 VM had 4 KiB pages.
