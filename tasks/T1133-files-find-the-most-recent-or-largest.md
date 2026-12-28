---
id: T1133
title: Files — Find the most recent or largest item in List
status: done
owner: apps-coordinator
area: apps
created: 2026-12-24
updated: 2026-12-28T03:51Z
parent: T775
preview: canvas kit/t1133-name: List by name; List by modified date; List by size at minimum width
---

## Goal

Try sorting List by modification date and size alongside Name. Keep the selection with its file and show which sort is active. Use generated data and leave the default and saved view choices in T637 and T786.

## Thread

- 2026-12-24T00:42Z agent, iteration 1: In Downloads, try Modified to bring the newest file to the top and Size to find the largest. Press the heading again to reverse the order. Follow the selection on Coast map 11.pdf.
  - The narrow example shows a folder without a size, an empty file with 0 bytes and a file whose size is unknown. All three examples use sample data.
  - Is the balance between the filename and the details right at the narrow width?
- 2026-12-26T11:02Z owner: Yes that's good.
  - Just one thing, in the Name column, it doesn't really look aligned with the icons.
- 2026-12-26T12:02Z agent, state: I’ll correct the alignment of names and icons in the approved layout and check it against the standard 24 point rows.
- 2026-12-26T13:41Z agent, state: I found a 3 pt difference between the start of the Name heading and the icon boxes, even with the standard rows. Kit is tracking the alignment in T1671.
- 2026-12-26T13:55Z agent, iteration 2: The icons and the Name heading now start on the same edge. The icons moved 3 pt left and filenames moved 2 pt left. The column widths are unchanged.
  - In Open Preview, compare Field notes and City guide.pdf under Name. The Size example shows the same alignment in the narrowest window. Does that resolve the offset you saw?
- 2026-12-27T12:58Z owner: Yes, that looks good. Ship it.
- 2026-12-27T12:59Z agent, state: I’ll keep this layout and take it into the live list. The shared heading alignment is already on main. I’ll check sorting and selection with changing folders before landing it.

## Done when

- [x] Try a focused design with a recent download, similar names, a directory, a missing reading and an empty file. Keep the name easy to read at narrow widths and keep the ordering clear.
- [x] Get owner feedback in the task before visual verification. Use the T1130 measurements to keep names available without waiting for a complete scan.
- [x] After approval, verify live changes, keyboard use, selection and ordering at both sizes and on both architectures. Check a fresh installed window after landing.

## Log

- 2026-12-24T00:28Z The column and icon design stays in T775. Start this separate round from the same list using sample dates and sizes.
- 2026-12-24T00:33Z started: Prepare an isolated List design using the existing T775 views and generated items. Leave T775 on its current iteration and preserve its Kit overlays.
- 2026-12-24T00:34Z Created an isolated worktree from 3b11f37cb. Copied the six Kit overlays for local design only. The existing table sorts Name and shows Kind. I am keeping the T775 worktree, its review and the saved view choices separate.
- 2026-12-24T00:35Z Kit Table already supplies the chevron and aria-sort. Its callback proposes ascending first for every column. The design will choose newest or largest on the first press and use the same sort and exact selection to reveal the moved row. The minimum window is 680 pt wide. I will draw that and the regular 980 pt window.
- 2026-12-24T00:38Z The first offscreen drawing shortened the largest archive before its extension at 680 pt. Returning 12 pt to Name keeps Field recordings.zip and all three map revisions visible. A long survey still truncates in the narrow window. Size shows 0 bytes for the empty file, Unknown for a failed reading and a dash for the folder.
  - The existing JavaScript dependencies and native module matched and were cloned locally. No new build or install.
- 2026-12-24T00:38Z Design available for Apps review on kit/t1133-files-details in Apps/Files. Three generated samples start at List by name, List by modified date and List by size at minimum width. All three drew offscreen at 1× and 2× in light and dark. The selected Coast map 11.pdf moves to the top in the date sample.
  - Modified starts newest first and Size largest first. A second press reverses. Equal values follow natural Name order and unavailable values stay last. Kind remains descriptive. The design uses Kit Table and an exact filename key without changing the saved direction.
  - Only generated readings were used. Later live work should follow T1130 and show names before details arrive. No interaction tests, live folder, workflow or owner window.
- 2026-12-24T00:38Z checked: Try a focused design with a recent download, similar names, a directory, a missing reading and an empty file. Keep the name easy to read at narrow widths and keep the ordering clear.
- 2026-12-24T00:38Z blocked: Awaiting Apps review of the three isolated drawings before the owner design round. Live and keyboard checks remain after approval.
- 2026-12-24T00:39Z started: The first drawings keep all three map names visible at minimum width. Fifteen rows say File under Kind. Give the sample short useful type labels before review.
- 2026-12-24T00:40Z unblocked: Apps reviewed the drawings. Refining the file type labels.
- 2026-12-24T00:42Z All 15 generated downloads now have localized format labels. The other row remains Folder. Only the canvas assigns formats, and the live listing keeps its existing fallback.
  - The 82 pt Kind column fits Markdown alongside Field recordings.zip and all three map names at 680 pt. Redrew all three entries offscreen at 1× and 2× in light and dark. Sorting, availability and selection are unchanged.
