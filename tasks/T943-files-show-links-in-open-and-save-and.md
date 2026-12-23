---
id: T943
title: Files — Show links in Open and Save and navigate to a linked folder
status: in-progress
owner: Files dialogs agent
area: apps
created: 2026-12-23
updated: 2026-12-23T19:03Z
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
- 2026-12-23T18:51Z unblocked
- 2026-12-23T18:51Z Rehearsing the new Kit guidance with generated Linux links. Keeping selection distinct from activation and checking delayed target changes before navigation.
- 2026-12-23T18:53Z On the newer Files request from T966, 10 of 16 generated links were selectable for navigation. Selecting alone left the folder unchanged. Same-turn selection and Open reached the verified destination, as did Return. Select All excluded six disabled links, including a broken target, loop and inaccessible directory. Eight stale activations did not navigate. Checking a folder becoming a file during activation and the cost of classifying only visible keys.
- 2026-12-23T18:54Z Five repeats passed all 18 nonvisual groups on Linux arm64. A folder link that became a file during activation could neither navigate nor confirm. Disabling it left the old key in the request until explicitly cleared. Keep that action blocked when reconciling the selection.
  - The generated 240-link listing was ready in 1.26 ms. With two concurrent walkers, 24 visible links cost 3.86 ms median versus 35.52 ms for all 240 over six alternating passes. Kit already reports visible keys. The missing fact is which exact link keys safely navigate inside Home, with a fresh check of the destination on activation. Shared findings with Apps.
- 2026-12-23T18:54Z blocked: Awaiting Apps and Kit review of link classification and navigation. Production, T659 design and both-target checks remain open.
- 2026-12-23T18:55Z Reviewed all 18 groups and the measurements. T976 asks Kit who will supply the folder lookup. The old link key can remain selected after the target becomes a file. Clear the invalid choice and require a new action. Never confirm the remaining subset automatically.
- 2026-12-23T18:55Z blocked: Kit T976 covers the source of link targets. The visual design, real keyboard and assistive activation and both target checks remain with T659 and T943.
- 2026-12-23T18:57Z Kit assigned T976 to t641-rename. Agreed on a cancellable lookup of visible links inside Home, with a fresh single lookup on activation. Work on the request controller can proceed against a stand-in before the Kit operation is available.
- 2026-12-23T18:58Z unblocked
- 2026-12-23T18:58Z Starting the nonvisual chooser controller on 3818613bc with a supplied T976 lookup only. Existing general no-follow navigation and the live app will remain unchanged.
- 2026-12-23T19:03Z First injected controller run passed 54 Linux arm64 request and navigation checks using real directory handles. It covered a transient destination failure then explicit retry with the selection unchanged, an empty path for Home, cancellation and stale choices. Production still has no link lookup. Extending the focused scratch checks to batch boundaries and byte keys.
