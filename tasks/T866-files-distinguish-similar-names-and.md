---
id: T866
title: Files — Distinguish similar names and offer a way out of a failed folder
status: in-progress
owner: Files recovery design agent
area: apps
created: 2026-12-23
updated: 2026-12-23T19:45Z
blocked: Awaiting review of the recovery design and shared Kit work on filename endings, contrast and keeping table headers and focus during recovery (T861, T862, T871).
waiting: the owner
parent: T854
preview: canvas kit/t866-files-recovery: Apps/Files/Folder Access; Apps/Files/Empty Folder; Apps/Files/No Matches
---

## Goal

In the working browser at 680 × 360, three long filenames read alike, even on selection. The dark failure and empty states measure 2.54 to 1. A failed folder gives no recovery action.

Start with a fresh offscreen design. Keep the approved spacing and selection behavior. Use the shared controls from T861 and T862 as available.

## Thread

- 2026-12-23T14:55Z agent, iteration 1: Folder Access shows a failed read in Documents. Try Retry to simulate access returning, or Go Up to leave the folder.
  - Compare Empty Folder with No Matches. Clear Search brings back the listing. These examples use generated files.
  - Is it clear why each view is empty and what to do next? The table headings and long filenames are still being worked on separately.

## Done when

- [ ] Keep distinct endings and full accessible names in the working List, with Large Icons and Columns covered by T775. Preserve the original bytes for operations.
- [x] Separate a loading folder, no matches, an empty folder and a failed read. Give the person a useful recovery action and only state a reason when known.
- [ ] After the design round, check both appearances at the minimum size, navigation and retry against a real directory on an installed build.

## Log

- 2026-12-23T14:43Z started: Tracing failed reads and the existing empty folder presentation. Preparing generated recovery states in isolation while Kit investigates filename truncation and contrast.
- 2026-12-23T14:47Z A failed read clears its watcher. The cache preload method retries an unwatched folder and shares in-flight work, using the original Home-relative path including byte names. I will reuse it.
  - Kit Table only supports plain empty text in tertiary ink. T861 and T862 are still pending. The design will keep the approved populated table and use standard Kit controls.
- 2026-12-23T14:49Z T871 asks Kit for the empty body action. Keep the approved headers and listing. Retry, Clear Search and the return of focus can use that support.
- 2026-12-23T14:49Z Manual Retry now calls the real cache on the exact committed path and joins a pending read. It does not change navigation, selection or search. Generated samples cover denied, missing and generic failure, opening, no matches, empty and the T855 three names.
  - T871 requests an action slot for Kit Table. The first design uses a separate empty pane so the normal listing remains unchanged.
- 2026-12-23T14:50Z The scoped Files typecheck passed after linking the checked-in pictures package locally. Eight generated samples drew in light and dark using the same existing main host as T855. This host predates the branch’s native inputs.
  - At 680 × 360, Folder Access shows the reason and both actions. Read Error makes no guess. Clear Search uses existing navigation. Similar Names still shows indistinguishable endings. T861, T862 and T871 are pending.
- 2026-12-23T14:51Z All eight samples also drew at the other window size, for 32 pictures across the two sizes and appearances. The three 680 × 360 row labels in the accessible tree contain their full endings. At 980 × 600 the endings fit on screen too.
  - Submitted both design sheets and the five Files changes to Apps for review. No installed-build checks or live folder reads.
- 2026-12-23T14:51Z checked: Separate a loading folder, no matches, an empty folder and a failed read. Give the person a useful recovery action and only state a reason when known.
- 2026-12-23T14:51Z blocked: Apps is reviewing the generated recovery layouts before the local design commit. Kit T861, T862 and T871 remain open for visible name endings, shared text contrast and header retention.
- 2026-12-23T14:51Z unblocked
- 2026-12-23T14:52Z Reviewed the compact access, failed read, opening, empty and no-match states. Check what happens if a new read fails the same way or never starts. Keep the full filenames in the accessible tree while waiting for T861.
- 2026-12-23T14:53Z The branch includes the current canvas loader. It fetched main’s existing prebuilt module from e4941a8d6, run 51344130268. Native module and package stamps match. I staged those exact inputs under build with no installation or local build.
  - Review found a possible stuck opening message if a manual retry keeps the same failure. I am bounding it by the read promise and checking Home separately.
