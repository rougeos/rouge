---
id: T943
title: Files — Show links in Open and Save and navigate to a linked folder
status: in-progress
owner: Files dialogs agent
area: apps
created: 2026-12-23
updated: 2026-12-23T18:50Z
blocked: The nonvisual trial is complete. Waiting for Apps and Kit to review folder-link activation and the T659 design before production work.
parent: T659
---

## Goal

Kit T935 expects file links to be visible but disabled in Open and Save. A person can navigate through a folder link and see the real destination.

Files currently knows that a row is a link. The row alone does not say what it points to. Check the Kit interface for navigating without silently changing what a person confirms.

## Done when

- [ ] Keep links to files visible and disabled. Never select one or replace it with Save. Check broken links and loops in a generated folder.
- [ ] Open the real destination of a folder link and show its name and location. Preserve the Save draft and navigation history. Check inaccessible targets and a late answer when changing folders.
- [ ] Review the chooser with T935 and T941. Check the look with the owner through T659 and run both Linux targets before landing any production change.

## Log

- 2026-12-23T17:42Z started
- 2026-12-23T17:43Z Kit T935 says folder links await support from the Files list. FolderCache deliberately opens directory components without following links. Kit fs has no public folder-link resolution API.
  - Trying a generated Home only, resolving an explicitly activated folder link into exact directory keys, then passing the destination to the current navigation controller. No grants, broad link traversal or UI changes.
- 2026-12-23T17:45Z Linux arm64 trial with a generated Home, T936 dialogRequest and fileRequests, and the real useNavigation controller. The model kept all 16 link rows visible and out of the selection. T936 rejected forced link choices and both Save and Replace on link names.
  - The view moved to Projects/Actual with title Actual. Back restored the prior search, Forward returned to the destination, and the draft survived. Raw byte names stayed distinct from literal escapes.
  - Broken, cyclic and mode-000 links returned ENOENT, ELOOP and EACCES. Late answers were ignored after navigation, another activation, cancellation, editing, search, re-targeting a link or replacing a folder. The prototype opens no UI and production checks remain open.
- 2026-12-23T17:46Z Twelve repeat runs passed all 15 groups of nonvisual checks, with zero generated Home handles at the delayed answer and at completion.
  - The minimum Files change is an explicit, cancelable link resolution from a displayed row, then navigation by the verified real child keys. Keep general no-follow checks intact. Table.isDisabled excludes selection, but Table.onOpen only promises selected rows. An accessible way to enter a folder link needs review with Kit.
  - The trial and reproduction are under build/t943. The design, actual chooser integration and both target checks stay open.
- 2026-12-23T17:46Z blocked: The nonvisual trial is complete. Waiting for Apps and Kit to review folder-link activation and the T659 design before production work.
- 2026-12-23T17:47Z Kit T947 is checking keyboard and accessible activation. A folder link may be highlighted for navigation. Activating it or using Open on it alone should show the real folder. A mixed selection containing a link cannot be confirmed. Links to files remain disabled.
  - The trial kept all links out of the selection. Confirm the production behavior once Kit reports what Table does for each activation.
- 2026-12-23T17:49Z The table uses the dialog default button for Return. A screen reader press selects a row. The separate Open action is with Kit T947. Exclude disabled file links in the Files Select All command too, since its handler currently collects all row keys. T936 checks each row’s kind again at confirmation.
- 2026-12-23T17:52Z Kit checked with an actual Linux assistive client. A press selects, a double press opens and Return invokes the default button. The named Open action and reporting disabled and selectable rows are Kit work. The Files pattern is unchanged.
- 2026-12-23T18:50Z Kit T947 confirmed that a press selects and the accessible Open action selects then activates. Supply onOpen at the first render. Use the same rule for Return through the default button. A single folder link navigates, mixed links cannot confirm, and Files must omit disabled rows in its own Select All.
  - The Linux check used the Kit example. The actual Files chooser and design review remain open.
