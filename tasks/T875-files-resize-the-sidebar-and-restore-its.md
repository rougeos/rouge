---
id: T875
title: Files — Resize the sidebar and restore its width with the window
status: done
owner: apps-coordinator
area: apps
created: 2026-12-23
updated: 2026-12-29T04:45Z
parent: T822
preview: canvas kit/t875-files-design: Apps/Files/Browse Home; Apps/Files/Browse Home: narrow sidebar layout; Apps/Files/Browse Home: hidden sidebar
---

## Goal

Use the shared split view from Kit T822. A person can drag the sidebar divider, hide the sidebar and restore it. Keep the folder listing intact and let it use the rest of the window. Preserve the existing view and selection across changes.

## Thread

- 2026-12-23T15:59Z agent, iteration 1: Drag the divider next to Favorites, then hide and show the sidebar with the toolbar button. The narrow and hidden examples start with Documents selected.
  - At 680 × 360 the sidebar can use up to 200 points, leaving 480 for the list. These examples use sample files and reset when closed. Does the divider feel easy to find, and does the narrow layout leave enough room for filenames?
- 2026-12-26T09:16Z owner: That works.
  - When the sidebar items are longer, we'll need a standard way to truncate, as part of the base controls. I'd like to try doing this with a fade, like in [the reference app].
  - Also take inspiration on [the reference app] to materialize windows in the SQLite db, and save sidebar sizes per window + restore from most recent window when opening a new one.
- 2026-12-26T12:02Z agent, state: I’ll use each saved window’s width and inherit the most recent one for a new window. I’ve asked Kit about the shared fade for long labels.

## Done when

- [x] Compare a normal window with 680 × 360 in both appearances. Check the boundary between the scroll bar and divider, keyboard changes, Escape, focus on collapse and reopening from the toolbar. Run the design through its task before verification.
- [x] Restore preferred width and hidden state separately from the window record. Save a completed resize once. A narrow window and a cancelled drag must leave the preferred width intact. Exercise two windows and a restart.
- [x] Verify the approved behavior on the shared build and on an installed Files launch from main.

## Log

- 2026-12-23T14:55Z Kit confirmed in T822 that Files will be the first two-pane example. The divider will have an accessible label, and the content gets focus when a focused sidebar collapses. Use the 680 × 360 case alongside the normal window.
- 2026-12-23T14:58Z First check how Files currently saves the window and how the new Kit control reports width. The proposed width belongs with a window, separate from any folder preference still open in T637. Confirm compatibility before editing data formats.
- 2026-12-23T14:58Z started: Reviewing window records, migration compatibility and the first Kit T822 sample before proposing how to save sidebar width. No schema edits.
- 2026-12-23T15:00Z Inspected T822 e9fb167d1 and its panes list. The first trial reports completed changes and collapse separately. Sent #6532 to Kit about a no-op key at the narrow limit rewriting the preferred width, focus when hidden and the content card inset.
  - D501 makes this window state. Files starts a new key at 200 pt visible today. Propose that as the fallback for old rows, leaving T637 folder preferences untouched. Keep the T785 selection proof migration as v2 and add layout only in a later transaction step.
- 2026-12-23T15:00Z The existing browser launch guard checks both its navigation subscription and object identity while the desktop checks a destination. Adding layout fields to that query could cancel the open. Use a separate layout query and subscription against the same window key, and update only the changed layout column.
  - The sidebar can be tried in a canvas independently. Installed concurrent windows still need T820. Automatic key handoff remains T423 and T426. No schema or source changes.
- 2026-12-23T15:00Z Kit confirmed the narrow keyboard issue and corrected it in its trial. The unified content card will take its inset automatically. Hiding a pane should remove its children from Tab.
  - Current Table has no public focus ref. Asked Kit to coordinate T822 focus transfer with T871. A focused toolbar search should stay focused. Kit asked Files to wait for the trial before using the branch.
