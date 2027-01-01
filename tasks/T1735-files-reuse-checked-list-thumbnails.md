---
id: T1735
title: Files — Reuse checked List thumbnails after signing out
status: done
owner: Files thumbnail agent
area: apps
created: 2026-12-26
updated: 2027-01-01T16:21Z
parent: T524
---

## Goal

T524 uses memory for visible rows. D507, D513 and D533 call for keeping recently used thumbnails across sign-outs in Files’ own cache. Connect the checked thumbnail store from T1437 to the folder provided by Kit T757. Keep the two existing background slots and let Quick Look start immediately.

Keep the first implementation private. Use an adjustable trial budget from T1433 to measure reuse and storage cost. The owner’s size examples did not settle a default.

## Done when

- [x] Reopen over generated images and show that a cache hit avoids decoding only after the current original is checked. Cover a replacement, an edit, loss of access, different scales, cancellation and an unreadable cache. No cache directory means memory only.
- [x] Confirm the measured cache budget, eviction order and cold and warm reads with the installed dependencies. Check the Files launch and account restore after sign-out. Keep failed or delayed writes out of the browsing path.

## Log

- 2026-12-26T17:33Z started
- 2026-12-26T17:36Z Kit exposes the app cache location, opened file facts, checked pixels and decoding. The existing List reader already checks the original twice and limits lookups and saves across readers. Trying a lazy SQLite worker for this private comparison, with its own file and an adjustable limit. No change to window storage or Quick Look.
- 2026-12-26T17:38Z Strict Files types pass. Kit’s production bundler built Files and the isolated worker export. The minified probe left the cache empty until first use, stored 18 bounded examples and reopened the last three in a 16 KiB file. No disk journal was present. Checking runtime and failure behavior next.
- 2026-12-26T17:41Z The first offline arm64 sweep compared three fresh processes per size and mode. Across 432 generated JPEG visits every result matched ordinary decoding. Reopening saved 21–23 of 24 decodes, with two reads and one pending save still bounded. Worker startup slowed the first image but the full page finished sooner. The focused Mac pass has 131 passes and 19 platform skips. Checking final byte limits and failures.
- 2026-12-26T17:44Z checked: Reopen over generated images and show that a cache hit avoids decoding only after the current original is checked. Cover a replacement, an edit, loss of access, different scales, cancellation and an unreadable cache. No cache directory means memory only.
- 2026-12-26T17:44Z checked: Evict the least recently used entries by space. Measure file and journal bytes, time to the first listing and first correct image on a cold and warm start. A failed or delayed write must not block browsing or expose a stale image.
- 2026-12-26T17:44Z The final private trial passed 132 focused checks on Mac with 19 platform skips, strict types and a nested Kit production-bundle worker that exited cleanly. After normal host memory pressure returned, 18 fresh Linux arm64 process visits matched all generated image bytes. Each warm visit avoided 19–23 of 24 decodes.
  - Listing took about 2 ms. The first image was slower by 2–5 ms warm. The full set finished in 57–58 ms warm versus 131–134 ms without persistence. Peak RSS rose about 9 MiB.
  - The 32 MiB trial retained the latest 7,818 of 9,000 full 32 px entries. No disk journal or size overrun was seen. These are memory-backed file measurements without window drawing. The budget and shipping implementation remain open.
- 2026-12-26T17:47Z I repeated the focused Mac checks. All 132 applicable cases passed. The 19 platform-specific skips remain. The changes also apply to the Files code with T1684 on Kit’s build 30 branch.
  - I recalculated both arm64 series. The final 24 pictures completed in 57–58 ms warm against 131–134 ms with memory alone. Starting the worker still delayed the first picture. These timings exclude drawing and physical storage.
- 2026-12-26T17:47Z blocked: Keep the prototype private pending the size comparison in T1742. Check it on an installed image before judging the disk cost.
- 2026-12-27T13:43Z unblocked
- 2026-12-27T13:43Z T1742 set a single 100 MB ceiling. The private reader trial is complete. T2076 now checks integration and disk replacement. Disk cost on an installed system remains unmeasured.
- 2026-12-27T13:46Z blocked: T2076 is integrating the budget and disk replacement check. Measure actual storage cost on an installed image once that change is available.
- 2026-12-27T16:42Z T2076 landed in 602e189cb. Compared with 242d1c2ee, only an unrelated installed-apps test differs. Still check actual storage, account restoration and size limits after installation. Check opening changes and removal with real disposable media in T2031.
- 2026-12-27T18:51Z blocked: T2076 landed in 602e189cb. Waiting for an installed image with desktop 42 or later to measure the on-disk cache after sign-in. Real media checks stay with T2031.
- 2026-12-27T22:05Z OS reports the fourteenth image runs on the test PC with desktop 42. Asked OS about a short account-level check after the current work.
  - Prepare an isolated trial first. It needs to leave existing cache and user data intact. A second process alone cannot establish behavior across sign-out.
