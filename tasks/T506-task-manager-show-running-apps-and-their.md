---
id: T506
title: Task Manager — Show running apps and their resource use
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-22
updated: 2026-12-28T11:20Z
blocked: Kit T1661 supplies expandable rows, T2337 supplies app icons in the table, and T1151 supplies the original launches and desktop actions with T662. The owner approved iteration 6. Check the installed window with OS in T853.
parent: T118
preview: canvas kit/t506-disclosure: Apps/Task Manager/Running apps
---

## Goal

Use T464 and Q503 to agree on which processes appear. Reuse desktop activity information where available. Review actions separately with the owner.

## Thread

- 2026-12-23T12:11Z agent, iteration 1: Running apps shows 12 fictional apps with generated readings. No live processes are read or controlled.
  - Try searching for Splice Room and sorting by CPU or Memory. In this sample, 100% CPU means one full core.
  - your turn: Does this layout work for comparing apps, or what would you change?
- 2026-12-23T14:13Z owner: Position of the texts at the bottom are weird.
- 2026-12-23T14:13Z agent, state: seen
- 2026-12-23T14:13Z agent, state: I’m checking the two labels at the bottom together and at narrower widths. I’ll keep the table and search unchanged.
- 2026-12-23T14:15Z agent, iteration 2: I grouped the sample label and CPU explanation into one centered line below the table. It stays centered at the minimum window width. The table and search are unchanged.
  - Does the spacing feel right now?
- 2026-12-24T01:16Z owner: Does the text as it stands here really bring anything? If not, remove it. Also, let's add buttons to terminate.
- 2026-12-24T01:16Z agent, state: The footer repeats the sample instructions. I’ll remove it and try Quit and Force Quit for the selected app. These will act only on the sample apps. I’ll keep the CPU explanation with the column if it needs one.
- 2026-12-24T01:23Z agent, iteration 3: I removed the footer and put Quit and Force Quit next to Search. Select Splice Room and try Quit. Then select another app and try Force Quit. The warning names the app and defaults to Cancel.
  - Only the twelve sample apps in this preview can disappear. No real apps are read or stopped.
  - Does the placement work for you, and is the difference between the two actions clear?
- 2026-12-26T11:55Z owner: After I clicked quit, it focused the search. But apart from that, this is good enough for now.
- 2026-12-26T12:01Z agent, state: I’ll trace why Quit moves focus to Search. T1148 also covers expanding an app to see its individual launches.
- 2026-12-26T13:23Z agent, iteration 4: Select one of the two times under Splice Room and press Quit. That copy should disappear and focus should return to the table. Please check whether Search still takes focus.
  - Double-click Horizon or press Right to see each copy. Select the app row for the group action. The expansion arrow and indentation are still coming from Kit. Only sample apps can quit here.
- 2026-12-27T04:03Z owner: The doubleclick to expand is not obvious at all. Let's instead take inspiration from the finder list view where an item can both be selected, and also expanded collapsed when clicking specifically on the chevron.
  - 2 copies text is not really obvious. Maybe 2 processes?
  - Let's indent the subprocesses so that it's clear they're under the parent.
- 2026-12-27T04:04Z agent, state: I’ll make the chevron the click target for expansion, leave a click on the row for selection, and indent each child. I’ll try “2 processes” in the sample. Kit’s shared table needs the chevron first (T1661).
- 2026-12-27T04:50Z agent, iteration 5: Reopen Running apps. Click Horizon to select the group, then use its chevron to show three indented processes. Try selecting one time and closing the group. Quit should clear rather than target the whole group.
  - Do the process counts and indentation make the two levels clear? These are sample processes.
- 2026-12-28T09:23Z owner: Indentation and chevron are good.
  - Let's not update the button copy depending on what's selected.
