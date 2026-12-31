# Apps working plan

**First goal (December 29).** Develop Rouge on an M1 MacBook Air running Rouge. On an installed arm64 system with 16 KiB pages, open a shell in the chosen development environment, browse in Cosmos, work with project files in Files and install an app through Software. Check the same workflows on x86_64. Defer unrelated polish.

**Files on the Air (image 34).** The owner could not delete files or use Open and Save from Helion apps. Prioritize these two paths.

- **Trash (T2885, T1451).** Review moving a Home item to Trash from Files with the keyboard or menu, seeing it in Trash and putting it back. Include a conflict at the original name and confirmation before permanent removal. Keep Empty Trash and deleting a single item distinct. Coordinate the [dock entry and confirmation](16-files-app.md#trash-and-restore-under-review) with Kit (T2884, T2889) and the private account volume with OS (T783). OS targets image 36 or 37 for new and existing accounts. Verify both processors with generated files on an installed image. Never replace a failed move with permanent deletion.
- **Open and Save (T659).** Pair the Files listener with the desktop provider and the OS change in a local image with desktop 84 (T935, T1701). Check from a sandboxed caller on the Air path, including cancellation, editing and replacement. Keep the trial private.

**Task Manager on the Air (T2887).** The Memory column drops the decimal on whole values. Preview one decimal place throughout the existing MB column with numeric alignment, including individual processes. After review, check small and large inputs, missing readings and sorting on both processors.

**Owner reviews (T2877).** A fresh reader checked all 20 open design reviews. First come the location explanation during setup (T497) and the paste warning in Terminal (T507). Compare the three ways Favorites can work with tabs in the T2064 preview.

**Desktop 82 (December 30).** Scrolling, web recovery, downloads, Notes and Task Manager landed on main at `3fe5ae3bbe`. Both processors passed the Kit and desktop checks. Image 34 carries this desktop. On both Linux architectures the web view kept a download with its original profile after the tab closed (T2799). It could cancel with no tabs open. Saving needs a writable folder with hard-link support. Cosmos recovered a stalled page on Reload and let a slow page finish (T2796). Touch and trackpad dragging already worked with the scroll area’s role set to none (T2792). T2801 tracks stale child positions reported to accessibility.

With T2732 included at `e145773f87`, both arm64 and x86_64 passed the refusal check. The browser kept the address and reason when the engine could not start. The separate development trials with local pages passed all seven download cases and restored a stalled page with one Reload (T503).

**Image 34.** OS promoted `7ce0fed8bb` to latest on both processors after the second attempt of 52900441777. The interrupted disk shrink remains unjudged. The Air booted signed image 34 (52912880619). Image 34 pins Cosmos, Software, Task Manager and the framework to `c7b8a5e273` with desktop 82. Verify the installed pair of browser and page isolation helper (T2732, T2783) before using personal accounts. Check the terminal engine on arm64 and repeat the PC’s successful X11 Quit check on arm64 (T2798).

**Notes (T496, T2853).** Image 34 includes the shared editor but omits Notes from its installed apps. The first combined build of Notes, Terminal and the first environment stopped before launch (52911273677, T2866, T2867). The launcher needed two tab labels in seven languages. OS started a new build with the corrected trial revision `23b9fabd6d` (52920740012). On both processors, open it from the launcher, edit a note, quit and reopen it. Verify the text and selection.

**Installed on image 23.** Files lets people [rename an item](16-files-app.md#new-folder-and-rename) in Large Icons, List and Columns without leaving the view (T634, T775). Two overlapping windows returned in order after sign-in (T1709). Settings let a person without administrator rights change their own password (T2446).

**Installed on image 24.** Both the launcher and the shortcut list opened the front Files window’s folder with nothing selected (T1709). The active output name matched in Settings, the sound menu and the sound server (T498, T2477).

**Image 31 on the x86_64 test PC.** Settings recovered both saved permissions after the apps service restarted (T498, T2559). The File menu followed the front window (T2369). Rename stayed in each of the three views (T2536). Return in Favorites and on the divider left the selected filename alone (T2560, T776). The next Files check needs a directory read that finishes after the person has left the folder.

**Image 30 TEST on arm64.** Changing the identity permission in Settings survived reopening and updating an app (T2559). Both switches recovered after the apps service restarted. An interrupted change needed a new press. Reinstalling the same build made the launcher ask again (T498). Use 4 GiB for VM trials through image 30 (T1542).

Image 31 landed on main at `302c7af90c` with desktop 77 (`904a450a45`). Check first launch and Quit in Task Manager (T506, T2648, T2544) on both architectures. Software’s update trial passed all 97 F14 checks on each architecture (T2661).

The [board](14-task-board.md) holds evidence and outstanding work. The [app list](17-first-party-apps.md) records the product scope. Check visible names and accessible labels against the [translation choices for feature names](39-website.md#feature-names-and-icons) (D600).

The [lead coordinator](../agents/coordinators.md#lead-coordinator) has the owner’s authority for priorities and approvals (T2284). Apps owns design follow-up, review, verification and landing. T2286 groups related changes and checks into one task and one branch per Kit cycle. Use the [shared listener](../agents/coordinators.md#checking-that-a-listener-wakes-its-session) for actual board and mailbox events.

All 30 open Apps previews could find a matching native module on December 30 (T2843). A hosted Mac supplied the one missing build for external disks. Hold Peek’s gray button treatment (T650) for the shared window button review in T2306.

**Desktop 83.** Kit landed `6d5310e686` on main. It includes keyboard reordering in Favorites (T2060), the restore fixes for Files (T2827, T2835) and the shared Open With dialog (T2658). Files still needs the call that opens the dialog (T625). On image 35, follow a link from a web page to another app and check what happens when the person declines (T2813).

**Image 33 on the x86_64 test PC.** Cosmos opened both pages, went Back and recovered after correcting a bad address. Its menu quit the app. The keyboard shortcut was missing. With the binding alone (`ff31cc42bf`), a focused page received the shortcut instead of quitting (T2852).

Software installed Text Editor in 20 seconds with one press. The edited document and app data survived removal while the app kept running.

**Files and Software on desktop 83.** Both landed at `c21330eeac` after the Apps unit and screen checks passed on both processors. All 43 active jobs passed in the full run on main (52898727777). The dedicated filesystem check passed the external disk rule on both processors (T2668). Image 35 candidate `c042363850` (run 52900457815) pins Files, Software, its catalog reader and the framework to this revision. Software separates the first-launch question about personal files from refused requests (T851). All 283 Software tests passed on each processor. After an unrelated terminal test stopped its first run, OS is repeating image 35 in 52922597388. Check Text Editor and its permission report on the x86_64 PC with that image. Repeat on arm64. Check first launch, removal and recovery after a lost reply. Keep the app’s name, icon and summary after installation and explain when it stays open after removal (T508). Kit tracks the dock icon (T2850) and OS the missing names of bundled apps (T2851).

**Desktop 84 (T2849, T102).** Desktop 84 is on main at `fe5e9bc3b7`. The Files chooser shows every PDF page and uses Kit’s fix for rapid page changes. In the chooser with a substitute PDF decoder, two quick presses of Page Down reached page 3. Two presses of Page Up returned to page 1. The file stayed selected. Both Linux unit and picture jobs passed. Preview (T643) joined Files (T2417) in desktop 85 at `8c8774d9c4`. Check the final run on both processors. The earlier runs started before Preview joined.

**Cosmos Quit (T503, T2852).** With the binding and Kit’s fix together at `7391cef2c2`, Quit closed Cosmos from both the address field and a focused page. Both keyboard settings passed on arm64 and x86_64. Plain q typed once, and neither the press nor release of Q reached the page during Quit. These trials used a generated local page. The shortcut landed in desktop 84 at `4d92df1150`. Check both focus positions on an installed image with that desktop. Other commands over a page are separate (T2859).

## Order of work

**Desktop 81 and image 33 (December 30).** Desktop 81 landed at `c0b80c9d85`. Its dock responds across the full height of an item (T2790). Software and Cosmos landed together at `f148979be1`, the common revision in the image 33 build (`231cdf883a`). Both Linux architectures passed the Apps unit and screen checks. All 43 active jobs in the full run (52785374414) passed. Kit’s report flagged six checks per processor without a verdict in five runs. Kit tracks GTK drag and app launch coverage in T2800. T2668 tracks the external disk check. Verify the installed packages before closing T851 and T503.

Image 33 landed at `c7b8a5e273`, including the changes from image 32. The first image 33 build stopped in the x86_64 service test for an unavailable catalog (52786450312). Apps reproduced the race on arm64. The OS branch now holds the test server’s reply until the first reading (`68c1b9c049`, T851). The TEST image (52833758607 at `fc3f451f9a`) includes the catalog fix and the Software test repairs (T516, T2397). Software, Cosmos and the installed framework all use `f148979be1`.

1. **Open Terminal in a development environment (T507, T2349).** The trial client reattached to the same shell and recovered 120 lines in a test sandbox on x86_64 (T826, T2354, T2722). Desktop 80 includes Kit’s two-way stream (T2723). If a reconnect reply goes missing, the client checks the session list before retrying once with the same session.

   Open directly in a terminal (T507). List sessions under each environment in the dropdown. Each session starts with one tab and each tab can split into panes. Restore the previous location on reopening. Keep the approved 28 pt dropdown beside Kit’s animated tabs (T2814). Use the preferred 11 pt sample and slightly dimmer content in inactive panes (T2822). The owner approved iteration 9 at `54edba59ba` for v1. The tall pane draws its yellow outline once. Tab styling continues in the shared control. Keep the standard panel color in both appearances (T2815).

   In the 11 pt sample, the same command was 88 pt wide in interface text, 122 pt in ordinary monospace and 126 pt in Terminal. All three were 13 pixels tall at 1× (T2833). Keep Terminal at 11 pt for this round. Review the mixed text in context in a separate Kit preview with Inter and monospace in the same lines at equal point sizes (T2864). Terminal keeps Fira Code while Kit compares monospace fonts (T2870).

   **Turn on Developer Mode in Settings (T2868).** The first preview at `c9ebf8ddfa` uses sample accounts. The password field is disabled. After design review, use the account service (T2352, T2458) to let an administrator turn it on for their own account. Check that the first environment appears once with Projects (OS T2867). Show how to reach the switch when Terminal has no environments. Turning it off stops running sessions. The folders remain. Test this path from a clean installation with Terminal (T2866) on both processors.

   **Open the first shell (T2872, T2867, T2871).** Turning on Developer Mode creates Development with Projects. The first start downloads about 400 MB. The first preview at `a045c8f49c` shows progress with or without an estimated total, explains a failed download and offers Retry. The total may change.

   When the service answers “preparing”, follow that environment with Kit’s `waitForSetup` once a second. Repeated unreadable replies should end the wait. Downloads with no estimate can still continue. Continue the original request once it is ready. If the window closes or the environment disappears, stop waiting. Never repeat a request whose outcome is unknown. Check with Kit’s test service and then with a fresh account on both processors.

   After the first environment works, add creation, renaming, folder changes, stopping and removal to Settings with OS T2867 and Kit. Keep app links in their own review (T2726).

   On `kit/t507-live`, Terminal restores the selected workspace or opens the first available session. When there is no session, starting one takes a press because it can start a stopped environment. If the saved session has disappeared, ask the person to choose again. Check this with the installed service. Remote rex hosts come after v1 and depend on Tailscale (owner, T507).

   Keep one `useTerminal` hook mounted per pane when switching tabs. Only the active tab needs views (T2819). Check that each hidden pane keeps its screen, scroll position and incoming output while losing focus and clipboard access. Closing a window should release the local terminal and leave the shell running in its environment.

   On arm64 and x86_64, `bdef6f784c` passed 45 tests and six input checks with Ghostty’s text engine (D483) and a test session service (52908845436, 52908852485). The inactive tab kept receiving output. Dragging the divider resized both panes. The left pane took input after reconnecting and reopening. The shared tabs from `9f3f9574b0` are temporary. Bring only the app changes to Kit’s combined build when the tabs are approved (T2814). Kit has the translations in `384a3938f3`. Check the installed trial (T2866) with an environment that already has its image. Repeat with a first download before shipping.

   All four arm64 input checks passed (T2721). Desktop 82 has the control. Image 33 has the library recipe (T2734), but its framework still omits the engine. Image 34 builds the host with the terminal engine (T2811). Typed input reached a test shell and drew its answer. Check the installed terminal on arm64 with 16 KiB pages.

   On the first image with the linked engine and the Terminal app, verify the session grant on arm64 with 16 KiB pages and on x86_64 (T2722, T2723). Wait for the end of replay before accepting input. In a disposable environment, print 120 numbered lines and check the final line. Resize the window and compare the rows and columns reported by the shell. Scroll back, select a middle line and copy it into a test field. Close the window while a foreground program waits for input. Reattach, finish that program and verify its output and the earlier history. Show a stopped or missing environment without falling back to a host shell (D502). Coordinate new windows with Kit (T742).

   Check Control-C with and without a selection, Control-V and the chosen Command shortcuts with a foreground program (T1796). In Neovim and tmux, check that a program in the focused session can copy text and that the person can paste it. With Kit’s desktop 82 change, a program asking to read the clipboard must get an immediate empty reply. Without a reply Neovim waited ten seconds. Confirm that background output and replay leave the clipboard unchanged (T1031, T2721, D435).

   Iteration 10 of T507 shows the warning for one line ending in Return and for four lines (T2809). Cancel is the default. After review, use Kit’s line count without reading the text. Dismiss the warning if the pane or its connection goes away. Skip the warning when the program asks for marked pastes. Before shipping, settle how to recover from an app crash without replaying the output that caused it (T2810). The environments service already keeps the shell running (T2354). Check Copy, Paste and Select All in the menu as well as from the keyboard. Verify that Clear History keeps the current screen.

   **Link an editor in Settings (T2726, T2356, T2357).** The first Settings preview uses sample links. Desktop 80 includes Kit’s link interface and automatic question. Match installed editors to the links and saved refusals. Include editors with no previous answer. Check where each editor’s commands run. A link lets the app read and change the whole environment, including what the person types in its terminals (D457). Check that unlinking stops the editor’s commands in that environment and leaves its other links intact. Explain that the editor keeps access to the folders until it closes.

   OS accepted the link service for image 33 (T2356). The Settings controller passed five checks with sample installations. Connect it to the page after review. If the live page is in that image, check it during the VS Code and Zed visit (T2358). Otherwise repeat those steps on the first image with both. Check that launching from the editor’s icon uses the first linked environment once Kit adds that behavior (T2357).

2. **Run Cosmos as an installed Flatpak (T503, T2731).** Cosmos opened from the launcher without file grants on arm64 with 4 KiB pages and on x86_64. The test server received one request for the first article, none for the second while offline and one for that same address when back online. Both titles matched.

   Desktop 81 keeps the window background until the page paints (T2774, T2777). I checked that the web code on main matches the tested version. Cosmos keeps the failed address available for correction. Check first paint in both appearances, an offline visit, correction and Back on the Air with image 33. Review the offline error page with the owner (T2058).

   The prebuilt engine is limited to test and development images (D570). Image 34 pairs the page sandbox helper and launcher (T2783) with Kit’s protection (T2732). OS verified the installed pair in virtual machines on x86_64 and arm64 with 16 KiB pages. The signed Air image and the 4 KiB arm64 VM have the same Web revision, `c71de6e7537e` (T1662, T1674). OS verified page isolation on the x86_64 PC. Keep personal accounts out until page isolation is verified on that image. Then check that an update preserves the profile (T2378).

   The [first window](17-first-party-apps.md#cosmos) followed a link and went Back on Linux arm64, Linux x86_64 and Apple silicon macOS. On both Linux targets, the development window kept the page and history through a layout change (T2685), kept two profiles’ cookies separate (T2686) and copied text to another app (T2342). Check that cookies survive reopening and a link can open in another tab. Image 33 gives Cosmos no folder access. Check a download when its tab closes with Kit’s live engine (T2097, T2799) before choosing how to save the file in Downloads. Uploads need the system chooser.

   Review all four combinations of tab placement and address entry (T2058). Check horizontal sidebar swipes with Kit (T2061). The [browser study](cosmos-comparison.md) and Favorites comparison (T2189, T2064) separate open choices from the requested controls. Easels are excluded.

3. **Check Files on the installed desktop with OS.** Verify external drives (T2031) and the system chooser (T659, T935) on arm64. Both close orders passed on desktop 64 (T1490, T1706). On image 31 both title bars stayed accessible (T2589). Check menu commands while a dialog is open and after a window closes (T2369). Check thumbnail reuse across sign-out, the cache limit and eviction order (T1735). Verify access and storage before enabling Trash and Put Back (T1451).

   On image 33, the same saved window returned after a desktop session restart. Ctrl-W removed only the closed window’s record. A manual launch after both windows closed opened Home with a new window key at the old position (T1678). An app that opened automatically took the keyboard. Repeat on image 35 (T2827). Before any input, check which window has the keyboard and confirm that the new Files process owns the same saved folder, key and placement. The first Ctrl-N should open another Files window.

   A desktop restore can overlap a crash offer. Files now checks which run owns a window before showing the folder (T1678, T2835). On both Linux architectures, upgrading the database from version 7 to 8 kept the selection, the older app left the data and backup intact and closing Home left Work open. On the x86_64 image 35 candidate with `c21330eeac` (52913847894), Reports kept focus in all 11 samples over 10.5 seconds after a desktop restart. Closing Plans left Reports open. After both closed, a manual launch opened Home at the saved position with a new window key. Check sign-out, a refused write, a crash during restore and expiry. Keep uncertain records (T2105).

   **Files on the Air.** On x86_64 TEST image 33, opening Downloads from the dock kept Home’s selection intact (T2760, 52884300267). Ctrl-Q closed both windows and removed the dock dot. Clicking Files reopened Home (T2754). After the dock refused an unreadable folder, Home still lacked keyboard focus at 4.62 seconds. It had focus again by 6.55 seconds (T2848).

   Repeat the dock and selection checks on the Air with image 34. On the first image with desktop 84’s fix (`41a5315ed3`, T2848), try typing in Home immediately after the dock refuses a folder. If the person switched windows, the newly chosen window should keep the keyboard.

   On both processors compare two differently sized windows. Give a new window the front browser’s size and a separate position. With none open, keep the last closed window’s size and position (T2769, D245). Review a smaller Large Icons grid (T2758) and naming a new folder in place (T2759) with the owner.

   **Closing Files under memory pressure (T2680, OS T518).** Keep Files out of automatic shutdown. On main, Files now reports Home edits and pending transfer results through completion (T2682, `de354d3bd0`). With Kit’s request to exit when idle (T2681), check refusal during writes, safe exit and a simultaneous launch on both architectures.

   **When Files cannot save a window (T2370).** Someone with a full disk may need Files to make room. If the requested folder is readable but the window can’t be saved, offer [a temporary window or Retry](16-files-app.md#window-state). The owner approved both dialogs. At `60364223a2` a failed new window write can open a temporary browser with private state in memory. Transfers still require a durable record. Verify the combination with Add to Dock at `53c8513d77`. Cover failures before the database opens separately. Before moving visits to the reserve, settle how to handle a restored older backup that looks like a first upgrade. Check that reopening can save again without repeating any file operation. A newer database still requires a compatible version of Files.

   **Screen reader (T1105, D478).** The installed reader gave the correct folder counts on all six visits on arm64 image 30. Image 31 announced the first selection and the two selected items on return once each (T2644). The Files branch keeps keyboard focus on the listing when Ctrl+O opens a folder after a click on Back. Repeat with one and five rows on the installed reader. Check the separate count of available items in Large Icons with Kit (T2797).

4. **Open and save a document across apps.** Keep the approved compact and full Save layouts (T659). In Open, keep Allow changes checked by default where offered. Show the Read Only column when the folder contains a read-only file. OS found the same behavior with and without its proposed portal patch. Check the installed portal (T2782) with the desktop change (T935). Both files in a mixed selection must arrive. With the box checked, the app may save only the writable file. With the box unchecked, it may save neither.

   **Unreadable items (T659, T2840).** If Kit reports a file or folder that cannot be read, keep Open on screen with the selection intact. Identify the affected item so the person can change the selection or try again. Send nothing to the caller until the whole selection passes. Save keeps its existing checks.

   If the chooser cannot open or delivery fails after it closes, offer Cancel and Retry. Retry opens the chooser again and requires confirmation before writing. Review access (T1718) with Kit before enabling the system route (T935). Check links and keyboard focus in the live dialog (T943, T948). Open a picture and a PDF from Files, first in Peek (T650), then in Preview (T643, T103). Keep the approved close button size in Peek and try a translucent button over the window material. Verify the installed read grant (T844), independent windows and closing either document. Save to an explicitly chosen location and check replacement, refusal and cancellation. Preserve the existing file on failure.

   **Choosing a folder on an external drive (T2669, Kit T2668).** When an app asks for a folder, explain in the dialog that the person must choose a folder inside the drive (D456). Keep individual files at the top available for Open and Save. Check the dialog and the portal together.

   **Packaged PDF viewing (T2646).** The lead coordinator approved packaging Poppler separately with its own notice on December 29 (T2647). OS measured 5.71 MB installed on arm64 and 6.13 MB on x86_64. Closing the helper’s output stopped drawing within two seconds on both. With the framework from image 33, cancelling `readPicture` while Poppler drew stopped all three processes within 12.08 ms on x86_64 and 3.49 ms on arm64 in the packaged test app. Both then read page two of another PDF and rejected a truncated file. Open a PDF from Files in installed Preview and change pages with the same read-only grant (T844).
5. **Install, launch and update an app.** Check the image’s own Software package from the launcher on both processors (T2397, T515, T2069). On the x86_64 image 33 TEST guest, one Install press created one job. The installed version matched the offer after relaunch (T851, 52867566082). The catalog was already loaded. Check the first download separately. Follow a search through permission review to Install (T508, T516, T851). Check one job per press and recovery after a lost reply. Remove the app and confirm its documents remain. Verify the chosen source and build, low disk space, updates and removal on both processors. Open the app from Files (T771). Under [D448](../decisions/D448-every-app-has-a-home-of-its-own.md), warn before deleting documents in an app’s Home. With private Homes on disk (T2297), compare Save and reopen through an app’s own dialog and through Files (T1082). Check that Show App Data still reveals documents after removing only the app and Settings counts them once (T802). Check the installed inventory and restart advice after a shared browser update (T1662, T2277). Open Settings from the related system control (T372, T498). Check real power changes, default viewers after restart (T645) and automatic update preferences (T852).

   **First catalog download (T508, T516, T851, T2729).** The service starts fetching when Software asks for the list. Keep a matching saved catalog visible offline or after a failed attempt. If the source changed, hide the old catalog. When the service gives no download state, check the list again on a change notice, on return to the window and once after five minutes. Only a person can request a refresh that allows a metered download.

   The installed product page lost the icon shown in Discover. Check the exact installed copy’s artwork and summary. Let Kit’s AppIcon supply the shared shape and border (T2392). In the same preview, show the permissions an installed app gets by default. Software cannot see the person’s answers. Direct people to Settings for their choices. Check that a missing answer never appears as a refusal.

   **After removal (OS T770, Kit T1331).** Desktop 76 supplies [app change notices and a fresh reading](../kit/docs/changes/2026-12-29-T1331.md). An unknown running state cannot establish that an app closed. OS accepted app records for image 31. During installation or after scanning 2,000 entries, the service may be unable to tell whether an app has data. Keep the warning whenever data may exist. On removal, keep the data and check that Files moves the app from Installed to Uninstalled. Verify the document separately from the saved app record.

   Reinstall the same build through Software with a removal question open in Files. Discard the question but let an authorized recovery copy finish from its original open file (T1155). Check an unreadable list and finding the 201st removed app (T2655).

   In Applications, check the [Installed and Uninstalled groups](16-files-app.md#folder-grouping) with Kit’s shared headings (T1957, T1960). A heading must stay out of selection and app menus. Check that turning grouping off survives a restart.

6. **Browse and eject external disks safely.** OS tested Kit’s client from desktop 49 against the [disk service](../os/docs/external-disks.md) on arm64 with virtual FAT and exFAT drives (T2034, T2035). Desktop 50 includes the Files volume reader (T2031). Connect [Files and the chooser](16-files-app.md#external-disks) to an authorized volume and retire its listings when it closes. Verify the approved sidebar (T2032) with one row per partition and one eject per device. Use system notifications for warnings even after a drive disappears (T2580). Check that each person opens the disk independently and that eject names another person still using it without disrupting their work (D456, T2305, T111). On both architectures check two drives with matching names, a busy eject, reopening and unplugging during a transfer. Verify that closing either volume releases a queued selection (T2283). Only show removal advice while the current attachment still qualifies for that exact eject number (T2282).
7. **Design access to shared folders on the network.** Start with finding a server in Files and opening a film directly in a sandboxed editor (T2364). Work through a failed save, reconnect and a busy disconnect with OS and Kit alongside the external disk design (T2032). OS will bring the open choices together in T104 under [D169](../decisions/D169-great-built-in-smb.md) and Q164.

## Integration and review

**Video (T504).** Iteration 1 uses a still and a simulated clock to review play, pause, seeking and replay. A second entry shows an unsupported file. Once Kit reports a busy decoder, explain how to free it by closing another video and retry only when the person asks. Server libraries remain separate (T1685).

After approval, check [local playback](../kit/docs/video.md) from a read-only document launch. The [player package](17-first-party-apps.md#video-player) needs Kit’s decoder declaration (T2642, planned for desktop 78) and the matching OS grant (T2628). On both architectures, seek in H.264 and H.265 recordings with AAC in the installed player. Verify sound stays in sync and record the decoder in use. Include portrait video, non-square pixels and playback without a sound device (T2636).

**When a service restarts (T2609, T2574).** Image 27 can close a waiting call. Resume the Settings automatic updates watch and interrupted Software catalog reads after a pause. Discard incomplete results and stop when the reader leaves. Never repeat a setting change or an install. Coordinate the shared desktop checks with Kit T2608.

On image 31, Settings showed that App Permissions were unavailable during a service restart. The saved microphone and identity choices returned within 12 seconds without a write (T2618). On arm64, interrupting a check before saving required a fresh press (T498).

In first setup (T497), keep the approved input style (T2787) and Personal setup spacing. Replace example names with prompts and let the person edit the suggested computer name. Use the system’s current static name as the suggestion in the installed app. Try a single page for location, usage data and error reports. Start with location on and let people switch it off to enter a city. Shorten its explanation and review the shared two-line row with Kit (T2823). Leave usage data and error reports off and use sample data until the reporting questions in Q129 are settled. Use the lock screen’s Accessibility menu, show the Wi-Fi password step and let people find a time zone by a nearby city such as San Francisco. Center the recovery check and the appearance choices. Show the selected wallpaper, visible accent colors and Light and Dark previews. Kit reviews the shared avatar border (T2594) separately. The owner kept the existing lock screen controls in T2595.

On both Linux architectures the Notes window at `f35d9f033f` preserved the draft when the database refused a write, held Close and Quit, saved once on Retry and reopened the edit (T496, T978). The controller and tests on main match both runs (T970). On a clean install, launch Notes with the shared editor from desktop 82 (T791, T1593) and repeat the recovery check. Check short documents and empty lists with the approved scrollbar (T2336, T2738, T2778). Preserve [library identity](17-first-party-apps.md#notes) and formatting (T1477, T2241). Keep the compact save warning until Kit supplies a shared in-app banner (T2784).

Check with Kit (T2781) whether each local database can reserve space for small edits while keeping backup and history. Use Notes to measure what still fails. Keep the original and the latest edit available if a write fails or another edit has already been saved (D543).

Settings opens on the test PC from the launcher, dock and system menu (T2387). On a clean install, change a live setting and compare Power and Sound with the desktop controls (T498). Check that missing hardware and an unavailable service look different. Ship working pages while the visual review in T372 continues.

Show the current Wi-Fi IP address in Settings on the Air (T2757). Check that the address belongs to the joined network and disappears on disconnect, even with a cable connected.

Open the matching Settings page from each menu bar status menu (T2533, T498). Kit owns the menu items and shared link names. Apps adds Wi-Fi, Bluetooth and Keyboard in that order and enables each item with its page. Check each link at launch and in an existing window, including when a search hides the destination. Preserve window size and restore the last page on an ordinary launch.

Settings and the sound menu share device names as of desktop 68 (T2492). Image 24 confirmed one connected output. With the installed checks in T2477, compare two outputs of the same kind and a device actually named “Speakers”. Check that the kind and number translate together, an unknown kind keeps the full device name and the selection stays with the same `node.name`.

On image 29, connect a screen that shares a sound card with the speakers. Both outputs should appear in Settings and the sound menu. Sound should stay on the speakers until the person chooses the screen. Unplug the screen and compare the selected output and the list again (T2478, T2614). Check what the reader says when the reported volume is 110% but the slider can set at most 100% (T2612, T498).

Review Keyboard with Kit (T1922, T2481). Use Kit’s translated layout names and check how people add, order and switch typing methods and forget learned words. Once Storage is available (T802), open it from both low-space warnings (T1781, T2479). Try with Settings closed and already open.

With the section controls in desktop 69 (T1630), check the Sound output note (T498) and the automatic updates switch (T852) with a screen reader. Announce a pending or failed change once. Keep focus on the control and keep repeated readings, volume percentages and the return to ordinary help text quiet. Make Check Again one action and keep the arrow on rows that open another page.

In Storage (T802), iteration 5 at `86bb83dc8d` puts the gauge, legend and sections in the same order. Start with System, then People, Your Files by category and the full list of Apps. Hide People for a single account. Highlight the hovered segment and its legend entry together. Distinguish a measurement under way from an incomplete result.

In the next Settings design round (T372, T802), use one section part for the Storage gauge, legend and explanation, and another for battery history. Check the spacing and search highlight with and without an adjacent row.

On image 23, only the new password opened the disposable account and its folder after sign-out (T2446). Image 29 adds an automated check using both the pointer and keyboard (T2447). Check which actions each account allows (T2406, T2424). Show Dev Mode only for the signed-in person when the service offers it (T2458). Distinguish an unknown state from Off.

Try Kit’s protected recovery key display against the installed service (T1984) for adding a person, replacing a key and turning on advanced protection. Confirm only after the whole key has appeared. Dismissing the page must end the offer.

Files restored the selection in Documents on image 22. Image 23 confirmed the selection in Home and the order of the two windows before either was activated (T1709). On image 24 both New Window commands worked (T741), but the new window covered Home completely. Recheck placement with Kit (T2589) and keep sign-in positions intact.

On image 22 the dock showed each Files window’s folder name, including the minimized window (T2451, T2390). The app switcher showed Files once. Command or Alt with the key above Tab cycles through its windows directly ([D264](../decisions/D264-a-row-of-icons-switches-between-apps.md)).

Use **Add to Dock** and **Remove from Dock** in the Files list and sidebar, following the changing labels in Favorites (T2417). The owner approved iteration 2. Both menus now follow the dock’s list on `kit/t2417-live` at `77521e4d12` (T774, T780). Each Linux architecture passed 913 Files tests. Kit reproduced a gray selection frame as the menu closes (T2863). Ship both sides together in desktop 85 with Kit’s dock change at `3c69e28ded`. On both processors, a pointer press added Documents from the list and removed it from the sidebar. Desktop stayed selected and Favorites stayed intact. After sign-in, verify that removing one of two identically named folders from the dock leaves the other shortcut, both folders and Favorites intact.

Check the [approved folder views](16-files-app.md#folder-views) in the live Files window (T775). Use one selection and search across Large Icons (T777), List and Columns (T776). Check editing names in place (T2382), resizing and two windows restoring different views (T786). On the image 31 PC, Rename preserved the extension and returned focus to the row (T2536). Replacing a nested folder showed the new contents within two seconds. Check that a late result cannot change the current folder or its selection.

Use Kit’s folder and file drawings in all three views (T1126, T1907, T2386). Check the first frame, selection in active and inactive windows, and that real thumbnails take precedence.

Before Files updates its window database, let Kit keep the previous version (D282, T2554). If there is no room for the copy, ask the person to free space and reopen Files. Check that the saved windows survive and a newer database is still refused separately.

**[Task Manager](17-first-party-apps.md#task-manager) (T506, T2544).** On image 28, Force Quit ended the selected copy with its helper and left the other account alone. On arm64 image 31, Quit closed just the selected Calculator copy. Task Manager warned when helpers stayed. Text Editor kept edits after Cancel and reopened the saved text. Quit twice failed to reach a visible VLC window on X11. With desktop 82 on the x86_64 PC in image 34, Quit closed only the selected VLC copy. Changing rows cleared the old message and left both actions available. Repeat on arm64 (T2798, T1151, T919).

**When an app stays open (T2544, T2656).** On desktop 77 candidate `7e3426ed22`, Quit closed one copy. After three seconds Task Manager identified the stopped copy as unresponsive. When the group shrank, the selection cleared. The warning suggested Force Quit while the button was dimmed.

Desktop 78 landed on main at `4a6fe5f21b` with the selection fix from `80e415679d`. Image 31 still carries desktop 77. In the arm64 trial the remaining copy stayed selected. Force Quit was available immediately and Cancel kept the process alive. Repeat on both installed architectures. A new selection takes precedence. Never select a replacement or carry a Force Quit confirmation across a change of targets ([D541](../decisions/D541-task-manager-quit-scope.md)).

**Quit in Task Manager after desktop 81 (T506, T2754).** Files closes its windows and stays ready in the background. Explain why its memory use remains visible, and say when it has no windows to close. Use the app’s declaration for the selected installation. Keep the warning for an app that stops responding and keep Force Quit available.

The desktop can miss a hang that begins after Quit if nobody interacts with the app. Task Manager relies on the desktop’s reports. In the next design review, check how to distinguish two copies started in the same minute.

The two accounts saw separate lists. CPU sorting moved rows under the pointer during the trial. The fix on main (`12143bf955`) orders equal displayed readings by name and holds row positions for 500 ms after pointer movement. Both Linux trials showed new readings during the hold and selected the intended row. Repeat on the installed system. Verify search, sorting and reopening.

**First launch (T506, T2649).** At `958be9d6e6`, a second copy appeared briefly before permission in both collapsed and expanded views. At `7e3426ed22` the helper reported all five launches as waiting from the start. No extra row appeared in 5,246 samples. Don’t Open left no warning. After a 64-second wait with the switch off, the first row appeared within 1.14 seconds of Open.

The latest launch and Quit trials used the arm64 TEST image 28 with the desktop and native module replaced for testing (T210), 4 GiB and the memory guard on. Repeat on a clean install from main on both architectures. Time the answer, sandbox launch and first row against the two-second target.

The owner approved [Software](17-first-party-apps.md#browsing-software) iteration 7 for v1 (T508) and the separate download choice for each catalog on metered connections. Use Flatport as the reference for a fuller app page. Show size with the other package details and keep it easy to find. Explain what the app gets immediately and what it must ask for.

Give About and release notes the wider column. Put Permissions and App info in two separate cards in the narrower column (T508). Check that both cards still make sense when they stack in a small window.

Software and its catalog reader ship together in the TEST image (T2397, T515, T516, T2403). On both processors, the installed app on image 33 read through the service socket. One reader imported 3,430 entries after a change. From opening the helper through copying the finished SQLite index took 177 ms on x86_64 and 345 ms on arm64, including sampling. Unchanged searches and a fresh launch never opened the catalog. Closing Software during a partial read preserved the previous index. Reopening replaced it once (T2069).

With Software open, stopping the service ended a partial read in 13 ms on x86_64 (52910433658) and 9 ms on arm64 (image 34). The old index stayed complete. When the service returned, the same window showed the new summary after one read (T2069). Check that Software follows the image’s source order, currently Flatport before Flathub. Review the switch to Kit’s app icon control with images supplied by the catalog service (T2330).

**Software update trial (T2661).** After Refresh, the inventory can show a new build up to a second before Software offers Update. The test on main now waits for the action. The production controller is unchanged. All 28 local replay cases passed. On image 31, F14 confirmed one install, one update and one removal in three distinct jobs on each architecture. The controller took 4 seconds on x86_64 and 12 seconds in the arm64 VM.

In Software, describe the question about letting the computer confirm it’s you when the system lists it as pending (T508, T2530, D475). Keep that question separate from granted access. Use the owner’s spelling Flatport in the hardware report (T2372).

The first-launch dialog and Settings both use “Ask you to confirm it’s you” (T2558, T2559, D475). On both Linux architectures the saved choice survived reopening and an update. Testing an actual identity check awaits the desktop password prompt (T2530).

Image 30 stores each app’s permission to accept connections from other devices on the same network (T2334, D454). The owner approved the switch and the one-sentence warning in T498 iteration 2. The controller passed 31 local checks. Connect it to the selected app’s page after T372. OS has a separate question about apps finding and connecting to devices such as TVs (T2820).

The automatic question needs the system to tell the desktop when an app is waiting for a connection (T2725, T2719). Try a game that uses UDP and gets no prompt. Check that a person can allow connections from Settings, reopen the page and withdraw permission.

Desktop 69 includes the American English date fix and matching Software test (T2510). The Files branch brings all 18 Korean prompts into Kit’s formal style (T2519), including two added for startup failures. T2544 covers the two Task Manager questions. Keep the translations marked as drafts pending review.

The owner approved Preview zoom in T643 iteration 10. On desktop 81 the original image tracked the pointer within a pixel in 76 samples during simulated pinches. The 64-point jump after release did not recur (T1118, T1120, T2749). The combined Files and Preview checks passed on both processors. Before landing, resolve the interrupted transfer notice in Files (T1689) and repeat the combined checks with desktop 84’s shared reader.

At `3e83a5b1a8` Preview and Peek use Kit’s page column and page keys. Preview counts two quick key presses from the requested page even while the first one is still scrolling. Both processors passed 40 tests and produced identical pictures of the three PDF examples in light and dark at 1× and 2×. Opening an installed document still needs T844.

The owner approved the PDF layout in T643 iteration 12. Open PDFs at the size of the first page, filling the content area. Connect continuous scrolling and the optional thumbnail sidebar to the reader shared with Peek (T102, T2816). Keep the page shortcuts. Check the fit on a small display and preserve a manual resize. Stop if the document changes between reads. The shared reader decoded the same scan twice at the same size. The second read took 220 ms at 1× and 237 ms at 2× on x86_64. On arm64 it took 245 ms and 263 ms respectively. Each result is the median of three reads on hosted runners. Kit tracks reusing the first picture in T2830. Measure when the first page appears in a real window separately.

The catalog reader update landed at `f986f33465` (T2707). Both architectures passed the offline release tests and packaged all 13 crate licenses. The image 33 branch includes this change. Kit added the reader tests to CI (T2717). On main at `3fe5ae3bbe`, all 79 references in the seven app manifests matched the workspace and lock file tested in desktop 82 (T2704, T2696, D567).

For a new install, follow the system’s source order ([D459](../decisions/D459-three-sources-of-apps-in-one-order.md), T1600, T851). On consumer machines that means Rouge, Flatport, then Flathub. Keep updates on the installed source. Refresh the catalog and verify the chosen source before installing. Carry the Flatport hardware test details through the reader and search index. Check the published report against the matching system catalog and bundle on both architectures (T851). The signed local test catalog in T2069 covered import and recovery.

**Opening a drive ([D569](../decisions/D569-an-external-drive-asks-once-and-then-opens-by-itself.md), T2036).** The desktop asks each person once about a new drive (T2716). After Yes, Files shows the drive when it opens. After No, the person can still open it in Files. In Files and Settings, list known drives and offer “Forget this drive” to ask again next time (T2718). Folder permissions stay in place.

When the disk service supports this (T2715), try a physical drive with two signed-in accounts (T2031). A known drive should open on connection, after power returns from sleep and at sign-in after a restart. A drive connected while locked must wait for unlock. Check removal advice against the [eject comparison](files-comparison.md#when-can-i-unplug-a-drive) and the idle drive trial (T2305).

**Remembered folders ([T2332](45-external-drives-for-apps.md)).** Distinguish a one-time photo import, a read-only film library and a writable backup folder. In Files, show which apps can use a folder and which are keeping the drive busy. In Settings, check what access remains after forgetting one folder, even when the drive is unplugged.

On desktop 81 the Linux Files tests passed on both architectures. In the macOS test VM the sidebar kept keyboard focus, each outline eject icon gave way to a 16-point spinner, and ejecting one of two disks with matching names left the other selected. Cancel kept the sample document available. Repeat with disposable media on the installed system (T2031).

On image 28, closing the trial editor just after Cancel in Save left the disk mounted in both attempts (T111). Files still said “In use” while the desktop said nothing was using the disk. Check that the Save question comes forward on the first image with desktop 74 or later (T2630).

Separately on the installed system, verify that a successful eject removes all the drive’s partitions from the sidebar, including a card left in its reader. Check that an error keeps the drive available and that trying again acts on the same drive. Check the spoken names, read-only label and Eject action (T2031, T2032).

In two trials, the system warned once when a virtual disk was pulled after unmount but before eject finished. Files left the replacement disk with the same labels alone. Next, check a failed write followed by reopening the disk (T2580). T2031 also covers a pull while mounted, physical media, an interrupted transfer and a full request queue.

Keep automatic closing off until Kit holds each volume before delivering files and all 50 handoffs in the [joint trial](16-files-app.md#external-disks) pass again (T2031, T2305, T2325). Check Open With, a selection split between apps, dragging to an app and the file dialog. Retry only files known to have missed delivery because the volume closed.

For a drag from Files (T1627), try Columns first. Replace the mount between drawing the row and dragging it. Check that the new disk supplies no file and that Escape and refused drops release the hold. A receiver reporting a move cannot by itself authorize removal of the original ([D548](../decisions/D548-files-verified-move.md)).

With the desktop 67 refusals installed, test [replacement on a full NTFS drive](16-files-app.md#external-disks) in both Save layouts (T2031, T659, T2468, T2479). Keep Save on external disks disabled until the original bytes are verified after refusal and after a second writer fills the drive between confirmation and saving.

Use Kit’s shared field error (T1900) for refused names in New Folder and both Save layouts (T2419). Check that the field regains focus without moving the buttons. Keep disk and service failures visible when focus moves.

The Files branch accepts the Open access choice. Copy To and Move To use the local folder picker. Requests from other apps remain off. OS is checking a separate local build in an arm64 VM (T659). Test two callers, cancellation, mixed access, Save and Replace. Check the desktop’s visible failure notice and the portal front end together before enabling the provider (T935, T1701, T2782).

Image 24 asks about the microphone when an app starts recording (T2299). Desktop 71 lets people change a saved yes or no in Settings (T2569, T498). On the installed desktop, verify that the switch stays hidden until the first answer and that changing it leaves the app’s other permissions intact.

For a [Cosmos call](17-first-party-apps.md#app-permissions-in-settings) (T503), the web view first needs to ask about the requesting site (T2737). Keep this separate from the image 33 browsing trial. Check that only after approval for the site and the app does the call receive live input. Check withdrawal during the call, another attempt after restoring access, and removal and reinstallation. A playback-only app should never prompt. Check the [D450](../decisions/D450-a-package-names-the-microphone-in-a-section-of-ours.md) launch question and camera separately when available.

The sixteenth base image uses desktop 47. Check window restoration across a restart (T1678), automatic locking and the language and region that apps receive after signing in again (T498).

Kit’s combined run 52210602832 passed. The Files and Software changes are on main (T2258, T2259, T2262, T2277). Use desktop 49 or later to check Finish and session shutdown separately in T856. Check release of disk selections with desktop 50 or later in T2031 and restart advice after shared repairs in T851.

Use the [short CI path](../kit/docs/ci.md#a-change-to-our-apps-alone) for eligible changes under `apps/` (T2287). Apps reviews the unit and screen jobs on arm64 and x86_64 and can [land a green run](../agents/ci.md) directly. Mixed changes and missing compatible builds take the full route. Watch the full run on `main` and fix or revert a failing Apps change immediately.

The combined image through 21 pins Files and Settings to Kit 64 and includes the compositor repair (T2391, T2432). Open Files from the launcher. In a generated Home, check that creating a folder and renaming one item leave the selection on the right row (T635, T1187). Try a conflicting name and a change of extension ([D560](../decisions/D560-files-rename-visible-name.md)), then move up one row with the keyboard.

Each Files window kept its own sidebar width through sign-out on desktop 64 (T875, T822). In a nested folder on image 23, Return on the divider hid the sidebar and Down selected the next file in that folder (T776, T2426). The toolbar button keeps focus when pressed. Keep Return from renaming a file while Favorites has focus. Kit tracks the similar focus marks on Favorites and the divider in T2560. Compare a document beside a folder in Large Icons (T1126).

On image 23 at 680 × 360, Files showed the empty folder and the full permission error with both recovery buttons in light and dark appearances. Clear Search restored all six Home items in both. In light appearance, Retry opened the folder when access returned and Go Up selected the folder just left (T866, T951). Cover List (T871), Large Icons and Columns (T2440).

Check Copy To and Move To for regular files in Home on both Linux architectures (T797, T856, T1153). On both processors, the transfer speed matched the window total. The owner approved iteration 17. The title identifies the operation and source folder. The conflict replaces the progress bar, with the suggested name below. When Keep Both takes a name, refresh any other row offering it in the same folder. Verify that the second transfer still waits for its own choice.

Check that Cancel and a replaced destination leave the queue untouched (T1173). Keep moves between volumes disabled. Check stopping a copy, skipped conflicts, completed warnings and row motion. Only the transfer window requests animated resizing (T2779). Verify it while the queue changes. After a short pause, clear only successful rows and close the window when empty (D566).

Review interrupted copies and moves in the same window (T1689). Distinguish a confirmed error from a missing result after a restart. Show what Files knows about the item and offer a useful next step without repeating the operation. Keep the approved conflict buttons (T797). Use one text size for all three lines and show the fade before the buttons in the first example.

Then check how Files can warn before a copy that cannot fit (T2508). Account for a Home that grows and for copies that share disk blocks. Keep handling a full disk during the copy, including when the initial estimate is missing.

Use Kit’s sidebar to reorder Favorites by dragging (T1690, T2060). Home can move and always stays in Favorites. Use context menus to add or remove other shortcuts. With desktop 83, check Option-Up and Option-Down on a focused row. Home should open no menu when there are no actions.

For Open With, connect Files (T644) to the desktop’s shared dialog (T2658) through T625. Kit’s large app list keeps 4 pt between a row scrolled into view and the edge (T2834). Check that cancelling preserves the selection and a one-time choice leaves the default alone. Report the outcome of opening separately from saving a default.

## Later work

- After Preview’s first release, settle what kind of signature people need on a PDF (T1610). Check how a person can save the signed document when Preview opened the original with read-only access.
- In Files, show **Use as Wallpaper** alongside the usual file actions for one supported picture (T2444, T1528). Leave the filename out of the menu heading. After review, check that moving the original leaves the wallpaper in place.
- After the installed document and app launch checks, verify [Show in Folder](16-files-app.md#show-in-folder-from-another-app) from Chromium and GIMP (T2302). Coordinate sandbox path handling with OS.
- Finish setup (T497), signed-in app resource use (T506), and Notes editing and recovery (T496, T978). Follow the [five parallel starts](../decisions/D515-first-apps-in-parallel.md).
- Keep account access with the system. For Mail, Calendar and Contacts, check [reuse of one adapter process per app and source](adapter-access.md) with a fresh channel per attempt (D564). Work through background updates with OS and Kit (Q547). Coordinate the Google provider with Branding (T1951).
- After local playback, try browsing a Plex or Jellyfin library in Video (T1685). Compare DOCX, XLSX and PPTX round trips before choosing defaults for the [productivity suite](17-first-party-apps.md#productivity-suite) (T1636).
- Cosmos on Windows needs a host and a pinned engine (T503).
- In Settings, check pairing and removing Bluetooth devices and forgetting saved Wi-Fi networks across accounts (T498, T2224, T2344). Coordinate the startup system and delay with OS (T2351). Follow developer mode through creating an environment and linking an app from Settings or Software (T2352, T2353, T2357).
- Follow the [VPN and location choices](17-first-party-apps.md#vpn-and-location-in-settings) in Settings (T498). Check the selected VPN and what happens when it fails after T2143 and T1114. Coordinate the first-start location offer in T497 with OS and Kit once T2056 has the service details.
- Coordinate the [USB writer for Windows, Linux and macOS](17-first-party-apps.md#bootable-usb) with OS and Kit (T745). Review the destination and erase confirmation before writing to disposable media. This can follow launch.
- Coordinate the agent manager with system actions (T746–T748). Confirm the app ID namespace before release ([D227](../decisions/D227-app-ids-under-com-rougeos.md)).
- After the first Mac work, let people use a downloaded model in Agents (T2836, D572). Ask the system to run the shared copy. Keep each person’s work private and leave the request on the computer if the model cannot run. Whether people can import their own models is open.

## Evidence

The [earlier log](apps-work-log.md) covers work through 24 December. The [27 December plan before consolidation](https://github.com/rougeos/rouge/blob/82932dfec55964700cc61b5ba6e66b881e189476/specs/apps-plan.md) preserves the later investigations and measurements. Record new results in their tasks and [daily reports](../reports/README.md).