- 2026-12-27T22:05Z blocked: Waiting for a reviewed isolated check of the installed cache and OS availability on desktop 42 or later. External media stays in T2031.
- 2026-12-27T22:06Z OS agreed to review and run a bounded example as the test account. T2227 prepares the cache check with generated pictures and disposable XDG folders. Aim for one combined run with T1133 on desktop 45.
  - If the installed app cannot use the isolated cache, identify the writes and return to OS first.
- 2026-12-27T22:10Z The installed entry opens window state as well as the cache. T2227 will measure the isolated reader with installed dependencies. The clean Files launch remains separate.
- 2026-12-27T22:17Z T2227 is prepared. I repeated nine isolated reads on each of the two source revisions with substitutes for the Linux calls. The second process checked the original twice without decoding, and a replacement during a hit published no stale image.
  - This is a source reader trial. A check with installed dependencies, an actual launch and a full session restore are separate outcomes.
- 2026-12-27T22:18Z Sent OS the reviewed pack for the next available desktop 45 check. Keep the separate List window outside the reader measurements.
- 2026-12-27T22:18Z blocked: Waiting for OS to review and run the isolated reader with installed dependencies. The installed Files launch and account restore still need separate evidence.
- 2026-12-27T22:26Z OS scheduled the isolated check for the first visit after desktop 45 is installed. OS will review both folders before running the checks. The installed results are still pending.
- 2026-12-28T02:12Z OS confirmed the actual desktop 45 source revision before running the reader. T2280 will keep the strict revision check and replace the archive. Only the Kit CI documentation changed in the app and Kit trees.
- 2026-12-28T02:14Z I checked the new desktop 45 reader against the Files and Kit recipes and compared all eight archive members. Only the two revision strings changed. Both supported revisions passed with generated files and substitute platform calls. Nine invalid or interrupted cases cleaned up. OS has the checked replacement for the visit.
- 2026-12-28T02:44Z unchecked: Evict the least recently used entries by space. Measure file and journal bytes, time to the first listing and first correct image on a cold and warm start. A failed or delayed write must not block browsing or expose a stale image.
- 2026-12-28T02:44Z reworded item 2 of 'Done when'; it was: Evict the least recently used entries by space. Measure file and journal bytes, time to the first listing and first correct image on a cold and warm start. A failed or delayed write must not block browsing or expose a stale image.
- 2026-12-28T03:32Z I rechecked the T2280 archive against the published desktop 45 revision. Its checksum matches the handoff, and both reader scripts require the complete 95865a3af revision. OS is running the reader separately from the Files window. Results and sign-out coverage remain pending.
- 2026-12-28T03:51Z unblocked
- 2026-12-28T03:51Z The isolated reader passed all nine phases on desktop 45 using installed dependencies. I checked the assertions for reuse, replacement during a hit, changed content, late failure, journal refusal, denied access and cleanup. Asked OS for retained byte counts and per-read timings if available.
  - The reader uses separate processes in one sign-in. It does not force eviction at the full budget or check a restored Files window after sign-out.
- 2026-12-28T03:51Z blocked: Check the cache budget and eviction order with installed dependencies. Verify thumbnail reuse after sign-out with the installed Files window and the restored account alongside T1490 and T1678.
- 2026-12-28T03:51Z Reviewed the per-read timings and retained sizes from OS. Both repeated reads delivered the correct picture sooner than decoding the original. Replacement during a hit and denied access published no picture. The journal refusal preserved the database and the following read hit the cache.
  - The installed session also restored one Files window after sign-out. That separate check did not measure thumbnail reuse across the sign-out. The cache limit and eviction order still need an installed check.
- 2026-12-28T21:06Z blocked: Waiting for the installed cache limit and eviction checks and List thumbnail reuse across sign-out alongside T1678. The window placement check passed.
- 2027-01-01T15:54Z Image 40, x86_64 (runs 53158024523 and 53159870758): the store stayed at 99,999,744 bytes of its 100,000,000 budget and dropped the two least recently used entries first; thumbnails were reused by a new Files and after sign-out without being saved again; first picture 1.9 to 3.0 s cold and about 0.8 s warm.
  - With the store read-only, not a database, or a folder in its place, the folder still listed and showed its picture in under 3 s. A delayed write was not tried on this image (the desktop 45 reader covered a late failure). arm64 not seen.
- 2027-01-01T15:54Z checked: Confirm the measured cache budget, eviction order and cold and warm reads with the installed dependencies. Check the Files launch and account restore after sign-out. Keep failed or delayed writes out of the browsing path.
- 2027-01-01T16:21Z done

## Result

Pictures of files are kept within their budget, used again after signing out, and made anew where the original changed. Seen on an installed image 40 on x86_64, with a store that could not be used too (53158024523, 53159870758). A write that comes late was checked in the earlier reader only.
