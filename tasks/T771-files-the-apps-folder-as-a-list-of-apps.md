---
id: T771
title: Files: the apps folder as a list of apps that start on a double click
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2027-01-02T11:18Z
blocked: If you remove Notes from Files, is it clear which option keeps your checklist and which deletes it? Try Remove App Only in the preview.
waiting: the owner
preview: canvas kit/t771-groups: Apps/Files/Apps
---

## Goal

The apps folder in Files looks like a list of apps, and a double click on one starts it.

The owner, 2026-12-23: "I'm thinking we could also do a cool thing where the files app shows the apps folder as a list of apps with their icons and names instead of the com.rougeos.Files folder names. And double clicking one launches the app. A little like on macOS."

It is an idea, not a settled design: a design round with the owner comes first.

What the base brings, and points for the design (from the OS coordinator):
- ~/apps holds one folder per app, named by its id. The name (in the person's language) and the icon come from the app's desktop entry, as in the launcher.
- Not every app has a folder: a built-in app has one only once it has kept something, and a folder can outlive its app until the clean-up of T770. So the list is the installed apps, not only the folders.
- Deleting an app here is removing it: its program and its data go (T770). On macOS the data stays. The person is told so before, and history can bring both back. A built-in app cannot be removed, only reset.
- A way to open an app's own folder, like macOS's Show Package Contents, for a person who looks for its data.
- ~/apps is outside Home, which is ~/user: Files' limit to Home (T630, T632) is for requests of other apps, not for this place in its own sidebar.

## Thread

- 2026-12-23T12:00Z agent, iteration 1: Double-click Notes to simulate opening it, or Radio to see a failed start. Show App Data lets you browse a read-only sample. Calendar has no data yet.
  - Try Remove with and without Keep my app data and settings. Files and Settings offer Reset instead. Music and Sketchbook stay at the bottom with muted icons and an Uninstalled label. Double-click one to try reinstalling it from its original publisher. Kit is working on dimming the whole row.
  - All apps and data are generated. No app starts, and no files change.
  - Does this placement work, and is it clear what each removal choice keeps?
- 2026-12-23T12:15Z agent, iteration 2: Music and Sketchbook now have dimmed rows at the bottom. Select one to see the name and icon at full contrast. The Uninstalled · Data kept label stays visible. Double-click to try the reinstall prompt.
  - These are still generated apps. Is the difference between installed and uninstalled clear when you select a row?
- 2026-12-23T12:21Z agent, iteration 3: Select Notes and click Move to Trash or try ⌘⌫ while the Apps list has focus. Choose Remove App to keep its data and settings, or Remove App and Data to remove both. Cancel is the default. Try cancelling and reopening the question.
  - Calendar has no data to keep. Files and Settings still offer Reset. The sample uses generated apps. Nothing is uninstalled, and the shortcut hasn’t been tried live.
  - Is it clear what you’ll keep before you confirm?
- 2026-12-23T14:50Z agent, iteration 4: Select Notes and choose Move to Trash. Keep data and settings is selected initially. Choose Delete data and settings to see the final button change. Cancel is the default.
  - Try deleting Mail with its data. In this example the app is removed but 286 MB remains. Files keeps the row selected and asks again before a separate deletion. Radio shows an unknown size. Calendar has no saved data.
  - These are examples only. Does the question make the outcome clear before you confirm?
- 2026-12-23T23:51Z agent, iteration 5: Select Notes and choose Show App Data. The new warning names the app, explains that the files may be private and says you can copy them elsewhere. Cancel is the default.
  - Try Music as well. Its saved data is still available after removal. Calendar has no data, so the action stays disabled.
  - These examples use generated files. The administrator setting is separate in T1115. Is the warning clear before you open the folder?
- 2026-12-26T10:51Z owner: I wouldn't show installed vs built-in. Just say installed, but some apps will have move to trash greyed out.
  - Also, I'm not 100% sure we need the bar at the bottom. We could just have these be context menu actions.
- 2026-12-26T10:51Z owner: Warning is clear! Line height in dialogs is a little tight. Have another agent take a look and show me options.
- 2026-12-26T10:52Z owner: Move to trash dialog is good. But I would say "Keep data and settings" and "Keep nothing".
- 2026-12-26T12:02Z agent, state: I’ll use “Keep data and settings” and “Keep nothing”, put all installed apps together and disable Move to Trash where it is unavailable. I’ll compare context actions without the bottom bar. Kit is trying roomier dialog text in T1612.
- 2026-12-26T13:47Z agent, iteration 6: The bottom bar is gone. Select Notes, open the toolbar’s ••• menu and choose Move to Trash. Compare “Keep data and settings” with “Keep nothing”. Try Files or Settings to see the disabled action, and Music to see what remains after removal.
  - All actions use sample data. The menu names the selected app. Right-click on a row is still being worked on in T1670. T1612 has the dialog spacing comparisons.
  - Would you keep the toolbar menu alongside the row menu?
- 2026-12-27T03:13Z agent: I checked your T772 idea. An installing app can stay selectable with Open unavailable. Move to Trash can cancel that installation while it’s queued, preparing or downloading.
  - Once the system starts applying it, cancellation is too late. I’d leave the row selected and disable Trash for that step. If the install finishes while a menu is open, that earlier press must never uninstall the new app or touch its data.
  - The current preview still shows the earlier menu.
- 2026-12-27T04:53Z owner: I think the Files app should also support "group by" like finder. And like we do for sort, there's a global default (no grouping) and then the user can override per folder. For the Applications folder we would default override to group by status so that Uninstalled apps are separated at the bottom.
  - Also, can you actually make it a context click rather then a "..." menu?
- 2026-12-27T04:54Z agent, state: I’ll replace the toolbar menu with a context click on the app itself. Group By will follow the same global and per-folder pattern as Sort. The global default will be None. Applications starts grouped by status with Uninstalled last, and you can override it.
- 2026-12-27T05:08Z agent, iteration 7: Right-click Music while Notes is selected. Music should get the outline and the Reinstall action. Right-click Files to see Move to Trash disabled, or Notes to try the two removal choices. The ••• button is gone.
  - Group By starts on Status with Uninstalled last. Switch to None to see one alphabetical list. This sample uses the Status column while Kit adds section headings. It uses sample data and keeps the grouping choice only while this preview is open.
  - Does the context menu target the app you expect?
- 2026-12-27T05:57Z agent, iteration 8: Group By → Status now gives Installed and Uninstalled their own headings. Try searching for Music to see one group, then clear Search and choose None for a single alphabetical list.
  - Right-click Music with Notes selected to compare the menu target with the selection. The preview uses sample apps and keeps your grouping choice until you close it.
  - Do the headings make the groups clear? Would you keep the Status column when grouped?
- 2026-12-28T05:26Z agent, state: I’m adding the app’s own Home to Show App Data and making the removal warning clear about documents saved there. The grouping and context menu stay as they are.
- 2026-12-28T05:32Z agent, iteration 9: Right-click Notes, choose Show App Data, confirm, then open App Home. You’ll find Trip checklist.md.
  - Back in Apps, right-click Notes and choose Move to Trash. Leave Keep data and settings selected and click Remove App Only. Look under Uninstalled and follow the same steps to find the checklist.
  - Does the warning make it clear when you would lose that document? You can also try Delete Data on Music. The headings and row menus are still here. All files and apps are samples.

## Done when

- [ ] A design round with the owner: where the list is found, what a row shows, what delete says
- [ ] Files shows installed apps by name and icon, and a double click starts one, seen in the image
- [ ] Removing an app from Files works with T770.
  - With T2297, save a document in the app’s own Home as its only data. Show App Data must let the person find and copy it before and after Remove App Only.
  - Warn before erasing documents in App Home. Check Keep nothing, Delete Data and Reset. A separate copy in Downloads must survive.

## Log

- 2026-12-23T11:47Z Coordinator (OS): the owner added to the idea, 2026-12-23:
  - 'The downside is if we want to delete an app but keeps its data. That would still show the app there. Unless we also sort by installed/uninstalled in that folder (and keep uninstalled app data as a sort of greyed out thing at the bottom).'
  - So the list has two parts: installed apps, then apps that were removed with their data kept, greyed out.
  - The base's part (T770) keeps such an app's name and icon in its folder, since they go with the program otherwise.
  - For the design round: what a double click on a greyed one does (offer to install it again, its data being there), its size, and the two ways to delete
- 2026-12-23T11:47Z assigned: Files actions agent
- 2026-12-23T11:47Z started: Start with a Files design sample using generated apps. Show one installed app with no data folder and distinguish a built-in app from a removable app. No real launch, file access or deletion. The owner will review the entry point and actions in this task.
- 2026-12-23T11:49Z Starting in the real Files shell with a generated Apps location and separate installed and uninstalled rows. The latter remain clickable. Kit Table supports secondary icons, but its text fades only for disabled rows. Asked for a selectable muted row.
  - The sample will show the storage consequence in the dialog before a simulated action. No external launch or path is connected.
- 2026-12-23T11:50Z T772 asks Kit for a dimmed row that remains selectable. Use a status label while that work proceeds. T770 will distinguish installed apps from those removed with data retained. Asked Kit how Files can reuse the desktop list and start an app by ID.
- 2026-12-23T11:52Z Kit accepted T772 and filed T773 for a shared installed app list and launching by ID. The sample will simulate the proposed data and a launch failure. OS T770 is responsible for the record an uninstalled app leaves when the person keeps their data.
- 2026-12-23T11:52Z The generated window now uses the T773 candidate fields for the app list, with two built-in apps, one app with no data, two removed with data kept and a simulated launch failure for Radio. App folders open in the regular Files table and use the real navigation history.
  - The design uses 9e2d8aa29 with a matching prebuilt module. Its Files shell and canvas sources matched the current main checkout. The focused typecheck passed.
- 2026-12-23T11:56Z Offscreen dialog presets initially hid the snapshot navigation when rendered as live modals. The Kit Preview wrapper for static fixtures let me inspect Keep Data, Remove App and Data, Reinstall, Reset and Delete Data independently of the interactive sample.
  - Applying T778’s proposed Show App Data scope to the sample. This will show generated durable data, settings and state only. The question about actual access remains open.
- 2026-12-23T11:57Z All ten light and dark presets inspected for the design review. The interactive Apps entry uses the same Files shell, and is restored after drawing. Only the original publisher appears in the reinstall question. The reduced app data sample offers read-only browsing of Data, Settings and Saved State, with no real copy or read. T772 will supply muted text later.
- 2026-12-23T12:00Z preview: canvas kit/t771-files-apps: Apps
- 2026-12-23T12:00Z Iteration 1 registered on kit/t771-files-apps after review. The canvas sources match main. No real app, external folder, permission, or deletion is connected. The owner can try the actions in the Apps entry while Kit prepares the selectable muted text in T772.
- 2026-12-23T12:14Z T772 supplies selectable muted rows. The isolated sample drew in both appearances. Music and Sketchbook are dimmed below the installed apps at rest, and selected Music shows full contrast while retaining its Uninstalled · Data kept label. The registered sample stays unchanged for review.
- 2026-12-23T12:15Z After review, updated the existing Apps preview to use Kit Table isAbsent from 2aef81344. The registered version matches both staged drawings exactly. Focused typecheck, matching canvas and 235667e48 loader confirmed. No real data or launches.
- 2026-12-23T12:20Z The owner, 2026-12-23
  - “For Files: for the idea of deleting an app by moving to the tash: ask whether the user wants to delete app + data or just app.”
  - Use an explicit choice before acting. Cancellation leaves both intact. Sent to OS T770 and the Files design agent.
- 2026-12-23T12:20Z The owner, 2026-12-23, via the Apps coordinator
  - “For Files: for the idea of deleting an app by moving to the tash: ask whether the user wants to delete app + data or just app.”
- 2026-12-23T12:20Z Staged a Move to Trash command in the Apps table with two explicit choices when there are data to keep. Remove App keeps data and settings. Remove App and Data removes both. The selection starts on keeping data, and Return chooses Cancel.
  - Five generated presets drew in both appearances, including the narrow dialog and the built-in Reset exception. The registered sample is unchanged pending review. The keyboard shortcut has not been tried live.
- 2026-12-23T12:21Z Iteration 3 published after review. Cancelling unmounts the prompt. Its local choice starts on keeping data every time. Matched the host, canvas and loader, typechecked the Files sample and drew the actual interactive entry offscreen. No live keyboard input.
- 2026-12-23T12:23Z OS accepted the two choices in T770. Removing just the app keeps data, settings and saved state. Permissions, menu entry, cache and temporary files go. Files will use the platform service. The preview simulates these effects.
- 2026-12-23T12:24Z Separated the information that data exist from the optional size measurement. Only an explicitly empty example skips the keep-or-delete choice. An unmeasured example gets both choices with no estimate. Remove App always means keep, including Calendar.
  - The two normal drawings are identical to iteration 3 and the Files typecheck passed. No real data handling. The future app platform will handle removal separately from ordinary Trash.
- 2026-12-23T12:25Z Signed the six Apps-only files for the third design in local f3285162b1468f59346990ffd889ddf80afb8f56. No push. Keep the two overlays in its registered worktree. Reproduce them from 2aef81344 for kit/packages/components/src/table.tsx and 235667e48 for kit/apps/canvas/dev/addon-prebuilt, each compared with its parent.
- 2026-12-23T12:44Z The design uses generated rows. Before the live service is connected, T818 must bind confirmation to the original app and discard it if the selected row changes. An interrupted removal cannot be retried automatically.
- 2026-12-23T12:48Z The proposed T807 removal call checks a separate installation ID. An update keeps it, a reinstall changes it. An app with an unknown data size still gets both choices when it has a record. Without a record only keeping data is supported. The current design is a simulation.
- 2026-12-23T13:22Z The owner’s 12:20 UTC instruction supersedes the earlier proposal in the goal to remove data with every app. Move to Trash asks which to remove. The preview defaults to Cancel. OS T770 and the installation check in T818 use the updated choice.
- 2026-12-23T13:47Z T836 is building the confirmation logic separately from this preview. A reinstalled app cannot inherit the original choice and a missing data size cannot authorize deletion. T807 still owns the actual removal.
- 2026-12-23T14:10Z OS confirmed D410. Removal in the App Store always keeps data. The explicit choice to remove an app and its data belongs in Files or Settings. The Files action still requires installation evidence at confirmation and at removal.
- 2026-12-23T14:27Z Reviewed both choices and Cancel in T854. Lead with the difference between keeping and deleting data. Keep the selected installation, size and final button explicit. Model a successful uninstall followed by unsuccessful data deletion in the next example.
- 2026-12-23T14:45Z Resuming the removal design from the existing review. T836 retains the checks for which installation was selected. This pass uses generated examples of the two data choices and a partial failure.
- 2026-12-23T14:45Z Resuming the T854 design review in a separate sample. Inspecting how the question identifies the installation and how Files reports that removal succeeded but deletion failed. No live actions.
- 2026-12-23T14:46Z The previous dialog repeated Remove App at the start of both choices. Its open question could follow a changed selection because it only remembered the type of action.
  - The proposed sample will keep the question with one generated row. Mail will show removal succeeded and data deletion failed. The platform still requires the separate T836 evidence.
- 2026-12-23T14:48Z The staged prompt names the app, publisher and account. The radio labels begin with Keep and Delete. The final button names the removal and Cancel stays the default. Radio has data with no size and offers both choices.
  - Generated Mail shows the program removed and 286 MB of data still present. Its warning has no retry. The sample clears the selection before another prompt.
  - Focused TypeScript passed. Sent the regular and compact drawings for Apps review. The registered worktree is unchanged.
- 2026-12-23T14:50Z After review, Radio says Data size unknown. Calendar has no saved data. The revised Mail example keeps the uninstalled row selected to show where its data remains. Delete Data requires a fresh question. No retry or second uninstall.
  - Offscreen drafts showed the Notes question disappearing when the selection moved to Mail or the same generated app was replaced. An unchanged selection kept the question. No removal ran.
  - Signed b86304bbc locally on kit/t771-files-apps. Verified both prior overlays stayed separate and unchanged. Files TypeScript and whitespace checks passed. The Apps entry drew in both themes. Live keyboard, installation and platform behavior remain unverified.
- 2026-12-23T14:50Z Posted iteration 4 on the existing Apps entry, signed locally at b86304bbc. Reviewed both choices, the unknown size, and the retained amount at 680 × 360. The question follows one selected installation in the sample. Real inventory and removal still require T817, T836 and T770.
- 2026-12-23T14:50Z blocked: Waiting for owner feedback on iteration 4. The design uses generated apps. T836 handles the separate installation checks.
- 2026-12-23T15:07Z The removal choice controller landed in 028faeb6b. Both Linux targets passed with a controlled recipient. The preview uses examples and cannot remove an installed app.
- 2026-12-23T18:31Z The T965 rehearsal showed that deducing retained data from a missing desktop entry would mislabel two active installations while the account list loads. Kit emits the image entries first. Use the canonical list for launch and explicit service evidence for retained data and removal. Sent the finding to Kit and OS.
- 2026-12-23T18:33Z T773 and T869 reached main at ccb7327f2. T968 connects installed rows and explicit launch requests independently of the pending layout review. Neither the launch list nor T817 can establish that an app was removed.
- 2026-12-23T19:45Z The T997 review found the retained-data sample still requires T772. Give the row a short accessible name with its explanation as a description, following T544.
- 2026-12-23T20:40Z The installed-list controller is on main. Both unit jobs passed its five checks. Before calling a real second launch verified, check Kit’s separate launches.copies.ran failure from x86_64 job 158915020575. T661 covers the packaged second start.
- 2026-12-23T20:40Z Kit assigned the failed second-start check to its T486 agent. It suspects the check itself. Wait for the result before drawing a conclusion about actual packaged launches.
- 2026-12-23T21:31Z Kit T661 reproduced the x86_64 launch log failure in 5 of 2,826 starts. Two writers could interleave parts of a line. In 1653443e9 the native writer sends the whole line together. This explains the unreadable trace. The installed launch still needs an independent check.
- 2026-12-23T21:35Z T1060 reproduced the same confirmation and request for one account version and two versions sharing data. List and Access still describe the starting version. Asked OS in T770 how Remove and EraseData will check what remains at delivery. The current reader supplies no installation record, so Files cannot offer a real removal yet.
- 2026-12-23T23:43Z The owner, 2026-12-23, answering T778 — “Yes, let's provide readonly access by default. We will have an advanced settings for admins that will make it read-write. Let's also show a confirmation warning after clicking "Show App Data".”
- 2026-12-23T23:45Z Preparing an isolated Show App Data warning draft for installed and retained samples under T778. Reusing the existing question’s selected-row identity and Cancel behavior. The registered preview and owner wait stay unchanged.
- 2026-12-23T23:46Z The isolated draft names the selected installed or retained app and explains private information, copying out and read-only originals. It reuses the existing selected-row guard and modal behavior. The branch Dialog uses its isDestructive flag to make Cancel the default. No deletion or admin control is involved. Focused Files types passed. Preparing still drawings at regular and minimum size.
- 2026-12-23T23:49Z The isolated Show App Data draft now says “They’re read-only here” to describe Files without implying a change to permissions. The warning names the app, mentions private information and explains copying to another folder.
  - Scoped Files types passed. Drew installed and retained examples in light and dark at 980 × 600 and 680 × 360. The message fits on two lines. Sent for Apps review. The registered preview and owner wait are unchanged.
- 2026-12-23T23:51Z The reviewed Show App Data warning is now in local signed preview revision e6e927e4f5f63b480f147d677c7ca9403b6d0ead on b86304bbc. Verified the signature, exact three-file patch and both unchanged Kit overlays. No workflow, window or push. Owner review remains pending.
- 2026-12-23T23:52Z blocked: Waiting for owner feedback on iteration 5. It shows a warning before opening generated app data. T1115 covers the administrator setting separately.
- 2026-12-24T02:16Z T1071 confirmed that removing gedit with the trial private Home retained kept the document for reinstall. Erasing its data erased the saved document too. If the owner chooses persistence in T1082, include documents in the warning and offer inspection and copy out before confirming erasure. No change to the current preview.
- 2026-12-24T05:07Z The new Kit reader preserves unknown system status. Files already refuses either removal choice at selection in this case. The simulated recipient still accepted an unknown status after the answer. T1239 covers that interval. There is no live removal call.
- 2026-12-24T05:35Z Kit T1254 covers the installation IDs of all account branches. The proposed T516 Remove takes the complete set of those IDs. A change in any branch requires another reading and confirmation.
  - The operation leaves data and settings in place. Deleting data remains separate in T770. The current choice must stay disabled without that evidence.
- 2026-12-24T05:40Z Kit has a typed reader on a work branch. T1258 will check that a change in the second installed branch stops an answer to the previous question. Both choices stay unavailable without the complete set. No live erasure.
- 2026-12-24T05:44Z T1258 uses the complete set. Reordering the same versions keeps the choice open. Replacing, adding or removing any version invalidates it. The default is to keep the data, and an explicit answer is required.
  - Both choices remain off the live path. T770 must also compare the full set and distinguish a failure to erase from a failure to remove the app.
- 2026-12-24T05:52Z T1263 tested the desktop list together with the new installation reader. Reusing a visible row by name or checking only the last rendered ID can preserve a question for a previous selection.
  - T1265 will retire each selection immediately and discard old requests. A desktop ID locates an installation record. It does not establish who owns saved data.
- 2026-12-24T05:57Z T1265 now retires the old confirmation even when a new listing arrives just before a click on the other displayed app. The controlled test delivered nothing for the old selection.
  - The approved surface will need a stable reader, synchronous selection changes and a service that verifies all installation IDs again. No data erasure until OS T770.
- 2026-12-24T06:48Z The updated lookup in Kit T1284 found the expected entries across five generated environments. A held Files desktop row was refused after replacement. This does not prove an app is uninstalled when a row is missing. Installed starts remain to be checked.
- 2026-12-24T07:19Z T1300 found a retained Start or Cancel callback can still run if called directly after window close and before React cleanup. A queued reply did not cause this. Check the browser lifetime when connecting the table to Start. Leave submitted launches alone.
- 2026-12-24T09:13Z T1350 checked seven installation readings. Only a complete, unambiguous account copy allowed the Files question. A missing row or partial listing cannot prove removal.
  - For installed app icons the table accepts the pictures map from the shared Kit reader. Keep catalog art separate.
- 2026-12-24T11:30Z The arm64 test app in T1415 left the installed list on removal. That does not say which files it kept. T1418 follows a generated document through Update, Remove App Only and a new installation from the same source.
- 2026-12-24T11:36Z T1418 confirmed the keep option with the real service on arm64. After same-source reinstall the test app read its six saved samples. The four cache and temporary samples were gone. List had no row during removal despite the retained files. Keep waiting for T770 to show that state.
- 2026-12-24T12:36Z T1444 reproduced the difference between an unknown amount of data and an unavailable deletion service. T1446 checks the capability separately. An empty installation list and a completed removal job do not establish exit or deletion.
- 2026-12-24T12:54Z T1452 verified that one Files Start request reached the generated desktop entry once through the installed arm64 service. The app wrote the marker after Kit reported started. The App list window is still under review.
- 2026-12-24T13:02Z T1456 verified Remove App Only while the test app was open on arm64. Its row disappeared in 126 ms and its process could still read the document. Reinstalling after a normal exit kept it. T1459 follows visibility in Task Manager. Removing data still needs OS support.
- 2026-12-26T13:36Z unblocked: The owner's December 26 feedback is in. Preparing the context-menu comparison with the accepted warning.
- 2026-12-26T13:36Z started: Compare all installed apps together and the row menu without the footer. The existing registered preview remains available while I draw copies.
- 2026-12-26T13:39Z Copied the registered e6e927e4f preview and its two local Kit overlays into a separate worktree. The registered source and preview remain untouched.
  - Table has no row key for the secondary press. A menu covering the table could act on an older selection, even over empty space. Reported this to Apps for Kit. Checking the supported alternatives.
- 2026-12-26T13:41Z Filed Kit T1670. A menu around the entire table could apply Move to Trash to the wrong app. The next comparison offers the actions on the selected app until Kit can provide the exact row under a secondary click.
- 2026-12-26T13:42Z T1670 covers the missing row target. The sample now uses one toolbar menu named for the selected app. Double-click and the existing Open and Move to Trash keys still go through the table. The menu offers Reset for Files or Settings and a separate choice to delete saved data for a retained row.
  - All installed rows say Installed. The removal examples now say “Keep data and settings” and “Keep nothing”. The approved privacy warning is unchanged. Focused Files types passed. Next, drawing both menus for comparison.
- 2026-12-26T13:44Z Signed 6848983f2 locally on kit/t771-menu for Apps review. The two uncommitted Kit overlays still match the registered sample byte for byte. No preview change on the board.
  - Scoped Files types passed. Drew 29 examples in both themes at 1× and 2×, including 980 × 600 and 680 × 360. The latter now shows the whole Music row. The toolbar menu shows its target by name. The separate row-menu pictures are illustrations only until T1670.
  - No live input, formal checks or service operations. T1446 continues to limit real removals to keeping data.
- 2026-12-26T13:44Z Apps review requested the approved 24 pt Files rows in the Apps list and folder browser. I will redraw both at the two window sizes, keeping 16 pt icons.
- 2026-12-26T13:46Z Signed b731d06e7 on kit/t771-menu. Both lists now use the Kit default of 24 pt with 16 pt icons. All eight generated apps fit at 680 × 360. Added a private drawing of the read-only Notes folder for comparison.
  - The scoped Files types passed again. Drew 31 examples each at 1× and 2× including regular and narrow sizes in light and dark. Both signed commits verified locally. Row context actions remain a drawing only while T1670 is open.
- 2026-12-26T13:47Z preview: canvas kit/t771-menu: Apps/Files/Apps
- 2026-12-26T13:47Z Reviewed b731d06e7 with the same Table and canvas overrides as the previous sample. The standard 24 pt rows fit all eight examples at 680 × 360. Both lists have 16 pt icons. Files and Settings show Installed with Move to Trash disabled. The menu names the selection. Cancel is the removal default.
  - The row context menu remains a drawing until T1670. Dialog spacing is under Kit T1612. The sample’s Keep nothing choice changes no real data. The installed removal path still keeps data.
- 2026-12-26T13:47Z blocked: Waiting for feedback on the toolbar menu and removal choices in iteration 6. Row targeting needs Kit T1670.
- 2026-12-26T23:03Z T1829 exposed a stale Forward visit in the sample after Back and Remove App Only. The warning checks the selected app. History stores just the path, selection and search. The same ID can now name a retained or reinstalled app. Retire those old visits with the app record.
  - OS and Kit have the request for current edit rights separately from installation identity. The removal choice and an authorized recovery copy are independent.
- 2026-12-26T23:10Z Reviewed T1833’s private draft against b731d06e7. For the next iteration, tie each Show App Data visit and its children to the confirmed sample record. Drop visits on both Back and Forward when the record changes. A replaced open folder returns to Apps. Visits to other apps and ordinary folders remain.
  - The sample can compare records directly. Real Files still needs T770 and T1331 to recheck the installation or retained data for this account. The draft passed a scoped type check only. Iteration 6 is unchanged.
- 2026-12-27T03:07Z The owner suggested in T772 that an installing app should remain selectable and that Move to Trash could cancel the installation. T1933 checks the permitted cancellation and what happens if it is too late. Keep cancellation distinct from the removal and data choices.
- 2026-12-27T04:54Z unblocked: The owner chose a row context menu and asked for grouping, with an Applications default.
- 2026-12-27T04:54Z Owner, 27 December 2026 UTC
  - I think the Files app should also support "group by" like finder. And like we do for sort, there's a global default (no grouping) and then the user can override per folder. For the Applications folder we would default override to group by status so that Uninstalled apps are separated at the bottom.
  - Also, can you actually make it a context click rather then a "..." menu?
- 2026-12-27T04:55Z Kit’s context menu trial at 147c44e84 has a compatible cached renderer. Start a private sample from that version. T1957 tracks grouping across folders.
- 2026-12-27T04:55Z Prepared a private copy of the iteration 6 sample on Kit T1670 at 147c44e84 with the reviewed T1833 history changes. Checking how the menu captures the clicked row independently of selection.
- 2026-12-27T04:58Z App actions now use the row that opened the context menu. An unselected row leaves the existing selection alone, including after removal. A replacement record gets a new menu key. Dialogs and data visits keep the exact record that prompted them.
  - Group By starts at Status with installed apps first and the active name sort within each status. None sorts all names together. The shared Table has no section headers. The Status column and order show the grouping in this sample.
- 2026-12-27T04:58Z Reviewed the draft source and whitespace on kit/t771-context. The sample retains the existing isAbsent treatment for uninstalled rows. The T1670 Kit draft needs that preview addition before the scoped type and drawing review.
  - Grouping is local to the sample. T1957 covers persistence. No tests, builds or drawings ran here. The registered preview is unchanged.
- 2026-12-27T05:00Z Combined Kit’s T1670 row menus with T772 dimming in the private preview. The Files sample type-checks. Its first light and dark pictures rendered with six installed apps followed by two with kept data. Checking the menu on an unselected app.
- 2026-12-27T05:03Z The second set of pictures waited two minutes for normal memory pressure. The sample uses a new row key when an installation changes. A dialog checks its target and the original selection separately.
- 2026-12-27T05:08Z Reviewed local preview 8b4a3c593 on 42e6d5fcf. Kept the branch’s existing launcher, folder cache, window store and standard navigation shortcuts. The Files entry type-checks. The grouped and ungrouped examples draw in light and dark. Removed apps keep their explicit Status and T772 treatment.
  - The offscreen host did not show the system menu. For stills I used Kit’s Preview with preset targets. With Notes selected, Music showed Reinstall and Files showed Reset with Move to Trash disabled. I read the row-key path but did not exercise live pointer input, app launch or removal. T1960 covers section headings. T1957 covers saving choices.
- 2026-12-27T05:08Z preview: canvas kit/t771-context: Apps/Files/Apps
- 2026-12-27T05:08Z blocked: Waiting for review of the context click and Group By in iteration 7. T1960 covers headings and T1957 covers saving preferences. Real removal needs T770 and T1331.
- 2026-12-27T05:53Z unblocked: The Table draft now supports headings. Prepare the next sample with the existing context menu and dimmed uninstalled apps. Keep iteration 7 intact until the pictures have been read.
- 2026-12-27T05:53Z Using the T1960 and T1661 TypeScript changes in a separate worktree based on iteration 7. This keeps T1670’s working native module and avoids a second native build.
- 2026-12-27T05:55Z Started the grouped preview from iteration 7. The newer Table draft also contains changes to cell editing and color tokens.
  - I am keeping iteration 7’s editing, colors, dimmed app rows and row menus while bringing in the Kit heading support.
- 2026-12-27T05:56Z Local preview 302be87c9 on kit/t771-groups adds Installed and Uninstalled headings when grouped by Status. None keeps one list.
  - The same app records drive sorting, selection and the menu. Only Table used the old single React row option.
  - The Files canvas type check passed using iteration 7’s native module. The coordinator will review the appearance before posting.
- 2026-12-27T05:57Z Reviewed signed preview 302be87c9 on kit/t771-groups. I matched the existing T1670 module, checked the Files canvas types and drew the sample offscreen in both appearances. Six installed apps and two with retained data are separated by headings. Music and Sketchbook stay dimmed.
  - I also drew temporary copies starting with None and with a search for Music. None showed a single alphabetical list. The search showed only the Uninstalled heading. I did not exercise pointer input, live changes or preference storage.
- 2026-12-27T05:57Z preview: canvas kit/t771-groups: Apps/Files/Apps
- 2026-12-27T05:57Z blocked: Waiting for review of section headings and the row menu in iteration 8. Saving the folder choice is tracked by T1957.
- 2026-12-27T16:42Z Kit T1670 landed in 4cdf3c009. The preview already uses its proposed row menu. Check the submitted row keys again before dispatch, including during the menu delay in T1592. Leave iteration 8 unchanged during review.
- 2026-12-27T17:11Z Agreed how to stop pending changes in Show App Data with OS T1607. Read the value on the current own account. End pending edits across windows if it turns off, the reading is lost or the account or revision changes. A quick off and on can look like a single revision change.
  - Recheck before each file. Already sent work finishes or fails normally. Keep an authorized recovery copy on the original file under D535. No change to the preview.
- 2026-12-27T17:24Z T2146 checked the transfer queue with two readers and simulated accounts. After a change reached Files, neither Retry nor the next waiting file could restart a retired edit. Already sent work kept its result.
  - The switch can change before Files hears about it. Keep a final check after any preparation and before dispatch. No preview change.
- 2026-12-27T17:48Z In T2152 two processes saw off at different times. Files could still send a simulated request after Settings had learned of the change. Once Files read the new revision it canceled the pending edit, even if it missed the intervening off reading.
  - Check the current own row again after preparation and before each dispatch. Asked Kit and OS how Files can refresh that reading independently of the watch.
- 2026-12-27T17:51Z OS confirmed the list is replaced before a switch reply. Kit T2154 requests a fresh checked reading just before each edit. A timer or loss of the reader cannot stand in for a completed read.
  - Check the account ID, revision and saved value after the read and before dispatch. A change concurrent with that final step can still overlap a file operation.
- 2026-12-27T18:17Z Kit accepted the new account read for group 44 (T2144 and T2154, 3f32c72ba). In the two-process trial an edit stopped on the new revision even when the watch missed turning the setting off and back on. A fresh edit could proceed.
  - This is the last check before dispatch. A change after dispatch cannot recall an operation.
- 2026-12-27T19:26Z T2175 showed a cached account answer could allow a waiting edit after the person had turned editing off. Recheck before replacing an old result on Retry or Keep Both, and after preparation just before sending.
  - Keep sent results. A later account change can overlap dispatch. This used recorded calls. The preview is unchanged.
- 2026-12-27T20:54Z OS group 14 landed in 8cfe21dde with the account switch and fresh account read from T2144 and T2154. Recheck the current account and revision before sending a pending edit.
  - The new image and an installed Settings to Files check are still outstanding. The review preview is unchanged.
- 2026-12-28T05:26Z started: D448 changes what a person stands to lose. Update the existing Apps preview to show a document in the app’s Home before and after removal and warn before its data is erased. Keep the section headings and context menu under review.
- 2026-12-28T05:26Z unblocked: Updating the existing Apps preview for the decision in T1910. Leave the section headings and row menu in place for review.
- 2026-12-28T05:28Z The sample already keeps an app’s ID on Remove App Only, and Show App Data checks the current record. I’ll use that ID to show the same sample document before and after removal.
  - The separate Reset and Delete Data prompts also need to say what happens to documents in App Home.
- 2026-12-28T05:28Z The local Apps preview adds App Home to Show App Data. Notes shows Trip checklist.md before and after Remove App Only. Music starts uninstalled with Concert set list.txt.
  - Keep nothing, Delete Data and Reset warn about documents in App Home. The privacy prompt, default choices, context menu and headings stay the same.
  - Reviewed the two-file diff. No builds, tests or windows. The coordinator will check the preview. OS persistence is separate in T2297.
- 2026-12-28T05:32Z reworded item 3 of 'Done when'; it was: Deleting an app there removes it, with T770
- 2026-12-28T05:32Z Synced the focused canvas to main in fcd532fd8. Signed 1c204471a on the local preview branch. Scoped types passed. The unchanged Apps list and eight staged views rendered in light and dark.
  - The initial attempt to start with a modal already open timed out. With Kit’s Preview wrapper in the offscreen copies I read the warnings for both choices, retained data and reset. Both Notes states showed the checklist. This does not test a real removal or interactive focus.
  - Live persistence needs T2297 and erasing data needs T770. Neither runs in this design.
- 2026-12-28T05:32Z blocked: Waiting for the owner to review the document warning, retained App Home, group headings and row menu in iteration 9.
- 2026-12-28T07:31Z OS confirmed the T2297 layout for App Home. In Show App Data, omit only the empty mount points at its root named apps, config and user. Ordinary folders elsewhere and files moved aside remain visible.
  - The OS change uses .set-aside and adds a number on collision. Check that an original document is still available to copy after Remove App Only. Awaiting the installed image and the design review.
- 2026-12-29T19:03Z T2297 is on main. OS checked persistence in Firefox and GIMP. T770 has started the installation record for image 32 or later. Confirmed the existing agreement with OS, including documents saved only in App Home.
  - Recheck every installed branch before removal. Removing and reinstalling the same build must invalidate the old choice. Still waiting for iteration 9 review and for the live service before checking the retained document in Files.
- 2026-12-29T19:50Z Read OS T770 at 4d040d170b. The draft lists removed apps separately, with a saved name and icon when available, removal time and the source and installation ID of every branch. Kit’s current reader skips this list. Sent the draft to Kit for T1331.
  - An older service can omit the list. A saved record alone cannot tell Files whether a document remains. The data check and a fresh read for one app are still pending. Iteration 9 is unchanged.
- 2026-12-29T19:50Z Kit confirmed T1331 will expose one saved app with its branches once the OS service lands. Kit now expects the record in image 31, with the document check and fresh reading to follow. Timing remains provisional.
- 2026-12-29T20:32Z Reviewed the T770 draft at 0c63c1eb3a. Files can ask about one app again. Its saved data can be present, absent or unknown. Only a definite no supports the message that there is no saved data.
  - OS accepted two corrections. A fresh answer must say if the built-in or open apps could be read. A failed read of saved records must stay distinct from an empty list. Kit has started T1331.
  - With 201 removed apps, the first list supplies 200 IDs and a count. Files cannot ask about the last app without its ID. OS opened T2655. Check a record disappearing between pages. No change to iteration 9.
- 2026-12-29T20:32Z Kit’s first reader at 3915ce3f97 preserves an unknown data state as undefined. The preview already checks for an explicit false. Kit reports 29 tests passing against each service version. Still waiting for the complete fresh read, change notices and the installed trial.
- 2026-12-29T20:37Z Reviewed OS T770 on its branch at 9a28e1f2b6. Read distinguishes a missing app from a failed lookup. Files needs both image_apps and kept_apps known before it can conclude that an app is gone.
  - An older version can stay open after Remove App Only (T1444). OS agreed to add running on retained records in List and Read. Only an explicit false with open_mark from the same reading establishes that the app stopped. The field and the installed check are pending.
  - For a new recovery copy, recheck status and installation after opening the source (T1865). An already authorized copy keeps its original file (D535).
- 2026-12-29T20:38Z Kit confirmed that the reader will preserve unknown running status for removed apps. The first reader passed against 0c63c1eb3a. Against the newer 9a28e1f2b6 Kit reports 28 passes and one failure because kept_apps is missing in the reader. Kit is updating T1331 before OS merges it.
- 2026-12-29T20:41Z OS added running for removed apps at 08262fa425 on base/app-record. List and Read use the same observation of open builds. The regression covers removal with an older build open and its subsequent exit.
  - I checked Kit’s reader at eb55f1b01b. It preserves unknown when running is absent or false without an open mark. The test covers all six combinations. Kit reports 29 passes against the preceding OS version. The combined check and installed trial are still pending.
- 2026-12-29T20:47Z Kit checked T1331 at 1b0a339222 against OS 08262fa425 and reports 81 passes with no failures. The complete reader at a537b565bc is in the desktop 76 branch. Reviewed readApp and followAppChanges. Retire affected rows and pending replies when a service job changes the app, even on a same-build reinstall.
  - A reinstall from the command line or deletion of a retained folder can still escape the watch. Recheck before acting. A result of neither means no entry in either list. It cannot confirm erasure. The combined installed check is pending.
- 2026-12-29T22:40Z OS accepted T770 for image 31 at f9c4cfdfea. I checked the data limits and the Kit T1331 reader in desktop 76. After 2,000 entries, 32 folders deep or a scan timeout, hasData can be undefined. During an install this can apply to every app.
  - Preserve the removal warning and the choice to keep data. Check a fresh reading before acting. The design stays at iteration 9.
- 2026-12-31T01:10Z Kit is combining table and sidebar headings in T1960. The owner accepted 32 pt in the table and wants to compare smaller text. T1957 tracks that choice for Installed and Uninstalled. Keep iteration 9 available while the shared design is reviewed.
- 2026-12-31T07:05Z blocked: If you remove Notes from Files, is it clear which option keeps your checklist and which deletes it? Try Remove App Only in the preview.
- 2027-01-02T11:01Z Started the real list inside Apps (branch kit/t771-build from the accepted design). Reading, following changes, opening and Show App Data are written; types pass. Next: controller tests, off-screen pictures and real-window checks.
- 2027-01-02T11:12Z The list is built and pushed (855a57cf3b). Controller tests pass (6). Pictures looked at off screen in light and dark, English and German. Hosted runs are going: Files' window with the place wired in by the job only (arm64 and x86_64), and unit-first.
- 2027-01-02T11:18Z Handover. The list is built on kit/t771-build at 9b1747bbbe, committed and pushed. Nothing is landed.
  - Done: installed apps with names and icons, removed apps that kept data, following changes, open by double press, Return and menu with failure dialogs, Show App Data, no removal or reset in the real menu. Reinstall is left out: the service records no publisher for a removed app.
  - Checked on the Mac: types; 6 controller tests (apps/files/test/appsPlace.test.mjs); translation check for Files (de, ko complete); off-screen pictures in light and dark, English and German, with long names.
  - Window check (apps/files/test/apps_window.py), not green. Runs gh-53289479932 (arm64) and gh-53289484628 (x86_64): 21 pass, the first 8 fail on both because the sidebar had no Apps item. Likely cause, not verified: the job's stand-in gives Files the account folder as its start, and the Trash is then not found, so Locations is missing. Later checks did run on the Apps list.
  - Unit-first: run gh-53289159004 (at 855a57cf3b), still running when this was written; not read.
  - Not checked: the full files test suite, a wired real app, an installed image.
  - Next: read gh-53289159004. Fix the stand-in (or wait for T2985 to wire Apps), then run the window check again on both processors. The job script was in a scratch folder: it patches main.tsx and files.tsx in the job only, builds Files, starts session.sh and runs apps_window.py, failing on FAIL or UNJUDGED.
