---
id: T1133
title: Files — Find the most recent or largest item in List
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-24
updated: 2026-12-27T12:59Z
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
- [ ] After approval, verify live changes, keyboard use, selection and ordering at both sizes and on both architectures. Check a fresh installed window after landing.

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