- 2026-12-28T09:24Z agent, state: I’ll keep the chevrons and indentation and use Quit and Force Quit for every selection. The confirmation will still say which processes it affects.
- 2026-12-28T09:26Z agent, iteration 6: Do the fixed labels look right now? In Running apps, select Splice Room and then one of its indented rows. The toolbar keeps Quit and Force Quit… in the same place.
  - Force Quit… shows the process count for the group or the start time for one process. The confirmation button always says Force Quit. These are sample processes.
- 2026-12-28T10:33Z owner: Yes. Ship it.
- 2026-12-28T11:18Z agent, state: I’ll keep Quit and Force Quit… fixed as approved. I’m checking the screen against the desktop now. A new process must never take the place of the one you selected.
- 2026-12-28T11:20Z agent, state: Design approved. The desktop currently reports one total per app. I’m waiting for Kit to identify each running copy so Quit can target it safely. No further review needed here.

## Done when

- [x] Compare live CPU and memory readings for a known app with the OS and remove its entry when it exits.
- [ ] Check the running app from a clean installation on main.

## Log

- 2026-12-23T11:58Z assigned: apps-t506
- 2026-12-23T11:59Z started: Preparing the running apps view with generated CPU and memory readings. Q503 stays open.
- 2026-12-23T12:00Z Kit exposes no app resource feed yet. T108 covers background visibility and spec 32 proposes identity by app scope.
  - The design sample will use complete snapshots keyed by app and running instance. It will include two instances of one app and a later exit.
- 2026-12-23T12:02Z Worktree created before the shared machine came under memory pressure. Deferring the scoped type check until the coordinator schedules it.
  - Adding the app and only its generated workspace lock entries in this branch.
- 2026-12-23T12:03Z Added a generated sequence in apps/task-manager with CPU deltas per instance, grouped by app ID. Unknown readings stay separate from zero.
  - Studio has two instances at 125% and 1,000 MB together, one at 75% and 640 MB, then none. The first reading after restart has no CPU baseline.
- 2026-12-23T12:04Z Matched the OS proposal for generated readings. CPU uses the delta in usage_usec divided by elapsed microseconds. Memory adds the unit’s anonymous, kernel and shared memory bytes.
  - These are proposed units for the sample. The live source and Q503 are still open.
- 2026-12-23T12:05Z Added a searchable Kit table with sortable App, CPU and Memory columns and a visible sample label.
  - Prepared the still and changing canvas entries, plus empty, loading and unavailable states. No preview is registered.
- 2026-12-23T12:05Z App-only TypeScript check passed using the existing workspace dependencies under the shared Apps lock. Generated the workspace lock offline and removed an unrelated change in package order.
  - No renders, workflow runs, installs or live readings.
- 2026-12-23T12:06Z Read five consecutive generated snapshots without a window. Studio showed 125% CPU and 1,000 MB, 75% and 640 MB, then no row. The count fell from 12 to 11.
  - The new instance started without a CPU value and showed 125% at the next reading. No live OS comparison yet.
- 2026-12-23T12:07Z Renamed the generated film app to Splice Room. Preparing offscreen design images for the Apps coordinator from a matching local host, with no native build.
- 2026-12-23T12:08Z Exported all five canvas entries offscreen in light and dark at 1× and 2× for design review. Sent the paths to Apps. No window or native build.
  - Proposed preview entries are “Running apps” and “Splice Room exits and reopens” on kit/t506-app. Registration awaits review.
- 2026-12-23T12:08Z blocked: Waiting for Apps to review the generated preview before registration.
- 2026-12-23T12:08Z The app type check still passes after the rename. The existing workspace lock check found all 25 packages. Only the two Task Manager lock entries changed.
- 2026-12-23T12:09Z Local design commit a2f40a25d on kit/t506-app. Kit read the app declaration with the 640 × 460 window and 480 × 280 minimum. No push.
  - Live comparison awaits the Kit and OS activity source and Q503. The clean install check on main remains open.
