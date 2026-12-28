---
id: T776
title: Files — Browse a folder hierarchy in adjacent columns
status: in-progress
owner: Files columns agent
area: apps
created: 2026-12-23
updated: 2026-12-28T13:00Z
parent: T775
---

## Goal

Use the current path and selected item to show adjacent folder columns. For the design round, start from generated data in Files. Coordinate the common view switch and sample with the Files actions agent.

Keep every column tied to the same directory and navigation model as list and icons. Track the active column and the selected path. Switching to an ancestor must discard any obsolete descendants.

## Done when

- [x] Give the shared design sample a columns view with parent folders, child contents, file selection, long names and a narrow window. Preserve the original full names and keys.
- [ ] Connect to the real directory cache. Check movement between columns, Back and Forward, disappeared or replaced folders, partial reads, focus and keyboard navigation after design approval.
- [ ] Review with the other views and land on verified Linux results. No separate saved copy of the file hierarchy.

## Log

- 2026-12-23T11:55Z started: Coordinating the shared generated sample and navigation with T775. Exploring adjacent Kit lists for parent folders, current files and a selected child with keyboard navigation.
- 2026-12-23T11:58Z Agreed on the same T775 sample, 9e2d8aa29, and common path, rows, selection and visit props. Columns use the same sorting, icons, and generated useFolder data as the other views.
  - Kit confirmed an adjacent List per folder under a horizontal scroller. T779 covers bringing a panel into view and putting keyboard focus on the list inside it. The next pane should reveal without stealing focus when a user moves through the parent.
- 2026-12-23T12:02Z Handed the two column components to T775. The first draw clipped the active listing at the 680 pt minimum width. A 235 pt pane fits two complete columns there, and the selected name wraps in the details pane. Generated image pixels and full names come from the shared sample.
  - Typecheck and offscreen light and dark 1× draws used the matching Kit host. Up, Down and Tab use the built-in list behavior. Left and Right need T779 to focus an adjacent list. Additional Mac checks are paused for memory pressure. Asked T775 to include 2× with its coordinated review.
- 2026-12-23T12:02Z T775 has the two column components in the joint sample. Coordinating the 2× draw there so both teams review the same window and only one process draws it.
- 2026-12-23T12:04Z The T775 agent drew the shared image, nested folder and narrow selected file at 1× and 2×. I reviewed the nested 1× window and the narrow 2× dark window. The generated file appears with its full name and the sibling byte names remain distinct.
- 2026-12-23T12:04Z checked: Give the shared design sample a columns view with parent folders, child contents, file selection, long names and a narrow window. Preserve the original full names and keys.
- 2026-12-23T12:06Z A separate keyboard patch typechecked with the T779 draft on 2310ebc42. Left visits the enclosing list with the folder still selected. Right enters a selected folder and gives that list focus. Ordinary selection reveals the next pane without taking focus. The first scratch combination mixed slider revisions. Retrying with the matching Kit components resolved it.
  - The shared T775 design keeps its existing host and fixed-width reveal until the Kit build supports these calls. No live keyboard run or implementation checks.
- 2026-12-23T12:13Z blocked: The design is in T775 for review. T779 covers moving focus between columns. T789 is advancing the shared folder cache and history independently.
- 2026-12-23T13:24Z T789 landed in e109d8483. Use useFolderColumn for neighbors and the browser rows for the active folder. All views share the same exact keys and history. The visible integration still awaits the design and focus work.
- 2026-12-23T16:18Z Kit T779 landed on main at 46d500b7d. Use native.reveal for ordinary selection and native.focusFirst for Right into the next list. Where navigation awaited a folder, request focus in the layout effect after it mounts. T775 still awaits design review.
- 2026-12-23T16:25Z unblocked
- 2026-12-23T16:25Z The Kit focus and reveal calls are now on main. Refresh the separate keyboard draft against the published interface. The displayed T775 sample stays as reviewed so far. Live navigation checks wait for agreement on the design.
- 2026-12-23T16:28Z The saved draft requests focus before knowing which visit committed. T789 also checks the real cache snapshot, which the old useFolder design fake does not supply.
  - Rehearsing the small columns change separately against the signed sample and current Kit definitions. No change to the review target.
- 2026-12-23T16:30Z The isolated column components typecheck against main a671dbeed. Neighbor presses and ancestor navigation use T789. The active pane uses the browser’s existing rows and title.
  - The signed T775 sample keeps private navigation and a generated useFolder. It needs the current get and stable snapshot identities. The old T777 overlay also conflicts with current Kit in index.ts and selectable.ts. Keeping these separate from the columns patch.
- 2026-12-23T16:32Z Prepared separate private diffs for the three column components and the generated sample caller. Both apply to 0b666cabb in scratch. The columns and imports pass the focused TypeScript check against main. No new Kit interface is needed for the columns.
  - The full sample check reports just the missing IconGrid export and its callback type. Kit needs a current T777 candidate preserving controlled selection and Space. No drawing or live checks. Recheck focus through role changes, rejected visits, missing or replaced folders and rapid navigation after design approval.
- 2026-12-23T16:32Z blocked: The combined T775 design awaits owner review. Live checks and integration need that agreement and a compatible Kit T777 grid.
- 2026-12-23T16:32Z Reviewed the column draft and asked Kit for a current IconGrid that keeps Space available for Quick Look and preserves the shared cursor behavior. The current sample remains unchanged.
- 2026-12-23T16:35Z Kit supplied 985fe5e3f on kit/t777-grid-main, against 107c9540d. Its changes are confined to the components package. The independent sample can now try all three modes with the current cursor and Space handling. Keep the accent selection across views.
- 2026-12-23T16:39Z unblocked
- 2026-12-23T16:39Z Resuming only the isolated sample typecheck against T777 at 985fe5e3f. Keeping the signed sample and its registration intact.
- 2026-12-23T16:40Z The current T777 candidate 985fe5e3f on 107c9540d resolved both type errors. The complete generated canvas and its imports passed strict TypeScript with the existing two scratch diffs applied unchanged.
  - IconGrid, Table and List explicitly request accent selection. Grid arrows and neighboring column keys live in separate view branches. No rendering or behavior checks, no changes to the registered sample.
- 2026-12-23T16:40Z blocked: The combined T775 design awaits owner approval. Keyboard and focus behavior, navigation through changed folders, rendering and both Linux checks remain open.
- 2026-12-28T12:58Z unblocked: T775 iteration 6 is approved. Connect Columns to the live folder cache on kit/t775-integration.
- 2026-12-28T12:58Z started: Integrating approved Columns with the live active listing, neighboring folder cache and keyboard navigation in the shared T775 worktree.
- 2026-12-28T13:00Z The approved panes use Kit List, which has selection and keyboard controls but no inline editor. Coordinated the temporary List view for Rename with the browser integration.
  - The active pane will take the browser’s rows and exact byte title. Only neighboring panes use useFolderColumn. File details use the same thumbnail queue as List and Large Icons.
