---
id: T997
title: Apps — Check existing previews against the latest Kit changes
status: done
owner: t997-apps-kit-review
area: apps
created: 2026-12-23
updated: 2026-12-23T19:45Z
parent: T854
---

## Goal

Kit b7b300fd6 changed style validation, minimum window size and player identity. Check the active Apps designs and open implementation branches as well as main. Keep the current owner previews intact.

T994 prepared the Files recovery patch on an earlier renderer. Identify whether the current module is available and what that design still needs.

## Done when

- [x] Identify the covered commits and screens. Record concrete compatibility problems and where a preview still relies on a separate control or older host. Keep findings about running the app separate from source inspection.
- [x] Report necessary changes to Apps and Kit and connect each to its task. No unreviewed visual changes or launch on the owner’s display.

## Log

- 2026-12-23T19:35Z started: Comparing main, registered app previews and open local implementation branches against Kit’s listed changes. Source-only review and local module stamps. No preview changes or workflow queries.
- 2026-12-23T19:37Z Mapped the 16 T854/T855 previews plus T866 and T875. Kit b7b300fd6 and c6471b11f both require 7adcb897d10b053364a0a898.
  - The local main and prebuilt module stamps have no match. T994 still needs a comparison on the current host. The earlier drawing used 171946f81. Workflow availability is a separate coordinator check.
- 2026-12-23T19:41Z Kit’s b7b300fd6 style transform read 335 style-bearing sources across saved branch snapshots and local overlays, including all 18 registered previews. No errors or warnings for T679/T700. Counts include repeated files. No build or app launch.
  - T825 and T439 found no player.current or removed launcher minSize consumer. Keep the usual minimum in each app manifest. T643 declares 500 × 320. T910’s trial package alone has no kit block, so retain that minimum in the packaged app.
- 2026-12-23T19:41Z Four Files previews still need separate Kit controls on this baseline. T771 uses T772 Table.isAbsent for a selectable uninstalled app. T775 uses T777 IconGrid. T797 uses T804 ProgressBar. T875 uses T822 SplitView and SplitViewPane.
  - T643 uses a draft comparisonGap in previewToolbar and the spacing sample. Use the settled T667 ToolbarTitle gap on integration. Keep the comparison inside the original preview.
- 2026-12-23T19:42Z The 18 registered designs below were read with their local sources, including unsaved changes in T524, T634, T643, T644 and T650. The hashes identify the base of each worktree.
  - Notes T496 8874f63db, Onboarding T497 9b5df95a0, Task Manager T506 317c56f10, Store T508 9f16f65c1, Preview T643 b2cfac5a1 and Storage T802 a8348a58c.
  - Browse Home T484 47ddf11b9, thumbnails T524 81ba6ae47, rename T634 4626b5c26, Open With T644 31e6cde12, Quick Look T650 ba701aae5, Downloads T658 b33471051 and Attach or Save T659 919d00373.
  - Apps T771 b86304bbc, Folder Views T775 0b666cabb, transfers T797 e4f621713, recovery T866 9ebcbf7b0 and sidebar T875 e80972007. The source inventory covered 129 refs including main plus 29 local snapshots. No native or runtime claim.
- 2026-12-23T19:42Z Files still defines go.back and go.forward on b7b300fd6. It does not spread STANDARD_COMMANDS, so no duplicate entry. Keep T967 when joining Files designs. Its a27d7f1c2 primary change and 1703eb1df alternates appear together with Kit T548 on 87ea5bb0b. The alternate keys are absent on the baseline.
  - Store T508 has a local Back button. Connect the standard command to available history. Storage T802 only simulates Back in the canvas. Let Settings own navigation on integration. Setup T497 uses Back for a previous step, separate from browsing history.
- 2026-12-23T19:42Z T947 selects and opens in one call. T644 checks the previously selected key before opening a file. Use the invoked key and wait for a matching current selection before dispatching T921. Never open the earlier file.
  - In T659 let the default action enter a selected folder from the table. Attach currently disables itself and Save submits the draft. Preserve text field submit and distinguish navigation from granting a folder. Select All is off in the sample chooser and T943 filters disabled links.
  - For Kit review, Table offers Open on all enabled rows when onOpen exists. Browse Home only acts for folders. Table guards a press during T634 editing but its accessible Open calls selection first without that guard. Check availability and the edit guard in T947. This is a source finding.
- 2026-12-23T19:42Z Use T861 cut middle on Name in T866 and shared listings, titleCut middle in T775 columns and the two-line treatment inside T777. Keep exact row keys, edit values and T797 conflict details. T524 can use Table pictures, while T642 owns the edge. T644 needs a new look with T860 Dialog. T650 and T659 sample Quick Look callbacks still include no-ops.
  - Use the title for the accessible name and the explanation as aria-description in Notes empty and failed saves (T496), Store empty catalog (T508), retained data (T771) and failed folders (T866). T506 has a single short status and no row Open. T544 adds no required import.
  - Shared with the coordinator for routing. No visual change or launch. The coordinator has located a matching workflow module for a separate T866 drawing.
- 2026-12-23T19:42Z checked: Identify the covered commits and screens. Record concrete compatibility problems and where a preview still relies on a separate control or older host. Keep findings about running the app separate from source inspection.
- 2026-12-23T19:42Z checked: Report necessary changes to Apps and Kit and connect each to its task. No unreviewed visual changes or launch on the owner’s display.
- 2026-12-23T19:45Z Reviewed the Table and Files callbacks. Sent the edit and availability cases to Kit T1001. Recorded the triggered selection and folder handling in T644, T659 and T943 and linked the remaining preview concerns in their tasks.
- 2026-12-23T19:45Z done

## Result

Recorded the source review of all 18 registered previews in f32affa45. No new style errors, retired minimum options or old player references surfaced.

Kit confirmed the accessible Open and rename problems in T1001. The affected Apps tasks carry the other findings. Integrated controls and real launch checks are still ahead.