- 2026-12-23T15:00Z blocked: Waiting for the stable T822 trial and focus target. Sent Apps the window storage recommendation. No schema changes or design work on the trial branch.
- 2026-12-23T15:03Z unblocked
- 2026-12-23T15:03Z Starting independent window persistence on T785 6a20e117e. Keeping the visual control pending T822 and leaving T637 untouched. Only generated databases and nonvisual checks.
- 2026-12-23T15:04Z T822 #6560 now uses shouldAutoFocus in the content when a focused sidebar collapses. No Table focus ref is needed.
  - T785’s v2 guard rejects newer databases at startup and on each write. The proposed additive v3 upgrade preserves data, but v2 cannot keep writing afterward. Preparing an offline replay with the actual old implementation.
- 2026-12-23T15:06Z The first nonvisual run passed 53 checks and skipped four Linux or native cases. Two generated windows kept independent widths and visibility across restart. Resize plus collapse during a delayed folder request preserved both the request and the selection on Back.
  - The Files typecheck passed with the matching Kit TypeScript packages from 7660310d6 in scratch. Next is an interoperability replay using the actual v2 source and generated byte names.
- 2026-12-23T15:07Z The real 6a20e117e database upgraded to v3. Both rows and their existing proof were unchanged, including a raw parent and a byte key beside its literal escape. The old process refused a subsequent write and restart. Reopening in reverse order kept the independent sidebars.
  - An additional grouped resize revealed that comparing against the last committed snapshot dropped a second change back to the initial width. Moving the no-op comparison into SQLite fixed the focused regression.
- 2026-12-23T15:07Z Staged four nonvisual Files changes for review on kit/t875-files-sidebar-state. The repeat run passed 53 of 57 cases with four Linux or native skips. The scoped typecheck and whitespace check passed.
  - An unchanged preferred width, invalid width or repeated visibility value changed no SQLite rows. Kit remains responsible for sending no resize on a cancelled drag or a window clamp. No native control, installation, GUI or workflow ran.
- 2026-12-23T15:07Z blocked: Waiting for Apps review of the nonvisual patch and for T822 to stabilize before starting the design.
- 2026-12-23T15:08Z Signed and verified 051b604be on kit/t875-files-sidebar-state, based on 6a20e117e. The four-file diff matches the reviewed patch and the worktree is clean. No push.
  - The additive v3 upgrade preserves v2 windows and selection proofs. The old binary refuses further writes and reopening after upgrade. Pending T822 are actual keyboard, focus, cancelled drag and narrow-window checks.
- 2026-12-23T15:08Z blocked: Nonvisual state reviewed and signed. Waiting for the stable T822 control before integrating the sidebar design.
- 2026-12-23T15:10Z Verified the signed four-file change 051b604be and the clean merge with main. Sent Kit the independent persistence change for shared checking. The design waits for T822.
- 2026-12-23T15:34Z blocked: Kit shared run 51369992705 at 5dfa68d00 started at 15:32 UTC. Check the app results for both Linux architectures by 16:39 UTC.
- 2026-12-23T15:40Z Reviewed Kit T822 at 9cb4591e6. Its width on release and independent collapse match the window controller in 051b604be. Sent the narrow-window and cancelled-collapse cases to Kit. Await a stable control before a Files design round.
- 2026-12-23T15:49Z unblocked: Kit T822 is ready for a Files design trial at 0483bfb38. Trying it separately from the saved width change under test on 51369992705. The Kit design review and both landings are still open.
- 2026-12-23T15:50Z Starting a separate Files drawing with Kit T822 at 0483bfb38 and the reviewed sidebar state from 051b604be. Generated listings only. The existing joint run and its source stay unchanged.
- 2026-12-23T15:54Z First offscreen Files drafts drawn in both themes using the existing Mac snapshot host, without opening a window. The reviewed state from 051b604be is in 5dfa68d00. The T822 components and renderer focus change are isolated under build because the complete older renderer lacks other Files dependencies.
  - The 980 × 600 view uses 200 points. At 680 × 360 a 280 point preference shows 248 points. The hidden entry draws a full-width listing with the same generated selection. Considering more room for filenames at that size. Scoped Files typecheck passed. Sent the draft for review. Interaction and persistence checks remain for after design approval.
