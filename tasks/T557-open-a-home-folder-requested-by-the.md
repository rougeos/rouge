---
id: T557
title: Open a Home folder requested by the desktop in Files
status: in-progress
owner: Files lifetime agent
area: apps
created: 2026-12-22
updated: 2026-12-22T19:48Z
blocked: Waiting for Kit T569 and T558 to integrate the checked folder requests into the real launcher. T562 is on main.
parent: T117
---

## Goal

Handle a supported folder request from the desktop through the Kit launch interface. Preserve the first Files window’s read-only scope in Home and keep an existing view intact if a request cannot be handled.

Coordinate the request format, focus rules and limits with Kit T486. The visibility of locations outside Home remains a separate OS question (Q31).

## Done when

- [ ] A request for a supported Home folder opens the intended folder on a fresh launch and in a running process without a window.
- [ ] Verify behavior for missing, unsupported and out-of-scope locations, including a request made while another view is open. Show that an unsupported request leaves that view intact.

## Log

- 2026-12-22T17:55Z Kit T558 will add a declaration for supported requests and refuse unsupported ones before launch. Until then, Kit T486 acknowledges delivery on the bus even when the app cannot open a path. T552 handles that as activation only, leaving the supplied paths untouched and preserving any existing view.
- 2026-12-22T18:27Z OS confirmed the desktop can identify file types on the lab image, but the installed desktop application cache is missing. OS T564 covers generation and refresh of that cache for native and Flatpak applications. Keep MIME declarations in the desktop entries supplied through Kit T558.
- 2026-12-22T18:38Z Reviewed Kit proposal f0352552. The T552 check in reopen.py currently expects an unsupported request to reach Files. Once Kit refuses these calls early the same check needs to verify the refusal and unchanged selection.
  - Coordinated the test update with Kit T558. Keep the folder declaration out until Files can handle it.
- 2026-12-22T18:38Z Kit confirmed the T558 branch will include the Files test change once T552 lands. The Apps coordinator will review it before the merge.
  - While Files declares no file types, verify com.rougeos.Launch.OpensNothing, no callback to Files and an unchanged view. Add inode/directory only in T557 with the working handler.
- 2026-12-22T18:56Z started
- 2026-12-22T18:56Z Read Kit proposal f0352552 and the Files lifetime implementation at 25a3298d. Kit’s MIME gate follows links and acknowledges delivery before the Files handler. The app still needs its own no-follow check and must avoid opening Home first on cold Open.
- 2026-12-22T18:57Z Suggested first scope is exactly one absolute UTF-8 folder inside Home, including Home itself. Match on a component boundary. Reject parent components, NUL, links at every level, unreadable or replaced targets, multiple paths as a whole, and all outside locations. Never decode UI labels or interpret byte markers in launch data. Literal replacement characters remain valid names.
  - Register onLaunch before opening any window. Route Activate to the usual fresh Home or existing view. For Open, pin the candidate through FolderCache.prepareForOpen and check its snapshot before writing or mounting. On success insert the requested folder directly for a new key or use the current window’s normal navigation and history. Preserve an identical visit. Release the pin on subscription or cancellation. Serialize launches and discard late results after close or navigation.
- 2026-12-22T18:57Z Kit feedback for the coordinator: the CLI resolves paths lexically before Kit sees them. It can erase a link followed by a parent component. Keep absolute paths verbatim, prefix relative ones with the original working folder, and check CLI and bus parity for links, empty arguments and malformed bytes. Kit currently raises the window before an app-level refusal. Preserving the view does not guarantee unchanged focus or a refusal returned to the caller.
  - Test ordinary cold Open, the first bus Open, a closed-window rename and immediate reopen, and an open window with selection, search, sort and history. Assert exact first rows and key ownership through close and session end. Exercise a replaced link, missing and out-of-scope targets, multiple paths, invalid URI bytes and rapid calls. T558 first checks OpensNothing while Files declares no kinds. Add inode/directory only with the working handler.
- 2026-12-22T18:57Z Confirmed that the command line folds link/../x before delivery while the desktop bus preserves it. Reported the discrepancy to Kit T558. The existing Files view must stay intact on refusal. Kit can already have raised its window by then.
- 2026-12-22T18:58Z Kit accepted the CLI and desktop path checks, empty argument handling and focus on early refusals for T558. A folder outside Home can pass a type check and still be refused by Files. Flagged that later focus case separately.
- 2026-12-22T18:58Z blocked: The review is complete. The launch and refusal integration needs Kit T558. T552 activation is still under test and the generated window settings in T562 come first.
- 2026-12-22T18:58Z Kit confirmed that an early refusal by file type will leave focus alone. A later refusal by Files can still raise the window because delivery comes before the app checks the request. Keep the content and selection unchanged until Kit can wait for the handler before raising a window.
- 2026-12-22T19:13Z unblocked: T552 is on main and T562 has a reviewed branch. The Home folder validation and first-window state checks can advance on their own while Kit resolves T569 and implements T558. Hold integration of the desktop declaration for T558.
- 2026-12-22T19:14Z Started the internal pieces on a separate branch from 5ee194c5. Reusing FolderCache’s descriptor walk, watch and stamp checks. The saved row can take the validated relative path at insertion. No MIME declaration or launch wiring while T558 and T569 are pending.
- 2026-12-22T19:15Z The first internal checks passed on isolated Linux. Folder requests now pin the listing for handoff, refuse invalid input, and use the existing descriptor walk to catch a warm ancestor replaced by a link. Aborting a pending read prevented a late result. A SQLite trigger rejected any intermediate Home insert and the direct requested path still opened and survived quit. No launch handler change.
- 2026-12-22T19:16Z Signed local 1754e699 on kit/t557-files-open. All four source and test files matched their checksums on isolated Linux. Offline install, TypeScript, 32 Files tests and the production bundle passed. Covered Home itself, an unreadable listing, multiple paths, internal byte keys versus literal names, an oversized listing handoff, immediate close and quit, and unchanged existing selection.
  - The checks exercise the Files cache and SQLite directly. Kit delivery, actual window history, focus and the compositor close race remain for integration. No manifest, launch callback or visual change.
- 2026-12-22T19:16Z blocked: Waiting for Kit T558 and T569 and the T562 base before connecting folder requests and checking cold launch, activation and navigation in the running app.
- 2026-12-22T19:17Z The coordinator reviewed the four-file change, signature and 32 passing tests at 1754e699. Home is the empty relative path and refusal is undefined. The caller needs to release the temporary cache subscription on cancellation or after the view subscribes.
  - Keep the desktop declaration off until the Kit launch changes land. The tests here exercise storage and the folder cache. They do not yet prove delivery to the running app.
- 2026-12-22T19:48Z The T562 prerequisite is on main at 9b431d416. The internal folder checks from 1754e699 remain local. Public requests still need T558 and the early-close handling in T569.
- 2026-12-22T19:48Z blocked: Waiting for Kit T569 and T558 to integrate the checked folder requests into the real launcher. T562 is on main.