- 2026-12-23T12:10Z A generated second app with the same display name kept its own 0% and 10 MB. A counter reset and missing memory in one of the first app’s units made that app’s totals unknown.
  - The rows are distinct by ID. The live source will need names and icons from the desktop.
- 2026-12-23T12:11Z unblocked: Apps reviewed the offscreen designs after three minutes. Checking the preview loader and local host before posting the running apps view.
- 2026-12-23T12:11Z The canvas already includes T674. Applied the T673 loader update from 235667e48 in the preview worktree.
  - Canvas and loader match main. The cached native host matches this branch and both preview socket paths fit.
- 2026-12-23T12:11Z preview: canvas kit/t506-app: Running apps
- 2026-12-23T12:13Z The reading model now accepts a first snapshot without a baseline. A missing memory field makes only memory unknown. A missing or reset CPU counter or zero interval leaves memory intact.
  - Scoped type check passed. Generated readings 250 ms apart gave 100% CPU, then recovered the full memory value when the missing field returned. The preview sample sequence is unchanged.
- 2026-12-23T12:13Z Local controller follow-up 5d05bee33 on kit/t506-app. Running apps is registered and iteration 1 awaits the owner.
  - The live OS comparison, final scope, visual verification and clean installation remain open.
- 2026-12-23T12:14Z Proposed a read-only Kit system value to Apps for T787. It would publish one row per desktop app with a localized name, icon and independent CPU and memory values.
  - Keep unit lifetimes inside the source and drop their baselines on restart. No command lines or helper rows. The shipping choice and broader Q503 scope remain open.
- 2026-12-23T12:24Z Kit accepted T788. Checking an isolated controller copy with generated activity and installed-app data while the preview stays unchanged.
  - T788 owns unit lifetimes and aggregation. T773 supplies names and icons by app ID. T787 remains open.
- 2026-12-23T12:29Z The isolated controller and existing app type-check with T788. T773 confirms the shared desktop ID. Its icon type, subscription and availability states are still open, so the trial uses a generated adapter.
  - The two-unit sample caught a temporary edit in the in-progress Kit copy that counted file cache. Refreshing against the current source.
- 2026-12-23T12:30Z The refreshed T788 source passed the isolated check with the host path disabled. Two generated units totaled 1,000 MB, one left 640 MB, exit removed the row and restart had no CPU baseline.
  - Missing files, incomplete memory, multicore CPU, zero, unavailability and recovery stayed distinct. Closing the last subscription cleared state.
  - Generated registry changes updated names and icons by desktop ID. T773 needs an icon usable by Table. Sent that gap to Kit and Apps.
  - Scoped type check passed. Preview unchanged. T787 and Q503 remain open.
- 2026-12-23T12:47Z Kit confirmed the file-cache change was deliberate to check that its test fails. T788 also found that a newly started small unit can report zero bytes. Kit now treats that reading as unknown.
  - The earlier generated trial predates that change. Use Kit’s published commit for the next isolated check. The registered preview is unchanged.
- 2026-12-23T13:34Z Rechecking the isolated controller with the published T788 package b34b4f855 and generated status readings. Keeping the existing design, platform question and action policy unchanged.
- 2026-12-23T13:35Z The earlier probe failed as expected at its zero-byte assertion. The published worker gave undefined for a new unit reporting all zero memory fields. The controller forwards that reading unchanged. Extending the generated trial to check recovery and a second unit without a baseline.
- 2026-12-23T13:36Z Verified the published Kit source files against b34b4f855. The unchanged controller passed the isolated TypeScript check and 33 checkpoints over generated unit files. A second unit added its memory immediately while CPU waited for a baseline. A reset suppressed only CPU, and an all-zero unit suppressed only memory. Idle CPU stayed at zero.
  - The real Kit worker read only the generated folder. Two units totaled 1,000 MB excluding file cache, then one totaled 640 MB. A missing desktop entry hid the unmatched row in the trial. An empty registry, unknown registry and noService stayed distinct. Closing the last watch cleared the published state and remount started without a baseline.
  - A separate controlled source confirmed the controller preserves explicit numeric zeros and undefined fields independently. The worker itself converts a zero memory sum to unknown. T773 names and icons remain fixtures. T787, Q503 and actions remain open. No live samples, preview changes or app launch.