- 2026-12-23T15:54Z A second drawing reserves 480 points for Name and Kind together. At 680 × 360 this limits the sidebar to 200 points and gives the filename column another 48 points. Sent both alternatives for review. Only the three Files view and canvas files differ.
- 2026-12-23T15:54Z blocked: Waiting for the Apps coordinator to choose the compact layout before a local design commit. Kit’s own design round is also open.
- 2026-12-23T15:55Z unblocked: Compared the normal, narrow and hidden layouts in both themes. Use the 480 point minimum listing for the design trial. It gives filenames another 48 points at 680 × 360 while preserving the wider saved sidebar preference.
- 2026-12-23T15:56Z The trial on the joint source exposed conflicting changes to two Kit window files. Apps approved a clean design base instead. Use T822 at 0483bfb38 and merge only the four reviewed Files state files at 051b604be, leaving the earlier draft base safe. No Kit code changes.
- 2026-12-23T15:57Z Signed the clean prerequisite merge 7841f66a4 on the isolated design branch. Checked the focused canvas routing from this worktree using the project’s kit and apps roots. Both framework imports resolve to the actual checked-out source. The Mac module matches the branch’s inputs and the existing workspace packages match the lock.
  - The Files typecheck passed. Reviewed all three final entries in both themes. The content minimum is 480 points. At 680 × 360 the sidebar takes 200 points, and when hidden the table reaches the left card inset. The earlier draft had a different outer window hairline from its Kit dependencies.
- 2026-12-23T15:57Z Signed e80972007 locally on kit/t875-files-design. Only the three Files design files changed. Final entries are Browse Home, Browse Home: narrow sidebar layout and Browse Home: hidden sidebar. The worktree is clean.
  - Sent the drawings to Apps for review. No registration, owner message, window, behavioral check, push or workflow. Keyboard, focus and persistence still need verification after approval.
- 2026-12-23T15:59Z preview: canvas kit/t875-files-design: Apps/Files/Browse Home; Apps/Files/Browse Home: narrow sidebar layout; Apps/Files/Browse Home: hidden sidebar
- 2026-12-23T15:59Z Reviewed all six final drawings at e80972007. The 480 point minimum keeps 48 more points for filenames in the compact window. The hidden example keeps the same selection and fills the card. Verified both signatures, the focused titles and the clean design worktree.
- 2026-12-23T15:59Z blocked: Waiting for the sidebar design review. After approval, check the keyboard, focus, cancelled drags and saved widths with Kit T822 on both Linux targets.
- 2026-12-23T16:01Z The separate width and visibility checks are also in shared run 51375569159 on 1fb2b3752. The design worktree remains separate from this run.
- 2026-12-23T16:32Z The saved-state checks passed on arm64. Kit Quick Look prevented x86_64 from starting in that run. Run 51380399829 includes the correction. No change to the design review.
- 2026-12-23T16:54Z The sidebar state code landed in 4ce887d5f. The shared arm64 Files tests passed. The x86_64 check and interaction with the actual divider remain open. The design review is unchanged.
- 2026-12-23T17:23Z Checked the two unit logs from 51380399829 at 2b074cd70 against the Apps files on main. The five app suites passed 326 checks per Linux target. Two checks for a missing decoder skipped because it was present.
  - The x86_64 job failed in the separate Kit app-name monitor. Kit confirmed the five-second delay is tracked in T937.
- 2026-12-23T19:03Z The later x86_64 Files suite passed in 51398035679. The current divider and the design review still need separate checks.
- 2026-12-23T19:45Z T997 confirmed the separate T822 split view is still needed on b7b300fd6. Retain the registered design until integrating that control.
- 2026-12-26T14:19Z started: The owner approved sizing. Follow D530 for each window’s width and use the most recent window for the initial value.
- 2026-12-26T14:19Z blocked: The shared long label treatment is in Kit T1626. Apply it to the approved sidebar alongside the saved widths and divider checks.
- 2026-12-26T16:36Z unblocked: The owner approved sizing and collapse. T1720 now supplies the saved width. Check their integration while the shared fade design stays with Kit on T1626.
- 2026-12-26T16:36Z started: Apply the approved T875 layout on the T1720 candidate, retain the current launcher and check saved dimensions and keyboard behavior separately from long names.
- 2026-12-26T16:36Z Reviewing the approved e80972007 sizing and collapse on 51b1cafe4 against the saved layout and the current Kit split view. The registered preview stays separate.
  - The owner said on 26 December 2026, “That works.” Shared fade for long labels remains with Kit T1626.