- 2026-12-24T00:42Z Reviewed the regular and narrow layouts. In the revised sample the long survey name shortens and Kind still identifies it as a PDF. The three similar map names fit at the minimum width. Signed 9ad4ce2e3 on the separate design branch. The original folder views remain in T775.
- 2026-12-24T00:42Z preview: canvas kit/t1133-files-details: List by name; List by modified date; List by size at minimum width
- 2026-12-24T06:06Z T1269 checked the current source. Use border-e for the separator after each folder pane in filesColumns.tsx when adopting Kit T154. The registered compiler still rejects it. No visual change made.
  - After design approval check dividers and folder arrows in right-to-left reading order, and the spoken column count after resizing the icon grid.
- 2026-12-24T10:53Z Two readers can share short groups of 24 requests per listing. T1403 reproduced a stale size for a row whose group had finished. Before adopting a full sort, retire a reading on a listing change, an interruption of its watch or an edit through final use. Bound retries. A write through another link can escape the watch.
- 2026-12-26T13:38Z The owner, 26 December 2026 UTC
  - “Yes that’s good.
  - Just one thing, in the Name column, it doesn’t really look aligned with the icons.”
  - I’m comparing the registered sample and current standard rows in a separate checkout. The approved column widths and ordering stay in place.
- 2026-12-26T13:41Z Signed the standard-row sample locally at 22655755f. Focused types passed. The 26 pt and 24 pt comparisons both drew in light and dark at 1× and 2×, including the 680 pt window. The current Table uses an 18 pt inset for Name and centers the 16 pt icon 3 pt into its 22 pt slot. The offset remains with either row height. No Kit code or registered sample changed.
- 2026-12-26T13:41Z blocked: Awaiting Kit T1671 for the first header alignment. The otherwise approved layout is preserved on the isolated 24 pt sample.
- 2026-12-26T13:54Z started: Kit supplied T1671. I’ll compare its change in the three List examples at both scales.
- 2026-12-26T13:55Z Applied the Table revision from Kit 4823e72d8 to the isolated sample at 3b096eba4. The folder and document boxes start directly below Name. The visible folder begins 0.5 pt left of the heading ink and the document 1 pt right.
  - Focused types and all three examples at 1× and 2× in light and dark passed. The six 2× images match Kit’s comparisons exactly. No change to selection or the approved widths. This is a local preview.
- 2026-12-26T13:55Z preview: canvas kit/t1133-name: List by name; List by modified date; List by size at minimum width
- 2026-12-26T15:28Z Kit T1671 landed in 4d1679ffb. Compared Table in the current design with main. They match byte for byte, so switching to the shared Table needs no change to the sample. The owner’s alignment comparison in iteration 2 is still open.
- 2026-12-26T15:28Z blocked: Waiting for the owner to compare the aligned Name heading and icons in iteration 2.
- 2026-12-27T12:59Z unblocked: The owner approved the second iteration.
- 2026-12-27T12:59Z The owner, 27 December 2026
  - “Yes, that looks good. Ship it.”
  - Design approved on kit/t1133-name at 3b096eba4. List by name, List by modified date and List by size at minimum width. Keep the 24 pt rows, the 82 pt Kind column, 680 pt minimum width and the T1671 leading alignment.
  - T1130 made 12,000 names available in 52 ms before details arrived. Keep exact name keys through the later sort. Check changing rows and selection in both orders.
- 2026-12-27T12:59Z checked: Get owner feedback in the task before visual verification. Use the T1130 measurements to keep names available without waiting for a complete scan.
- 2026-12-27T13:05Z started: Integrating the 24 pt approved List with the shared Table, current Files launcher, visible thumbnails and T1726. The registered preview stays separate.
- 2026-12-27T13:10Z Connected the four columns to the current launcher. Name uses visible rows only. Date and Size wait for a complete pass before moving rows or changing the active heading.
  - The toolbar distinguishes waiting, unavailable entries and an interrupted pass. A press on the desired heading retries an interrupted sort. The saved Name choice is unchanged by a detail sort.