- 2026-12-23T14:12Z T787 settles delivery. Ship with the desktop and read this account’s running app usage directly through Kit T788. No new service or action permissions. Keep broader visibility and controls in Q503.
- 2026-12-23T14:14Z Owner, 2026-12-23 at 14:13 UTC. “Position of the texts at the bottom are weird.”
  - Checking the footer together at normal and compact widths, with the current generated readings.
- 2026-12-23T14:15Z The registered app sources were clean, the previous contributor is inactive, and the existing staged loader matches 235667e48. The canvas source matches main. At 640 × 460, the labels share a baseline but have a 342 px gap. Comparing a single centered status line at that size and the 480 × 280 minimum on an existing matched host.
- 2026-12-23T14:15Z Reviewed the before and after drawings at 640 × 460 and 480 × 280, including the dark appearance. Verified the registered Running apps entry and local commit 317c56f10.
- 2026-12-23T14:15Z The two notes are now one centered localized status line with room to wrap if a translation needs it. Compared the same generated table before and after at 640 × 460 and 480 × 280, in light and dark. The English line fits at both sizes.
  - Signed local 317c56f10 on kit/t506-app after Apps review. Only taskManager.tsx changed. Scoped types and a fresh offscreen draw from the registered checkout passed. The existing loader stays untouched. No window or workflow.
- 2026-12-24T01:16Z Owner, 2026-12-24 at 01:16 UTC. “Does the text as it stands here really bring anything? If not, remove it. Also, let’s add buttons to terminate.”
- 2026-12-24T01:18Z Starting a separate generated design for the two actions at the regular and minimum widths. The live reader and existing preview stay unchanged.
- 2026-12-24T01:20Z Both appearances drew with Quit and Force Quit beside search. Without a selection the actions are disabled. The fake removes a row by object identity. The live reader exposes no action.
  - The first combined draw of six copied presets timed out during entry loading. Checking the narrow layout and confirmation separately.
- 2026-12-24T01:22Z The title and search initially clipped at 480 × 280. A shorter Search placeholder and a flexible field now leave room for the title, count, Quit and Force Quit at both widths. Search keeps the accessible name Search apps. The buttons name the selected sample app.
  - The open dialog draws through Kit Preview in the copied presets, leaving the snapshot controls reachable. The interactive sample uses the standard destructive dialog with Cancel as default. It names the app and warns about unsaved work.
  - Drew the unchanged entry point and eight copied presets in both appearances at 1× and 2× using the matched module. The 480 × 280 search example shows Splice and the clear control. Drawings in the actions worktree under build/t506/draw. No live reading, service, input, workflow or changes to the registered preview.