- 2026-12-26T16:38Z 51b1cafe4 and main do not export SplitView. T822’s panel iteration f98feda13 still awaits review. Its two-pane API keeps the approved sizing, so the Files patch can proceed, with that exact Kit change in a private check copy only.
  - T1720 preserves hidden state in each restored row. A fresh browser inherits view and width only and starts visible. The current Browse Home fixture must also fake the saved sidebar controller to render.
- 2026-12-26T16:40Z Ported the 160–320 pt sidebar, 480 pt listing minimum and toolbar control. The current reveal, listing, navigation, shortcuts and launcher stay in place. Added only a sidebar fake to the existing Browse Home entry.
  - With T822 in a private copy, the Files types and five existing table checks passed. A first headless trace saw 200 → 252 → cancel restore 200 without a save. Release at 280 saved 280 and Return on the focused divider produced a focus request for the file table.
- 2026-12-26T16:40Z As in T161, the private app’s name in the owner’s words appears here as “[the reference app]”.
- 2026-12-26T16:42Z The mounted Files check now records its own SQLite sidebar updates. The first counter included an unrelated window change, so the fixture now records only the two sidebar columns. The narrow limit was 200 pt, the extra step stored nothing, Return kept the 280 pt preference while hiding, and the toolbar reopened it at 280. The next step stored 279.
  - Strict Files types passed on the private T822 combination. The five scoped local suites passed 165 and skipped 22 platform cases, including the existing restart and two-window checks among the passes.
- 2026-12-26T16:43Z checked: Restore preferred width and hidden state separately from the window record. Save a completed resize once. A narrow window and a cancelled drag must leave the preferred width intact. Exercise two windows and a restart.
- 2026-12-26T16:43Z Repeated with a 280 pt preference in the 680 pt window. The divider reported a 200 pt limit. A canceled move to 180 pt and an adjustment at the limit saved nothing. Hiding moved the requested focus to the table. Reopening did not request another focus change. Selection and table identity survived. The updated table suite passed three more times.
  - Files-only patch ready for review. Kit T822 must supply SplitView before it can land. T1626 owns long names. Scrollbar hit testing, real keyboard input, installed focus, shared builds and launch from main remain open.
- 2026-12-26T16:45Z Reviewed the Files-only change in local 5ce08fc4b. In an isolated copy with Kit T822 at f98feda13, I repeated strict types and 165 targeted passes with 22 skips. The full Files suite passed 605 cases with 96 platform skips.
  - The test captured one sidebar save on release, kept 280 pt preferred through a 200 pt limit and cancellation, and preserved the same table and visit on collapse and reveal. The generated input cannot check the physical scrollbar edge or desktop focus.
- 2026-12-26T16:45Z blocked: The main Kit package still lacks SplitView (T822). Recheck the approved sizes and focus on that landing. T1626 covers the shared fade. The registered preview remains on its original branch.
- 2026-12-28T15:42Z Checked T822 in Kit 63 at c096ddacb against the approved Files sidebar. The resize and collapse callbacks still fit. Mark Places with isSidebar so the divider and background follow the sidebar.
  - Keep the 160–320 pt preference, leave 480 pt for the listing and save only a completed adjustment. Kit T1626 has landed. Recheck dark and light appearances, focus and the scroll bar edge once SplitView reaches main.
- 2026-12-28T15:42Z blocked: Waiting for Kit 63 to land SplitView (T822) on main. Then check the approved sidebar with the current Files views and saved window state. Keep the separate preview intact.
- 2026-12-28T15:46Z unblocked: The Kit 63 candidate exports SplitView. Prepare the port there while the joint build runs. Leave installed verification for the merged build.
- 2026-12-28T15:46Z started: Port the approved 5ce08fc4b change onto c096ddacb in kit/t875-live. The registered preview and T2419 are separate.
- 2026-12-28T15:48Z Kit 63 draws the content card inside SplitView. The older extra WindowContent would add a second inset, so the sidebar alignment check will target the Kit panel.
  - The toolbar also serves file dialogs. Keep its sidebar control with the browser actions and preserve the current List, Icons, Columns and inline edit handlers.