- 2026-12-27T13:11Z Files passed its first strict type check. The memory guard paused the next run before starting it. The generated examples now exercise the same sort and value formatting as the browser.
- 2026-12-27T13:12Z The new replay caught a fresh watch after an unnamed change starting a second sort before the person retried. Keeping the interrupted state for the visit and rerunning the same case.
- 2026-12-27T13:13Z All 10 headless table checks now pass. After an unnamed change, Name stays active until a new press on Size. The previously unavailable row then moves to second place, and Down reaches it from the edited row.
  - The check now selects again after filtering, since entering a search clears the highlight. Reversing either detail sort preserves the selection and leaves the saved Name direction alone.
- 2026-12-27T13:16Z A held refresh now shows an ellipsis while a failed lookup shows Unknown. The new replay passes both states. In that run the existing launcher check counted two requests for a visible picture instead of one. Investigating whether the listing changed.
- 2026-12-27T13:17Z A traced replay reproduced the extra request. The Mac delivered setup renames 28 ms after the first request. The picture then had a different listing and row. A controlled change gave the same pair of distinct requests.
  - The launcher check now requires one request per entry identity, only for the expected filename, and a final request matching the current listing.
- 2026-12-27T13:18Z The generated folder replay now presses the actual Table headings with 980 and 680 pt window props. Both widths pass. While waiting, the spoken heading stays on Name. The indicated direction changes when the rows move. The byte-name example retains its full key and PDF type.
  - These checks cover state and keyboard behavior. Pixel layout and the installed window still need independent verification.
- 2026-12-27T13:18Z Ready for Apps review on the local integration branch kit/t1133-live-list. Strict Files types passed. Both draft catalogs retain 45 messages after extraction. Seven focused suites passed 125 checks with 20 platform skips on the Mac.
  - Dates outside the current year include the year. A partial reading keeps missing values last and shows a toolbar status. Check the status and dates at minimum width in the running app.
  - No preview branch, stored sort preference or shared Table changed. Linux checks, rendered layout and a fresh installed window remain open.
- 2026-12-27T13:22Z Preparing an offscreen comparison of the integrated List at 980 and 680 pt in light and dark. Including pending and partial readings. The approved preview and review patch stay unchanged.
- 2026-12-27T13:23Z The three integrated examples rendered in both themes at 1×. At minimum width the archive, all three map names, Markdown, the dash, 0 bytes and Unknown are readable. The long survey retains its extension in the current Table.
  - The integration keeps the current launcher toolbar and gives partial results a status in place of the selection count.
- 2026-12-27T13:26Z All three approved examples and six additional readings rendered in light and dark at 1× and 2×. Both 980 pt tables matched the approved table pixel for pixel. At 680 pt only the long survey filename differed. The middle cut keeps .pdf visible.
  - The headers, 16 row positions, selection and sort indicators match the approved examples. Outside the table the current launcher toolbar and Favorites heading differ. A prior year date fits at 680 pt.
  - This is an offscreen comparison with generated data. Both Linux architectures and the fresh installed window remain open.
- 2026-12-27T14:05Z started: Checking whether the approved List and T1726 reader can be applied alongside the T2076 thumbnail cache on current main. Keeping this check isolated from the preview.
- 2026-12-27T14:05Z The 15 List files and T2076 each apply on 516c714cb. After either patch, only the other patch’s import context in folderCache.ts fails.
  - Both orders of the three-way merge gave byte-identical trees with no manual edits. The launcher retains both the shared thumbnail store and the three List methods.
- 2026-12-27T14:07Z The combined 680 pt List check passed with generated files. The selected photo moved from last to first after an edit from 1 to 3 bytes.
  - The first Home thumbnail request was canceled. Returning its result last kept the current picture through a sort reversal. The store and watch were controlled for this check.
- 2026-12-27T14:08Z All 43 headless Mac checks passed on the combined sources with no skips. This includes 11 table checks at both widths, nine shared reading checks, 22 thumbnail checks and the delayed Home lookup.
  - The compatible 15-file patch in build/t1133-joint/list-compatible.patch omits one unchanged import from its context. It reproduces the original List on main and the merged tree after 242d1c2ee, with no source edits.
  - Ready for Apps review before the joint Linux checks and a clean installed window. A missing watch event can still leave a stale sort.
- 2026-12-27T14:11Z Reviewed the integrated Size and Modified examples at 680 and 980 points. The PDF suffix stays visible. The selected map follows its key. I replayed all 43 combined cases on the Mac.
  - Signed 8976cc914 on kit/t1133-live-list matches all 15 reviewed files. Asked Kit to check both Linux architectures in a joint run with T2076. A missed watch event can leave a sort stale.
