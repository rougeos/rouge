---
id: T2849
title: Files — Show all PDF pages in Peek with desktop 84
status: done
owner: apps-coordinator
area: apps
created: 2026-12-31
updated: 2026-12-31T07:00Z
parent: T102
---

## Goal

Use the shared page viewer for the selected PDF in the Files dialog. Keep the thumbnail choice with the window and let Page Up and Page Down turn pages while the list has the keyboard.

Kit needs the Files changes together with T102 for desktop 84. The main Files window gets Peek separately in T650. The shared close button is being reviewed in T2306.

## Done when

- [x] Page keys work for a PDF with several pages. Thumbnail visibility belongs to the window.
- [x] The file dialog checks cover stepping, dismissal and a pending read with the new panel. Review the Files checks on both Linux processors.
- [x] Kit has the reviewed Files revision. It lands on main together with the shared viewer.

## Log

- 2026-12-31T02:27Z started: Kit supplied the shared panel at c6a1505eb4. Files needs its page commands and a revised dialog check before Kit can include it in desktop 84.
- 2026-12-31T02:28Z Started the Files changes on kit/t2849-files84 from Kit’s c6a1505eb4. I’ll check the selection and dialog paths against the shared viewer.
- 2026-12-31T02:29Z reworded the goal; it was:
  - Use the shared page viewer in Files for the selection and the file dialog. Keep the thumbnail choice with the window and let Page Up and Page Down turn pages while the list has the keyboard.
  - Kit needs the Files changes together with T102 for desktop 84. The close button review stays in T650 and T2306.
- 2026-12-31T02:29Z The original dialog test failed waiting for the first filename. Kit now needs two size events before it draws the panel.
  - Open and Save share FileDialog, the only Quick Look caller on this revision. FilesBrowser shares the shortcut table. T650 still owns the browser integration.
- 2026-12-31T02:30Z The dialog test now passes after supplying the two measurements, stepping with the arrow keys and dismissing the outer overlay. It checks that the late read is closed without drawing a panel.
  - Adding a multipage example to exercise the page keys and the thumbnail choice through the actual dialog.
- 2026-12-31T02:32Z With two dialog windows open on the same PDF, Page Down and Page Up changed the page and kept the selected file. After reopening the first panel its thumbnails stayed on, while the second window started with them off.
  - The recording host uses a stand-in PDF decoder. The Files tests I ran on macOS passed 129 checks and skipped 17. Kit’s style and structure checks passed 26.
  - Files types, focused lint and the whitespace check passed. Vite+ flags formatting in the same three files on the unmodified base, so I kept their existing style.
- 2026-12-31T02:33Z Signed 19c43cbb3f on kit/t2849-files84 with parent c6a1505eb4. Only the Files shortcut table, dialog and its test changed. The Apps coordinator has the revision for review and both Linux checks.
- 2026-12-31T02:33Z I checked the signed change on c6a1505eb4. The standard page commands now go to the shared panel and the thumbnail choice belongs to one dialog. Kit has 19c43cbb3f for desktop 84.
- 2026-12-31T02:33Z checked: Page keys work for a PDF with several pages. Thumbnail visibility belongs to the window.
- 2026-12-31T02:33Z On 19c43cbb3f the hosted Linux checks are 52887181521 on arm64 and 52887198574 on x86_64. Arm64 can reuse the module from 52878553811. The x86_64 runner needs to build it. Expect results in 2 to 5 minutes, with a deadline of 02:49 UTC.
- 2026-12-31T02:36Z I checked the arm64 log from 52887181521. Files passed 891 tests, including the chooser session. The one skip runs on macOS only. TypeScript 7.1.2 passed. The runner had no system picture decoder.
- 2026-12-31T02:39Z The x86_64 run has taken just over five minutes with its native build. Its result is still pending. Kit is also adding the repeated Page Down check from Preview to T102 before joining the changes.
- 2026-12-31T02:39Z Run 52887198574 on x86_64 matched arm64 on 19c43cbb3f. Each passed 891 tests including the chooser and skipped only the macOS fallback. Both type checks passed.
  - The x86_64 runner built the missing module in 173 seconds. Its command took 216 seconds against 37 on arm64 with a matching build. I sent both results to Kit.
- 2026-12-31T02:39Z checked: The file dialog checks cover stepping, dismissal and a pending read with the new panel. Review the Files checks on both Linux processors.
- 2026-12-31T02:39Z blocked: Kit will include 19c43cbb3f with T102 in desktop 84. Await the combined run and landing on main, including the fix for two quick page key presses.
- 2026-12-31T03:47Z unblocked: Kit requested the Files commit on top of d354e4cf23 for desktop 84. Checking the combined change on a separate branch.
- 2026-12-31T03:48Z Both revisions start at c6a1505eb4. Kit changed the viewer, its test and translations. The three Files changes apply separately.
- 2026-12-31T03:48Z Pushed signed 55cf9de90b on kit/t2849-keys. All apps match 19c43cbb3f and everything else matches parent d354e4cf23. The whitespace check passed.
- 2026-12-31T03:49Z On 55cf9de90b, 37 dialog and Quick Look tests passed on macOS and one skipped.
  - A scratch chooser check sent two keys before reporting any scroll. Page Down requested 701 then 1402 and reached page 3. Page Up requested 701 then 0 and reached page 1. Card.pdf stayed selected.
- 2026-12-31T03:49Z blocked: Kit has 55cf9de90b for desktop 84 with the repeated key fix. Waiting for the combined Linux checks and landing on main.
- 2026-12-31T04:07Z I verified that kit/joint-84 at fadff6d373 contains c21330eeac. Only the three Files files from 55cf9de90b differ under apps, and all three match. Kit reports 808 tests and types passing. The two quick page keys still need the combined Linux checks and the landing.
- 2026-12-31T04:46Z I checked the combined desktop 84 candidate at 0d38c2d19a. The three Files changes match 55cf9de90b. The rest of Files matches the restore fix on main. Kit confirmed that both full Linux runs will include the rapid page key cases.
- 2026-12-31T07:00Z unblocked: Desktop 84 is on main at fe5e9bc3b7 with the Files change in ed6d3ea581. All three Files paths match 55cf9de90b.
- 2026-12-31T07:00Z I checked the combined runs. Both Linux unit and picture jobs passed in 52908809552. That workflow had a separate arm64 debug failure on the Terminal build input. Kit fixed it and checked T2811 in 52910990048. Desktop 52911558414 passed 8 of 8 parts per architecture. Files has no changes from that build to main.
- 2026-12-31T07:00Z checked: Kit has the reviewed Files revision. It lands on main together with the shared viewer.
- 2026-12-31T07:00Z done

## Result

Desktop 84 on main shows all PDF pages in the Files chooser. Quick page keys count from the last page requested. The chooser keeps selection and the thumbnail choice. Peek in the main Files window remains separate in T650.