- 2026-12-28T15:50Z The port passes Files types and all 14 table checks with Kit 63. A generated 980 × 600 browser saved 280 pt once. At 680 × 360 the divider reported 200 pt and the next step and canceled drag made no writes.
  - Return requested focus in the listing, then the toolbar restored the sidebar without taking focus. After widening, the divider reported 280 pt again and the next key saved 279.
- 2026-12-28T15:51Z Files-only port ready for review on kit/t875-live. Eight scoped Node suites passed 215 checks with 22 platform skips. Strict Files types, German and Korean catalog checks, the Linux check’s syntax and git diff --check passed.
  - The mounted checks preserved selection across all three views, restored two independent sidebar layouts after reopening and kept a rename draft through a toolbar toggle.
  - A host request for focus in the listing is visible in the trace. Check the actual focus target in nested Columns, scroll bar hit testing, both appearances, the shared build and installed launch separately.
- 2026-12-28T15:54Z Reviewed the sidebar and applied it over the T2419 name fields on the Kit 63 base. The two catalogs retain all 117 active messages each.
  - The focused local run passed 215 checks with 22 skips. It covered a cancelled drag, narrow width, two reopened windows and a rename while hiding the sidebar. Linux input and pictures are next.
- 2026-12-28T15:57Z The combined Files tree passes types, bundle, structure and localization. The first full Mac test run had a five-second quit timeout in launches.test.mjs and a window-count failure in the following test.
  - That file replaces the Files view with its own host. It passed three full repeats alone, 96 passed and 10 skipped each time. Repeating the whole suite and checking real input on Linux.
- 2026-12-28T15:58Z Signed Files change 9b9f10441 on kit/t875-t1126 follows T2419. Confirmed its parent has the same Files tree as 62c86af76.
  - The whole local suite passed on repeat with 731 passes and 100 skips. Hosted Linux arm64 run 52331440914 checks the app, sidebar actions, restoration and both appearances at two scales.
- 2026-12-28T16:01Z Linux arm64 52331610770 passed 831 Files tests with one platform skip. I inspected the running app before and after hiding the sidebar. In Projects with Map.pdf selected, Return on the divider moved focus from column 1 to Home in column 0. Down then left Plan.txt unselected.
  - SplitView takes the first focusable child in the remaining pane. Asking Kit for a way to return to the current folder.
- 2026-12-28T16:04Z Linux 52331440914 passed the divider key and scroll bar boundary checks. I compared 980 × 600 and 680 × 360 light and dark, hidden and restored. Escape returned 260 to 200. Releasing at 280, narrowing and widening gave 280, 200, 280. A selected PDF stayed selected.
  - Kit accepted T2426 for build 64. Use the active column reference already used by Rename. The first run separately counted icons as rows in T1126. The repeat is 52332423512.
- 2026-12-28T16:04Z Reproducing the T2426 focus case in the Linux Files check with Documents, .private and Guide.md. Use the active column reference already used after Rename and run the new check last so a wrong Down cannot disturb other visits.
- 2026-12-28T16:05Z The content pane now supplies focusTarget: column for Kit T2426. The new Linux check selects .private in Documents, focuses the divider, hides it with Return and expects Down to select Guide.md.
  - The check reopens the sidebar even if focus went to Home. Python syntax and git diff --check passed. Types and running the regression need the T2426 candidate.
- 2026-12-28T16:07Z The Files caller and the nested Documents regression are in signed 66c56df9c after T2419 and Kit 808761b5b. Mac passed 731 tests, skipped 100, and passed types, structure, catalogs and bundle.
  - 52333010304 replays the failing branch example. The previous trial lacked a compositor. Verified the Files tree and split view are identical at a60b9c4be on landed Kit 63. Runs 52333161340 on arm64 and 52333146511 on x86_64 require the compositor before checking restore.
- 2026-12-28T16:10Z 52333010304 passed the Linux focus regression on 66c56df9c. In the pictures, Map.pdf stayed selected when the divider disappeared. Down selected Plan.txt in Projects. I also checked the Icons selection and reopening the sidebar.
  - The Documents check likewise kept focus in column 1 and selected Guide.md. All 98 judged checks and 831 unit tests passed. One unit test skipped and restore was unjudged without a compositor.