- 2026-12-24T01:23Z Reviewed the two actions and the narrower toolbar in both appearances, including search at 2× and the warning in a copied preset. Signed local 834adea5f. Only the twelve sample rows in Running apps have an action. The live reader is unchanged. T1148 covers the separate question of multiple running copies.
- 2026-12-24T01:23Z preview: canvas kit/t506-actions: Running apps
- 2026-12-24T01:25Z Kit T1151 tracks desktop participation. The sample has only ordinary responsive apps with a window, so Force Quit asks for confirmation as proposed in T662. There is no simulated hang or windowless launch. Those follow the desktop decision.
- 2026-12-24T08:26Z I checked the image request T853 against main. Only the live reader, package and tests are present. Told OS to wait for the reviewed window and an executable entry with its icon. Sample actions stay in the preview.
- 2026-12-24T09:45Z T1369 confirmed that the same two-app count and unchanged memory use can hide a replacement launch. Keep a choice tied to the original launches and recheck those at confirmation. T1151 and T1371 cover the Kit interfaces. The live reader remains read-only.
- 2026-12-24T12:46Z T1449 measured the running app on a private arm64 system. The first CPU value stayed unknown until the second measurement. All subsequent rates and memory readings agreed. The installed window itself, the second account and x86_64 remain separate.
- 2026-12-24T13:08Z T1459 measured the live row after Files removed the installed app. The same session unit stayed in the controller under its app ID when the installed name disappeared. It left the list 738 ms after normal exit. Still check the visible list and its filter after design review.
- 2026-12-24T13:26Z T1469 repeated the change in T1459 with a filtered list. The ID kept the right row after reordering. A replacement process can leave the aggregate unchanged, so a live Quit action needs the original launch information and a fresh check when invoked. T1148 remains open.
- 2026-12-26T13:10Z started: Review how Quit moves focus in the registered sample and bring D541’s individual and grouped launch choices into an isolated design round. Only generated activity and simulated actions.
- 2026-12-26T13:12Z The prior sample removes the selected row and disables both action buttons. With no requested focus destination, the renderer looks for the next available Tab stop in the toolbar. That is Search. The table’s initial focus option only applies on creation.
  - Use the shared focus request when the action removes its target. Table offers Open but no visible disclosure, hierarchy or indentation yet. Kit T1661 tracks those missing parts. Keep the standard Open action for this draft.
- 2026-12-26T13:13Z The owner on 26 December, on iteration 3
  - “After I clicked quit, it focused the search. But apart from that, this is good enough for now.”
  - Checking focus after the selected row exits. Kit T1661 covers Table disclosure for D541. The sample can try opening the row in the meantime.
- 2026-12-26T13:17Z The draft uses generated launch IDs with two copies of Splice Room and three of Horizon. Only the selected launch set can leave the sample. The read-only reader on main is untouched.
  - A successful Quit or Force Quit clears selection and requests table focus. Cancel preserves the chosen row and leaves the original button enabled for Kit to restore focus. Collapsing a selected child with Left clears it instead of targeting the full group. The typed sample uses Table Open and the panel’s Left and Right keys until T1661.
  - The scoped type check passed. Checking the private drawings at both sizes.
- 2026-12-26T13:22Z Signed the private design draft at 64e728c89 on kit/t506-flow. The registered preview remains unchanged for review.
  - The scoped types passed. The Running apps entry and 16 private layouts rendered at 1× and 2× in light and dark, including the 480-point toolbar and three warning cases.
  - Only generated samples were drawn. Focus and selection are traced in the code. No live input, service actions or verification suite ran.
- 2026-12-26T13:23Z preview: canvas kit/t506-flow: Apps/Task Manager/Running apps
- 2026-12-26T13:23Z Reviewed the signed local draft 64e728c89 and four drawings at 640 and 480 points, including group and single-copy warnings in both appearances. After Quit the table requests focus and the selection clears. The drawings cannot verify where keyboard focus goes.
  - T1661 will add the visible arrow and indentation. The draft uses the table’s open action and arrow keys. These are sample launches only. Real actions still depend on T1151.
- 2026-12-26T13:23Z blocked: Waiting for the focus check in iteration 4. Kit T1661 covers the visible expansion arrow and T1151 covers live launches.
- 2026-12-26T22:30Z T1812 reproduced four substitutions with the same name, count and usage. Capture the group or single launch shown at selection. Keep a separate identity for each warning, including one reopened on the same choice.
  - Only a deliberate new choice may include a later copy. Kit T1151 still needs to verify each original launch and T662 handles delivery and unsaved work. Partial groups remain open.
