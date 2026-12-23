---
id: T771
title: Files: the apps folder as a list of apps that start on a double click
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T14:27Z
waiting: the owner
preview: canvas kit/t771-files-apps: Apps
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

## Done when

- [ ] A design round with the owner: where the list is found, what a row shows, what delete says
- [ ] Files shows installed apps by name and icon, and a double click starts one, seen in the image
- [ ] Deleting an app there removes it, with T770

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