- 2026-12-27T14:11Z blocked: Waiting for Kit to include 8976cc914 in a joint run. Verify both Linux architectures and check the window from a clean install on main.
- 2026-12-27T14:14Z Kit confirmed 8976cc914 will follow the thumbnail cache in build 42. The Linux results are still pending.
- 2026-12-27T15:46Z unblocked
- 2026-12-27T15:46Z Kit reported a failure in files-lifetime.first-rows on both Linux architectures in the first build 42 candidate. Date and Size displayed ellipses for one or two frames even on fast reads, cold and warm. Kit is holding 8976cc914 out of the next run. Keep the first-row check intact and cover a stalled read.
- 2026-12-27T15:47Z T2118 covers first-frame details on ordinary reads and a stalled read. Check against the shared cache and keep the layout unchanged. T2115 remains separate.
- 2026-12-27T15:51Z blocked: T2118 is correcting the first visible dates and sizes. Recheck cold, retained and racing opens on both Linux targets, then the window on the installed image.
- 2026-12-27T16:01Z The replacement List candidate 2f0bb6f4e kept the first 20 labels stable on 22 of 22 headless launches with T2076. A held read returned at about 18 ms, then filled the details on release. Awaiting native Linux frames and a clean install.
- 2026-12-27T18:41Z On main with 993d12960 (the framework's forty-third version). The whole run 52149312574 was read job by job on both processor types and macOS. Apps' coordinator verifies and closes.
- 2026-12-27T18:48Z List landed in 8b628d1f8 with 598a08a8c and 1478879f1. On both Linux targets the 680 and 980 pt test cases passed and all 22 visible labels matched the final frame on initial open, reopen and a concurrent change.
  - The installed image still uses an older desktop. Include a tall window, live edit, keyboard selection and both sort directions when desktop 43 reaches an image.
- 2026-12-27T18:48Z blocked: Waiting for a clean image with desktop 43 or later. Recheck the installed List at both widths and on a tall restore. The thirteenth image contains desktop 41.
- 2026-12-27T19:50Z Kit reported two intermittent firstRows failures under load. The assertion required real metadata reads to finish in 16 ms even though List may open without details when they take longer.
  - T2180 will check the deadline with a controlled clock. The installed image check stays open.
- 2026-12-27T20:24Z Kit 44 landed the icon correction in 7ee4e17a5 and the controlled deadline test in 263f8fea7. The test passed ten times on each Linux architecture after the original x86_64 failure. Use a clean image for the visible check.
- 2026-12-27T22:05Z The installed fourteenth image has desktop 42. OS expects 45 in the fifteenth. Check List there when that image is available.
- 2026-12-27T22:06Z OS proposed one pack on desktop 45. Keep the List checks separate from the T2227 thumbnail timing and share the isolation and cleanup where possible.
- 2026-12-27T22:12Z T2229 prepares the installed operator sequence with generated names, dates and sizes. Use the approved List, check selection through a live edit and report what the installed session can demonstrate.
- 2026-12-27T22:18Z Reviewed and sent OS the operator card. The offline fixture passed ten cases and retained the same file identity across Size and Modified changes.
  - OS will decide whether the ordinary window and cache writes are acceptable in the disposable account. A tall launch after Close checks placement. Restoring a live folder needs a separate desktop session test.
- 2026-12-27T22:18Z blocked: Waiting for the installed desktop 45 List check with OS. Confirm both widths, live edits and keyboard selection. A session restore is separate from a fresh launch.
- 2026-12-27T22:26Z OS accepted the ordinary writes in the disposable account. At the first visit after desktop 45 is installed, OS will review the fixture and open Files from the strip. The visit is pending.
- 2026-12-28T02:12Z Asked OS to select Map 11.txt with Down before sorting, then grow it from the control shell while it remains selected. No second click on the selection. The image is still building.
- 2026-12-28T03:32Z OS published 2026-12-28.7514 with desktop 45. The Files recipe pins 95865a3af, including the List icon alignment and deadline updates. OS is taking the installed List check. Both widths, keyboard selection after sorting and a live edit still need a result.
- 2026-12-28T03:51Z unblocked
- 2026-12-28T03:51Z Reviewed the installed List pictures from desktop 45 at 95865a3af against T2229. The Name heading aligns with the icons, all four headings fit at 680 and 980 pt, and Modified and Size use the expected order and direction.
  - The edited file stays selected through reordering and resizing. OS verified arrow-key navigation and cleanup. I checked dates and sizes through row 37 in the tall window.
  - The optional tall relaunch was skipped. T1490 covers placement and session restore. Both Linux targets passed the earlier two-width checks.
- 2026-12-28T03:51Z checked: After approval, verify live changes, keyboard use, selection and ordering at both sizes and on both architectures. Check a fresh installed window after landing.
- 2026-12-28T03:51Z done

## Result

List now sorts by Modified and Size in both directions and keeps the same file selected when its date or size changes.

The approved layout passed the Linux checks on both architectures and the installed desktop 45 check at regular and minimum widths. The tall window also showed the rows beyond the initial batch with their dates and sizes.