- 2026-12-26T23:58Z Kit T1809 will return unknown for a lost reply after handoff. Check the latest launch list without repeating the action. Unavailable before handoff or a refusal can allow a fresh press on a still valid choice. T1854 checks the one-start function with a fake helper. T1151 still owns groups.
- 2026-12-27T00:03Z T1854 found no automatic retry after a lost Force Quit reply, even if a replacement appeared. Keep the original outcome when a stale selection fails validation. A new reading can show which copies remain, but cannot establish why one disappeared. The comparison used an in-memory helper.
- 2026-12-27T04:04Z unblocked: The owner clarified how expansion should work.
- 2026-12-27T04:04Z Owner, 2026-12-27 UTC
  - “The doubleclick to expand is not obvious at all. Let's instead take inspiration from the finder list view where an item can both be selected, and also expanded collapsed when clicking specifically on the chevron.
  - 2 copies text is not really obvious. Maybe 2 processes?
  - Let's indent the subprocesses so that it's clear they're under the parent.”
- 2026-12-27T04:04Z blocked: Waiting for the shared disclosure and child indentation from Kit T1661. T1151 separately supplies launch identities and actions.
- 2026-12-27T04:29Z Kit T1661 will expose childRows for the disclosure. Send one parent with children. Remove the double click, flattened list and app arrow handling together. Use the same process count wording for the row and its actions. The preview waits for the shared control.
- 2026-12-27T04:36Z Prepare a local draft with Kit’s 5d7c5d3f7 and the existing sample from 64e728c89. Keep the registered preview until the coordinator checks the change.
- 2026-12-27T04:36Z unblocked: Kit provided the shared disclosure on a design branch. Live actions still wait for T1151.
- 2026-12-27T04:37Z Isolated the three sample files from 64e728c89 on the T1661 design branch at 5d7c5d3f7. Checking how the table reports selection when a parent closes. The registered preview remains on iteration 4.
- 2026-12-27T04:38Z Kit sends a new selection before reporting a collapse that hides the selected process. The sample will clear that automatic group choice so Quit cannot widen from one process to the whole app.
  - The table will handle disclosure and arrow keys. The app will sort siblings within each group.
- 2026-12-27T04:40Z Prepared the local sample on kit/t506-disclosure. Each app supplies its sorted child rows. Table draws the chevron and indentation and handles arrow keys. The old double-click expansion is gone.
  - A closing group clears any child action. A selected parent still targets its original launches. Rows and accessible action labels say how many processes, with a shorter count on each toolbar button. Quit still requests table focus.
  - Reviewed the source and whitespace only. The coordinator will check the drawings and behavior. The registered sample and live reader are unchanged.
- 2026-12-27T04:48Z The scoped type check and the two drawings passed with Kit b58ca90df. Splice Room shows two indented processes. Horizon shows a collapsed group of three. Checking the narrow version as well. No live process control.
- 2026-12-27T04:50Z The 480-point drawing cut off the process count and start times. Local design 342ecaa46 gives the app column another 44 points by setting CPU to 84 and Memory to 112. The count, times and both readings now fit at that width.
  - Scoped types, Running apps and 16 private layouts drew in light and dark. I checked the group, individual warning and expanded lists. The sample clears an automatic group selection on collapse. The drawings cannot confirm keyboard focus or live actions.
- 2026-12-27T04:50Z preview: canvas kit/t506-disclosure: Apps/Task Manager/Running apps
- 2026-12-27T04:50Z blocked: Waiting for the owner’s review of iteration 5. Live launch identities and actions still depend on Kit T1151.
- 2026-12-27T17:25Z T2112 found one test that imports Kit’s implementation file directly. Asked Kit for T2149 so the same reader can watch a generated app.slice through the testing package. No change to the runtime reader or the preview.
- 2026-12-27T22:36Z In T2233 the running copy used 64 MiB. Installing another copy under the same ID changed its displayed name before the new copy started. A delayed name could relabel the remaining 36 MiB copy. I repeated the generated trial and matched the trace.
  - Both copies shared one 100 MiB total. The readings alone cannot tell a translation from a replacement. Keep the original launch selection and desktop recheck in D541.