- 2026-12-23T14:54Z After review, Retry now clears progress when its own request settles, even if preload declines it or the error stays the same. A different folder, newer retry or newer snapshot cannot be hidden by the old request. Checked these paths by code review.
  - The matching host drew all eight entries in both appearances and sizes. Two extra scratch drawings at Home confirm Retry alone on failure and no Go Up in an empty Home. Focused Files typecheck and whitespace checks passed.
  - Signed local 9ebcbf7b0 on kit/t866-files-recovery. Five Files files only. The canvas and loader already match main, and the native host is staged for this worktree. No push. T861, T862 and T871 remain open.
- 2026-12-23T14:54Z blocked: Ready for Apps design review and the Kit additions in T861, T862 and T871. Installed navigation, real retry and focus checks wait for design approval.
- 2026-12-23T14:55Z preview: canvas kit/t866-files-recovery: Apps/Files/Folder Access; Apps/Files/Empty Folder; Apps/Files/No Matches
- 2026-12-23T14:55Z Registered three compact recovery states from 9ebcbf7b0 after checking the matching host and the retry guard. A second identical failure must clear the temporary progress indicator. The installed path and keyboard checks remain open after design review.
- 2026-12-23T14:55Z blocked: Awaiting review of the recovery design and shared Kit work on filename endings, contrast and keeping table headers and focus during recovery (T861, T862, T871).
- 2026-12-23T15:32Z Kit T871 at 187bca53c provides emptyContent. The table keeps its header while a Retry or Clear Search button is visible. Tab then Space activates the focused action. The merged version still needs its shared check.
- 2026-12-23T15:56Z Preparing an isolated offscreen layout using Table.emptyContent for the recovery actions and the middle cut for Name where a matching renderer is available. The shared action buttons, primary titles and secondary reasons already follow the guidance for T862.
  - The owner’s thread, unmodified design and review remain as they are.
- 2026-12-23T15:59Z The independent T871 draft keeps Name and Kind above the failed, opening, empty and no-match messages. All eight entries drew in light and dark, as did the existing Files source on that same renderer. Review sheet in build/t866-prep/review.html.
  - The combined Files diff typechecks against T861 and T871 together. No matching macOS renderer for the middle cut is available. Kit supplied its separate Linux single-line comparison showing distinct revisions and extensions. The exact selected sample and tooltip remain undrawn with that cut.
  - No keyboard or behavior checks, owner preview change or thread post. Shared toolbar and sidebar grays await T862.
- 2026-12-23T16:00Z Reviewed the before and after drawings. Keep Name and Kind in place above the recovery actions. In the separate Linux comparison cutting the middle exposed both revision numbers and the different extensions. The combined interactive preview still needs the matching Kit build.
- 2026-12-23T19:33Z T861 and T871 have landed. In the T994 comparison I can read the two revision numbers and both extensions with or without selection. Name and Kind remain visible above Retry and Go Up. The item count and Favorites label are still faint.
  - The comparison used Kit 171946f81 with its matching renderer. The new patch typechecks on the later main source but still needs a matching renderer. The registered preview is unchanged.
- 2026-12-23T19:35Z Kit’s newer macOS module is being prepared by 51420128609 on b7b300fd6. Check that the module matches the main Kit inputs before drawing. No change to the registered branch or the owner’s review.
- 2026-12-23T19:37Z Main b7b300fd6 has native input key 7adcb897d10b053364a0a898. The shared module run is 51420128609. Check by 19:54 UTC.
- 2026-12-23T19:41Z Verified macOS module job 158886298188 completed successfully on b7b300fd6. Check the combined design offscreen against that module separately from the registered design.
- 2026-12-23T19:43Z Preparing an isolated offscreen comparison of the same T994 design against b7b300fd6. The registered preview and pending review stay as they are.
- 2026-12-23T19:43Z The verified macOS module from run 51420128609 matches b7b300fd6 and input 7adcb897d10b053364a0a898. Both patches apply on a detached copy and the whitespace check passes.
  - The snapshot wrapper would run a new package installation with the local package stamp. Checking for an exact existing match before drawing.
- 2026-12-23T19:45Z For T544 give the failure title as the accessible name and keep the explanation as a description. The offscreen comparison is separate from these checks.