- 2026-12-28T16:10Z checked: Compare a normal window with 680 × 360 in both appearances. Check the boundary between the scroll bar and divider, keyboard changes, Escape, focus on collapse and reopening from the toolbar. Run the design through its task before verification.
- 2026-12-28T16:11Z With the Kit 63 compositor required, arm64 52333161340 and x86_64 52333146511 each passed 831 Files unit tests and 108 desktop checks, including all ten sign-in restore checks. The missing-helper unit case is Mac-only. The two Linux Home screenshots in each appearance matched across architectures.
  - Sent Kit the signed 66c56df9c alone for build 64, after T2419 and T2426. The tested a60b9c4be on main’s modules has identical Files and SplitView sources.
- 2026-12-28T16:11Z blocked: Waiting for Kit 64 to land 66c56df9c with T2426. Verify sidebar widths and keyboard focus from an installed Files launch on main.
- 2026-12-28T16:42Z Kit 64b run 52336394829 has a failing test of the CI status command on arm64. Its call to report_desktop is missing the second argument. Told Kit. The two compositor builds passed. The final combined run is still needed.
- 2026-12-28T16:44Z Kit confirmed the final build 64 tree repairs the CI command test and checks both forms of the call. Awaiting that run and the installed window.
- 2026-12-28T16:46Z Desktop 52336643063 at 26d86e948 passed eight parts on each architecture. The Files tree matches 66c56df9c. Kit 52336394829 passed Files behavior, pictures and the launcher shard on arm64. The CI command test still makes this intermediate run red.
- 2026-12-28T16:48Z Final verdict for the intermediate 52336394829 was a single failure in the arm64 CI status test. All ten behavior shards passed. The x86_64 Kit jobs did not run after that failure. Awaiting the revised build 64.
- 2026-12-28T17:18Z Kit 64 landed at 642944739. The complete Files tree matches 66c56df9c. Main run 52345559535 is in progress. OS plans to include this desktop in image 21.
- 2026-12-28T17:18Z blocked: Waiting for the installed image with Kit 64. Verify drag, restore and collapse in two windows and keyboard focus in Columns after hiding the sidebar.
- 2026-12-28T18:14Z The Files tree at 642944739 matches the reviewed 66c56df9c byte for byte. Kit 52345559535 and desktop 52345565233 passed on both architectures. T2426 is on main. The two-window check still needs image 21.
- 2026-12-28T21:01Z Test PC image 1.20261228.8253 restored the widened Documents sidebar in Columns and the original Downloads sidebar in Large Icons after sign-in. The width difference was 70 points. Asked OS to hide the sidebar and exercise keyboard movement in Columns.
- 2026-12-28T21:01Z blocked: Waiting for the installed collapse and keyboard check in Columns. Independent widths and restoration passed on image 8253.
- 2026-12-28T21:05Z On the installed Kit 64 desktop I compared Columns before hiding the sidebar, while hidden and after reopening from the toolbar. Trip Plan.md stayed selected and visible in the last column. The other window stayed unchanged.
  - OS observed Up and Down moving selection. The installed pictures show the keys before hiding. The separate Linux check 52333010304 verified Down after hiding with Return on the same Files sources.
- 2026-12-28T21:05Z checked: Verify the approved behavior on the shared build and on an installed Files launch from main.
- 2026-12-28T21:05Z done
- 2026-12-29T04:42Z Owner feedback from Station01 (2026-12-28): 'Not sure I ever validated a collapse sidebar button in the files app.' Verify whether a visible collapse-sidebar button was added without visual approval; remove it unless approved in a design round.
- 2026-12-29T04:45Z Checked the owner’s question against the design branch and thread. Iteration 1 on 23 December explicitly asked to hide and show the sidebar with the toolbar button. Its FilesToolbar used the panelLeft button. On 26 December the owner replied “That works.” and asked for truncation and per-window widths.
  - The current button came from that preview in 74461a6c5d. The reply concerned the whole interaction. There was no separate vote on the icon.

## Result

The two sidebar widths survived sign-out on the test PC. Hiding and showing the sidebar preserved the selection. The keyboard regression passed on Linux and both architectures passed the Kit 64 checks.