- 2026-12-27T22:53Z Kit agreed to include the original launch details in T1151. For each observed start, keep its name then. A missed start has only its ID. For a store app the planned record also identifies the original installation and whether it remains current.
  - The group still owns the resource total. The desktop must recheck the chosen launches. No change to the preview.
- 2026-12-28T02:51Z assigned: apps-coordinator
- 2026-12-28T08:37Z The owner requested one app icon control in T1734. Checked the Task Manager preview against Kit T2330 at 49a48b8ad. A group needs its app icon or the shared fallback. Each launch keeps its clock. The name is already in the row.
  - Kit Table currently draws a picture directly and skips the shared shape and fallback. Asked Kit for a supported way to mix these in one 16 pt column. Use the launch identity in T1151 so a replacement under the same ID cannot supply the wrong icon. Iteration 5 stays unchanged.
- 2026-12-28T08:37Z Kit confirmed that Table uses a row template and proposed a column that supplies an app icon file. An app with no file would get the shared fallback. A launch row would keep its clock. Confirmed that fits and asked Kit to check sorting during a pending image read.
  - Kit will decide whether that support goes into T2330 or a separate task. No change to the preview.
- 2026-12-28T08:43Z Kit queued T2337 for table rows after T2330 lands. Its checks cover a missing icon, a launch clock and sorting while an icon loads. Iteration 5 stays unchanged.
- 2026-12-28T09:24Z unblocked: The owner accepted the chevron and indentation. Preparing fixed button labels in the sample only.
- 2026-12-28T09:24Z The owner, 28 December 2026 UTC, on iteration 5
  - “Indentation and chevron are good.
  - Let's not update the button copy depending on what's selected.”
- 2026-12-28T09:26Z Reviewed the three visible label changes. The group count stays in the table and warning, and the accessible labels still identify the selection. The preview now has the current canvas fix from T1616.
  - The first local check stopped before launch because the Mac reported memory pressure. Using the existing native module for offscreen review.
- 2026-12-28T09:26Z Local preview 8bddd24c1 keeps Quit, Force Quit… and the confirmation button Force Quit fixed. Updated the Apps spec to put the count on the group row and in the warning.
  - Scoped TypeScript passed. Reused the native module at low priority with a capped JavaScript heap. Running apps and four focused layouts drew in light and dark. At 480 points the buttons line up for the group and its child. The warnings identify two Splice Room processes or the one started at 8:12 AM. No real process was touched.
- 2026-12-28T09:26Z blocked: Waiting for the owner’s review of the fixed labels in iteration 6. Live launch identities and actions still depend on Kit T1151.
- 2026-12-28T11:18Z unblocked: The owner approved iteration 6. Checking the approved screen against the controls and live readings available on main.
- 2026-12-28T11:18Z The owner, 28 December 2026 at 10:33 UTC, on iteration 6
  - “Yes. Ship it.”
- 2026-12-28T11:18Z checked: Compare live CPU and memory readings for a known app with the OS and remove its entry when it exits.
- 2026-12-28T11:18Z T1449 verified the live account reader on arm64 against the OS. Seven comparable CPU intervals and all eight memory readings agreed. The row disappeared 260 ms after exit.
  - The installed window still needs a clean check on main. The arm64 comparison covered the controller only.
- 2026-12-28T11:20Z Reviewed iteration 6 at 8bddd24c1 against main. The three screen files use Kit’s pending childRows support. The live reader supplies only app ID, CPU and memory. Only the canvas supplies launches and a sample Quit action.
  - Requested the launch details separately from the desktop Quit work in T1151. Keep the current reader and its public testing interface from T2149. Do not merge the Kit preview or wire actions to an app name.
  - After the app, entry and icon land, OS will include them in T853 for the installed check with a second account.
- 2026-12-28T11:20Z blocked: Kit T1661 supplies expandable rows, T2337 supplies app icons in the table, and T1151 supplies the original launches and desktop actions with T662. The owner approved iteration 6. Check the installed window with OS in T853.
