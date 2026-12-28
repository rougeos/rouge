# Apps work through 24 December 2026

This is the earlier plan as it stood during T1406. It preserves the order of investigations, measurements, dependencies and proposals. Some of the work it calls for has since landed. See the [current plan](apps-plan.md) for priorities and the [board](14-task-board.md) for results.

Apps owns working versions of the [first-party apps](17-first-party-apps.md). The coordinator watches the `apps` area of the [board](14-task-board.md) and receives local messages as `apps-coordinator`. Keep an active wait on the Apps area and the current design thread during review (T487, T525). Kit continues the Settings design round (T372) and Quick Look (T102).

Check that the Apps inbox and board both stay covered when messages arrive close together. Test recovery on the coordinator’s own mailbox (T580).

For apps we ship, use `com.rougeos` as the namespace and confirm it with the owner before the first release ([D227](../decisions/D227-app-ids-under-com-rougeos.md)). Files uses `com.rougeos.Files` for both its app ID and its private data directory (T495).

T1328 covers the 24 December report. Check installed behavior separately from the approved designs and work awaiting the shared Linux builds.
T1406 separates this week’s evidence from the short working order while keeping open tasks and their dependencies in the plan.

## Order of work

[Review the existing screens](apps-review-2026-12-23.md) alongside each app’s next change (T854). Compare current previews with the working source and owner feedback. T855 covers the Files browser, dialogs and Quick Look. Record findings in the original tasks. T866 brings distinguishable filenames and recovery from failed reads to the browser. Kit T860–T862 cover dialog overflow, shortened names and contrast. T871 keeps the table headers and keyboard focus during recovery.

T997 checks the existing previews and open work against Kit’s new style checks, window sizing and player information. Record any changes in the affected tasks before updating a preview.

T1018 follows the next Kit changes through the existing screens. Check scrolling around long text, Back and Forward commands, window sizing and how Files shows variable copy speeds.

T1180 checks existing windows and design previews against the new Kit window rules. Start with Quick Look, its shadow and how Escape reaches it in a file dialog.

T1204 reviews the existing screens and previews against Kit’s changes to displaying large pictures and routing Edit commands to the field with focus.

T1269 checks how existing grids describe their cells to screen readers, which menu actions can discard work and which pane edges should follow the reading direction.

T1323 reviews existing launches and confirmation handlers against the new Kit rules. Compare the desktop entries of the apps we ship with T1315, especially when a caller exits immediately.

T1350 checks the existing screens and previews for old installation records or service errors after Kit T1254. Check launch environments and repeated icon reads against T1296 and T972.

In T1272 check Files, Settings and the Store together against the same proposed service changes before the shared build. Include an incomplete system inventory and a loss of connection.

T1314 checks Files and Store when both act on the same app. Follow each job separately and check the replacement installation after a lost answer.

T1320 checks the three apps together before the next Kit build. Include the newer Store reconnect behavior and verify the shared Settings dependency only needs to land once.

T1354 checks the shared Store actions and Files commands together for the following build. Read the individual jobs on both Linux targets and keep the disposable Store test when bringing in main.

T1373 verifies the five Files and Preview changes with Kit window restoration. Check that the launcher repair and every app change from the preceding build carry through.
T1388 checks the Store’s return and search, Files transfer interruptions and Settings disk usage together with the next Kit build.
T1383 checks which completed Apps work folders can go under the shared T1275 rules. Keep live previews and unmerged work intact.
T1401 checks the Files image guide against the generated launcher and saved window migrations. Distinguish the app’s window key from the desktop’s ability to return it.

T1246 moves the Files and Settings checks to Kit’s shared test helpers (T1037). Check that neither app needs to load the component test suite.

In T1134 keep looking for an unreadable folder while letting the window rest between changes. T1086 found that repeating the same error every two seconds kept Files from releasing idle memory.

With Kit in T1132, check the published Apps decisions against the index. Keep refinements such as the limits on who sees account totals linked in both directions.

1. **Files first, including Quick Look (T118, T117).** Opening a folder and opening a new window should feel instant. The owner put Quick Look ahead of the standalone Preview app on 2026-12-23.
   - **First in Files now, Open and Save for other apps (T659).** T1069 connects the public Kit requests to the Files chooser. Enable the desktop route only with a working responder.
   - T1179 follows two waits that stopped the combined dialog tests. Reproduce the order of events and fix the cause before the next shared build.
   - In T1216 check why entering the chosen folder in an Open or Save dialog can stall when the folder is available. Keep the checks for Back, selection and the final destination.
   - Protect documents saved through an app’s own dialog (T1082). On the arm64 image, gedit, KWrite and LibreOffice lost documents saved to a temporary Home even on normal exit. Start with refusal (D545) and compare with a private Home on disk (T1071, T1909, T1910). If the owner chooses persistence, count the contents once in Settings (T802) and let people inspect and copy them out before erasing app data (T771).
   - In T1091 rebuild Files and check the other existing app bundles against the framework interface Kit now requires at launch (T427).
   - Keep measuring the first frame of Files separately from its first usable listing (T1093). T704 measured a 26% increase without a graphics card and 6% on the test PC with its card. The later image in T1110 measured increases of 2% and 3%, within the 10% limit.
2. **Build the first read-only Files window in `apps/files/`.** Kit landed the root workspace and [generator](../kit/docs/making-an-app.md) in T244. Review the existing design with the owner before visual verification.
   - T483 reads actual directories and keeps a bounded local cache fresh. Measure cold opens, likely subfolders, the first click of a double click and warm opens after closing the last window. Treat pointer prediction as a candidate.
   - The owner approved [Browse Home](16-files-app.md#first-read-only-window) in T484 on 2026-12-22. Check the real read-only window against a generated Home, including names beginning with a dot, changes on disk and folders first in either sort direction. OS T493 covers standard folder names. Kit T521 and T523 cover filled icons, table contrast, padding and per-row icon color.
   - Adopt Kit’s Back and Forward commands in T967. Mouse buttons, menus and keyboard shortcuts should all follow the same history.
   - In T1015 keep the browser’s last chosen window size with its SQLite window key. Kit T565 reports a finished resize and fits the restored window to the available screen. Explicit close still retires that window.
   - T1013 and Kit T1001 limit the Open action in the read-only browser to folders. In T1105 check folder actions and file selection with a Linux assistive client. Add document actions when connecting the chooser in T644.
   - In T1112 make a single assistive Open enter an unselected folder. One Back should return to the original folder with the opened row selected. Keep the checks that discard callbacks from earlier visits.
   - T1224 checks the row count and selection that Orca announces when entering a folder and going Back. Kit T1122 supplies the corrected count for tables with a header.
   - With Kit in T1226 follow the stale count after opening a folder. The reader reported the three rows from Home in a folder with just one file.
   - T1278 repeats the Files check with both proposed Kit fixes. Compare what Orca reports after entering each folder with the actual row count and the selection after Back.
   - T1285 compares the same folders with and without a change of focus when Files opens them. Check which count Orca announces after using Back.
   - **Resizable sidebar (T875, Kit T822).** Try the shared two-pane control in Files first. Keep the preferred width and hidden state with the window. A narrower window must not overwrite that preference. Try the divider with the keyboard and return focus to the folder when the sidebar closes.
   - T994 brings the shared filename and empty table controls from T861 and T871 into the T866 recovery design. Keep the revision and extension readable when two filenames start alike.
   - T526 checks that two Linux filenames that decode to the same text still have distinct rows and can each be opened and restored. In T722 keep typed names and saved byte keys distinct across restore, edits and opening a document.
   - **Quick Look from Files (T650, Kit T102).** Show the selected file immediately without launching another app. Try Space to toggle, arrows to change the selection and Escape to dismiss. Review the sample in Files with the owner. Keep the current selection and keyboard focus intact. T665 covers animation from the selected row. In T709 follow the selected file through edits and replacements, retaining its picture when a different file changes. In T732 follow the visible selection separately in the browser and each dialog. Measure the first appearance and subsequent changes. Share image and PDF rendering with Preview where useful (T640, T642). The panel and file types are still under review (Q163).
   - In T650 keep the current design for comparison with a shorter title bar and translucent window material around the image. Try portrait, landscape and square images. Hold the displayed picture until its successor is ready and resize the panel to fit the new picture as it changes.
   - In T767 connect visible thumbnails to Quick Look in each browser and dialog. When a thumbnail arrives late, keep the selected file open and the Save draft intact. Exercise the two shared background slots while switching selections.
   - T906 measures the time from selecting a row to requesting its Quick Look picture in Files. Compare small folders and large ones. Kit T102 isolates scrolling and drawing on the same path.
   - T988 follows a Quick Look request through decoding. Compare the first picture and subsequent selections with and without both thumbnail slots in use. Check cancellation when the selection moves.
   - T1030 checks how much memory published thumbnails use during a long scroll in Files. Keep Quick Look open when the selected row moves out of view. Check whether a fresh selection still gets its picture.
   - In T1149 follow the selected file when the folder changes order while Quick Look loads a picture. Separate a change of order from a change to the selected file itself.
   - T1161 combines the Open and Save request adapter with Quick Look in two dialogs on the same folder. Cancel one caller while a picture is loading. Check the other caller’s selection, Save draft and picture.
   - In T1174 move a picture while Quick Look reads it in a browser and a dialog. Check the delayed result, a different picture given the same name and an ordinary copy that leaves the original available.
   - T1189 follows Open back to the picture Quick Look still shows while the next selection loads. A displayed title may differ from the exact filename. Check what reaches the viewer when the name is reused.
   - In T1195 check when Files asks Kit to open the document after a selection change or a delayed file check. Kit T1191 needs the original press to bring the viewer forward.
   - T1266 keeps the original press while the table selects the file. Check that a viewer chosen for an earlier selection cannot open that document after the selection changes.
   - T1300 checks the point at which Files has handed Open to Kit. T1230 can keep a submitted request alive after the last window closes. A pending selection can still belong to a window that went away.
   - T1348 retires document and viewer actions when their browser closes, including a choice to change the default. Leave launches already handed to Kit alone.
   - T1288 checks whether Open With can find the same installed viewers that Files lists. Kit T1284 found that the launcher could list an app without being able to start it.
   - Kit T1290 covers a viewer that changes while Open With is open. Check the same case in Settings in T1291, including a choice reached from another app.
   - In T1293 recheck a Settings row if looking up a second name for the same file type reveals a different viewer. Keep the current search and selection.
   - T1010 follows the first page of a PDF through the same Files path. Check a switch between documents and a replacement under the same name while a page is loading.
   - T1057 showed that Quick Look can read the first PDF page through Preview’s reader. T1062 asks which PDF controls belong in Quick Look (Q163). Keep the image motion review independent.
   - **Copy and move progress (T797).** Show speeds. Compare a collapsed summary, a shared window and separate transfer windows. Measure per-transfer and combined rates in T798. T814 keeps one queue across these views. In T846 pass the original item to Kit T834 before each queued move and report any refusal without copying or deleting the source. In T848 bind a transfer to the selected entry and both displayed folders before adding it to the queue. Kit T800 covers copy progress and cancellation alongside the existing T726 same-volume move.
   - T1203 checks which files survive a full destination and a later retry. T617 can restore space while a transfer error is still visible.
   - T911 corrects the first speed reading when Kit reports zero and the current byte count together. Check individual and combined speeds against elapsed copy time.
   - In T962 replay Kit’s measurements on slow disks (T914). Check what people see between updates and when the last write is waiting for confirmation.
   - In T1020 read live speeds from the same queue in the collapsed summary, the combined window and each separate view. An empty file must never hide the speed of another transfer. Keep the example windows in T797 available for review.
   - In T1096 follow the speed of simultaneous copies when moving one job to its own window and closing the browser. Check that each view counts only its own work and that the last result survives the switch.
   - T1153 brings the current speed calculation and Kit’s window controls into the T797 sample. Show where each copy is going after Keep Both. When the last browser closes, leave ongoing transfers in a window that stays open.
   - In T1160 compare copying a folder with copying individual files. Check which items the current operations can preserve, when the destination becomes visible and what a person would find after an interruption.
   - T1163 asks when a folder copy should take its final name (Q532). Kit T1164 checks how to create and open each directory, including empty ones, and refuse a destination inside the source.
   - T1165 follows the speed of a whole folder copy across small files, empty folders and files that share storage. A single file finishing must leave the rest of the transfer active.
   - T1166 measures how soon Quick Look can open another file while Files counts a large folder. Check cancellation and how many directories stay open.
   - T1175 checks that Files stops before copying its own output. The destination or one of its children can move into the source after the first check. Include a child that Files has already finished and closed.
   - T1182 repeats that trial on disk with Kit’s T1164 operation. Check whether the open directory it returns can also prevent selecting a different folder after New Folder in T1177.
   - T1219 fills the destination partway through a folder copy. Check what remains when Retry encounters a file that already arrived.
   - T1225 checks what speed and progress to show after retrying a failed file when the copy has yet to reach the next file in the folder.
   - In T1236 resume the folder walk after Retry. Check that the next file actually arrives before the meter finishes. Keep a changed destination intact.
   - T1237 keeps a single transfer active between files and until the folder passes its last check. T1236 found that the queue could otherwise tell the desktop it was safe to quit too early.
   - T1242 uses one queue entry for the T1236 folder walk. Check that a real full disk leaves a visible error and a later Retry accounts for the remaining files before reporting success.
   - In T1244 keep the conflict name, sizes and Keep Both action together on the same child file. T1242 showed a child's sizes under the name of the whole folder.
   - T1294 checks Stop between files, while a conflict waits and while Files verifies the finished folder. Keep other copies and their speeds independent.
   - In T1298 keep the bytes of files that arrived before Stop. T1294 found that both views dropped the count to zero when the first file was already in place.
   - T1167 compares the folder meter with real copy callbacks. A short file can finish before the first timer tick, and a shared copy can finish without writing any data.
   - In T1168 carry the chosen folder from a Copy To or Move To dialog into the transfer queue. If a different folder now has that name, stop before changing anything.
   - In T1212 check a watcher read between the removal and replacement of a transfer destination. Keep the check that Files refuses the new folder for the old choice.
   - T1173 connects the local folder choice to the queue. Check the open destination against the folder chosen in its parent before accepting any jobs. T1168 showed that using a path alone delivered both files to a replacement folder.
   - In T1343 carry the browser’s selection into Copy To and Move To. Cancel a pending choice if its source changes. Once the queue accepts the files, closing the browser must leave the transfers running.
   - T1376 checks whether a window resize or a new file in the source folder interrupts a Copy To or Move To choice. Compare with changing the selected file.
   - T1381 reports a changed listing while a destination choice was open. Keep the existing checks on the source and destination, and let the person retry.
   - T1170 asks what to do with files that already arrived when a person stops a folder copy (Q533). The destination may also contain files from another app.
   - In T1024 try Keep Both with two views and a change in the destination folder. A name in the confirmation may already be taken by the time someone answers. Keep existing files intact and check what happens to a second answer.
   - In T1027 keep one proposed destination for the same conflict across all views. Retire the old proposal when it changes. A displayed filename can contain escapes, so carry the original bytes through confirmation.
   - T927 found that the first copy could change the destination before the rest were checked. In T930 validate the original selection together, then queue one job per file before dispatch.
   - For same-volume moves (T932), check all selected files before the first rename changes either folder. Reuse the copy queue and report each move independently.
   - In T1295 check what a copy between volumes preserves before deciding how Files should handle the original. Keep the current move refusal and every source intact.
   - T1297 asks what Move should do with the original in Home once Files has verified a copy on another disk.
   - In T953 four views of 1,000 short transfers spent 506 ms rebuilding the list over the batch. In T955 reuse unchanged rows. Keep speed readings current and actions available as soon as the queue changes.
   - T799 keeps transfers in Files. In T856 restore a dedicated window for collapsed work when the last browser closes and offer to finish or stop safely on explicit Quit. T881 asks what Files should retain for reporting an interruption after a crash. Never replay a transfer automatically.
   - In T1209 check how Files answers a request to open a folder while a transfer or Save dialog is in front. Keep a refused visit from bringing the wrong window forward.
   - T1227 measures how long a second folder waits behind a large one before Files names a window. Kit waits up to half a second for each answer.
   - T1231 compares the Linux launch times with the Mac, where closing watches on large folders delayed the next request.
   - In T1211 keep the browser and outstanding requests alive if Files cannot save a visit to a folder another app asked it to open.
   - T1215 checks local folder visits, selection and history while the window database is full or another writer holds it. Check what stays open and whether the next action works.
   - In T1218 check that Search shows the text that filtered the list even after the database refused to clear a selection.
   - Kit T1221 covers a rejected edit that leaves Search showing different text from the filter in effect. Repeat T1218 when the input control changes.
   - With Kit T1217 check the next Shift selection after a rejected folder change. A row that was never selected must not become the start of a range.
   - In T1214 have each queued Open name the browser that accepted the folder. Refuse a failed or cancelled visit explicitly so that a concurrent Save or transfer does not answer for it.
   - With Kit’s window proposal (T820), try closing the last browser while a file dialog and an individual transfer remain open (T1035). Keep every pending transfer visible and preserve its speed and any question about a name conflict.
   - T1035 found that the first copy can enter the queue after the last browser closes. In T1038 keep the session listening for unfinished work even when the queue is empty. A job already visible in its own window stays there.
   - A delayed shutdown notice let real copies and moves start after a controlled host accepted Quit (T1053). In T1056 wait for Kit T1055 to accept the first announcement of work before dispatch. A canceled Quit must allow new transfers.
   - In T1103 connect the Files session’s transfer queue to Kit’s work and Quit calls. Check a refusal before shutdown reaches Files and keep the same queue when the last browser closes.
   - T1064 found that a failed transfer lost its place on screen after the last browser closed. In T1066 distinguish unfinished work from a result someone can dismiss. A move whose destination could not be confirmed must never be repeated automatically.
   - T917 connects the process shutdown handler to the transfer queue. Closing a browser keeps jobs alive. Ending the session stops new work and preserves any transfer already committed.
   - T1190 measures session shutdown with a real copy, waiting jobs and file dialogs open. Kit gives its closing callback 200 ms. The system gives a program five seconds to stop (T878).
   - T1280 checks when the desktop can see a second copy after the first finishes. Compare the time to appear in the sign-out list with the time Files can respond to Quit.
   - In T1192 measure what keeps Files busy when 100,000 transfers enter the queue. Try letting the session respond during preparation. Only a complete, still valid group can start.
   - T1196 lets Files stop preparing a large copy or move before it starts. Check the initial selection in steps, retain the original destination and keep partial groups out of the transfer windows.
   - In T1201 measure why the progress view still delayed one shutdown to 229 ms. Compare the cost of reading and grouping the same transfers in one window and several.
   - **Large icons, list and columns (T775, D514).** Review all three in one Files window. Keep the existing list and fit large icons to an ordered grid that reflows on resize (Kit T777). No free placement. In T776 try browsing a folder hierarchy in adjacent columns. Use one navigation history, selection and folder cache across the views. T789 connects shared live folders and history independently of the design. Keep view preferences (T786) and sorting (T637) separate from restoring an open window.
   - In T775 show the selected folder in the window title and remove repeated column headings. In T1126 try Kit’s new file and folder drawings (T1128) in List, Columns and Large Icons. See the [comparison of seven file managers](files-comparison.md) in T1125.
   - Keep the first rows available while details load. In T1130, with 12,000 generated items on a warm Mac filesystem, the controller had names ready in 52 ms and the full date order in 132 ms. Waiting to show names until the sort finished took 128 ms in a separate trial. Read date and size together on demand and refresh changed files even when the folder timestamp stays the same. Leave persistence to T637 and T786.
   - In T1391 connect size and modification time to the current folder entry on demand. Check two readers and a replacement with the same name. The first names must stay available.
   - T1399 compares first visits, visible details and a full sort in a folder with 12,000 entries. Measure what is left running after a scroll or a change of folder.
   - T1400 bounds the number of active reads when scrolling replaces all visible rows before a slow folder answers. Check that the final rows still receive their details.
   - T1403 tries one shared reading of all sizes and dates in short rounds. Let visible rows through while another browser needs the entire listing.
   - Try the extra sort choices in a separate List design (T1133). Show the difference between an empty file and an unknown size. Keep the same item selected as the order changes.
   - **Standard folders (T658, Kit T660 and T689, [D407](../decisions/D407-the-standard-folders-of-a-person.md)).** Follow the account’s configured Documents, Downloads and Projects. Translate the display labels. In T716 share the live destinations and preload hints with Open and Save. Leave folders in existing accounts intact (OS T493).
   - **Open and Save dialogs (T659, Kit T664, [D508](../decisions/D508-files-quick-look-and-dialogs.md)).** The owner chose to ship both dialogs and Quick Look with Files (T651). [Run the dialogs in Files](../decisions/D509-file-dialogs-in-the-files-process.md) and measure responsiveness under load (T666). [Route requests through the shared desktop portal service](../decisions/D521-file-dialog-portal.md) so a caller receives an error if Files stops responding (T692). Coordinate with Kit (T340, T625) and OS (T341). Keep the current Quick Look round in T650.
   - In the first desktop trial (T935, T936), support Open for one or several documents and Save for a single name. Keep folder selection in the internal trial until the owner settles folder access. Saving several names waits too.
   - T1235 binds each desktop chooser to its own first frame. Check the current gesture before Open, Save or Replace with Kit T949. Keep Cancel and Escape available immediately.
   - T1333 compares the earlier dialog checks with Kit’s current order of focus and presentation events. Reuse a request ID after closing the first window.
   - T948 tracks whether the person has each dialog on screen and guards confirmation after showing it or returning focus. While Files checks a slow choice, keep Cancel available and tell the portal that the person still has the dialog. Check the full Save destination in T659 and the window events with Kit T949.
   - In T954 use the suggestions tried in T952 to start Open and Save in a folder inside Home. Keep the whole destination available for the dialog. Preserve edits when a hint arrives late and check conflicts even among files hidden by a filter.
   - In T940 check the file types an app requests. Ask Kit for a way to match names in batches (T942). Keep the current folder and Save name when the person changes filters. A filter helps narrow the list and grants no access.
   - In T943 make file links visible but disabled in Open and Save. Walking through a folder link should show its real destination. Until then the chooser accepts neither kind of link. Kit T976 covers identifying navigable links among visible rows and checking the actual destination again before entering.
   - In T1072 fix the wrong Save destination seen in the T943 trial. Enter a selected folder before offering to save there. Keep the draft and clear the folder selection when the person returns to the name field.
   - In T1073 rehearse receiving requests before Files draws its first window, including a caller that leaves during startup. Keep the desktop route disabled until Files can present and dismiss each dialog.
   - In T1075 compare the full destination shown in Save with the folder and name sent to the caller. Include two folders whose names look alike when the dialog opens without a parent listing.
   - In T1077 follow Quick Look through the active Open and Save requests. Previewing a different file must preserve the draft, and a filter that hides a file must never bypass Replace.
   - T1078 shares the filtered rows between the chooser and Quick Look. A picture excluded by the filter must disappear. A filter change alone must leave the retry for a changed thumbnail available.
   - In T1095 compare pictures from a multiple selection in Attach. Check that inspecting a picture can leave the chosen attachments and their order intact.
   - In T1098 give Quick Look its own temporary choice among the selected attachments. Keep the chooser’s full selection through a preview and ignore a late picture from an earlier folder or request.
   - In T1079 show the full Save destination while the person compares pictures. Review the name and the destination together in T659, including a folder name that resembles an escaped byte.
   - In T1081 make Select All in a multiple-file request choose the files in view, in their displayed order. Folders remain available for navigation. Never shorten a selection to fit the desktop limit.
   - In T1083 let Attach explain when the selection exceeds 1,000 files. Share the check with confirmation. If filtering alone brings the count within the limit without checking the files, tell the person to select them again.
   - In T1085 try creating a folder from Save with the existing New Folder operation. Keep the draft and check the eventual destination even if the person navigates elsewhere during creation.
   - T1085 found that creating a folder leaves a second Save dialog unable to confirm its unchanged draft. In T1087 allow the person to review the current destination again without retyping. Keep that review separate from Save and Replace.
   - In T1088 select a new folder in Save and wait for the person to open it. T1085 showed that automatically entering by name can lead to a different folder. Preserve the draft and the current search.
   - In T1090 check whether a failed first read of the Save destination leaves the draft stuck. Let the person retry the check without retyping. Keep Save and Replace separate.
   - In T1092 try a new file taking the Save name just before Kit checks it. If Kit reports a change before Files sees it, show the current destination again and require a fresh decision.
   - In T946 retain Kit’s identity for each selected item. T941 measured the cost of reading the whole listing. Keep the owner’s choice about a replacement in T929.
   - T960 found that one check of the settled Save name took about 0.3 ms. T963 keeps the original folder and file observation through Replace. Check a new name against the full listing and require that it is still free.
   - T966 rehearsed Open and Save with Kit’s T935 request types. Release an abandoned choice, but keep the winning choice through delivery. In T1005 recheck the handoff after Kit corrected the cancellation sent on success.
   - **Images in Quick Look, Files and Preview (OS T675, Kit T681 and T690).** In T706 connect the shared Files reader to Kit’s real file operation. Open a listed regular file read-only under its parent directory. Give the decoder the open file, the requested page and a target size in display pixels. Cancel on a selection change. Measure the first picture at 1040 × 650 pixels while thumbnails are loading. Check how the packaged Preview app can reach the helper.
   - **Independent Open and Save requests (T707).** Share the folder cache while keeping navigation, selection and Save names private to each request. In T720 use the browser’s navigation rules in each dialog with separate Back and Forward histories. In T735 keep dialogs usable with no browser open and resolve outstanding requests when Files shuts down. In T845 cancel a request even before Files shows its window. Release requests when the shared portal service stops. Keep a new service’s requests independent of delayed replies. A caller leaving must end only its own request. T725 found two views ordering the same rows twice. T729 avoided 64 of 96 sorts in a controller trial. In T730 reuse one unfiltered order per unchanged listing and measure the result on Linux.
   - **Image thumbnails (T524).** After the basic listing, generate thumbnails for visible images without delaying the first rows. In T711 connect the queue shared by all windows to the file reader and Kit’s picture request. Keep a picture that Quick Look is showing when the row scrolls away.
   - In T950 check that a failed query after a saved change cannot make a pending rename override a newer selection. Use Kit T514 and verify that other readers still hear about the change.
   - In T1205 keep Close and the next launch working when Files cannot remove a browser’s saved state. Existing transfers and dialogs still belong to the session.
   - In T1206 check whether a person can open Home to free space if the first window cannot be saved. Compare a new window with a restored one and try again after space becomes available.
   - T1207 asks what to offer if Files can read a folder but cannot save a new window. T1208 tries a temporary window in isolation and checks that stored windows and running transfers stay independent.
   - T891 opens the window database in the app’s own data folder (D513). Keep the existing state for the shipped ID and check a separate installation under a trial ID (Kit T883).
   - T1238 checks those two launches through the system launcher and then from the installed packages. Both should open the same Home while keeping their windows separate.
   - T1311 checks which parts of the installed comparison can run in an isolated arm64 VM. OS T1240 builds both images but runs the comparison only on x86_64.
   - T903 follows a selection from the Linux Files entry point into that database. Measure the cost of checking item identity through Kit T794, including large selections. Keep ordinary launches fresh until the desktop supplies a window key (T423, T426).
   - In T1113 review how Kit’s proposed restart and Force Quit behavior (T426, T662) interacts with Files window keys, the background process and unfinished work.
   - T1229 checks when Files names the initial window. Kit’s revised restore proposal reads its identity from the first frame. T1214 can supply it on a later frame.
   - In T1232 bring two named browsers back in one render with generated folders. Keep their selection and size independent and leave unrequested rows alone. Coordinate the launch change with Kit T426 step 2.
   - T1322 gives a visible Files window its ID on the first frame, as the accepted T426 design requires. A rejected folder must not create a saved window.
   - T1367 checks those IDs against Kit’s second step. Keep Preview at the document’s own size (D522). A new picture, chooser, Quick Look or transfer window opens without restoring the previous one’s size.
   - Keep thumbnails across sign-outs in the app’s cache, excluded from history and backups (T682, D513). Use memory alone for real images until OS T756 and Kit T757 establish the excluded location. T759 verified that the window database can reopen without a usable cache. In T758, reusing 60 generated thumbnails helped at 5 ms of simulated decoding per image and cost time at zero delay. Ask Kit for checked pixels from one decode (T768) and measure real images before choosing the format or budget.
   - T934 measured first and repeat visits with the image helper. A large grid thumbnail used 36 times the pixels of a list thumbnail. In T938 measure what survives a return to the list after scrolling in the grid, then take the budget and sharing options to the owner.
   - Resolve thumbnail retention in T939 before enabling disk writes. Keep checking the original on every reuse, even if the thumbnail outlives it.
   - T1336 compares the image and trial launchers with separate cache folders in generated accounts. Check that losing the cache leaves the app data alone.
   - **Create and rename (T634, T635).** Try renaming in the selected row with Kit T754. Compare extension display on sample files while keeping the full name in the editor. Keep folder creation and renaming inside Home. Never replace an existing entry. In T715 save the new selection in the requesting window unless the person has moved on. Show the owner the interaction before connecting it to real files.
   - Keep the approved keyboard behavior after a rename changes the order. In T634 try confirmation before changing the extension, including when the old extension was hidden (D527).
   - In T1143 check what happens if another file takes the original name while a rename awaits confirmation. Keep the request tied to the item the person chose.
   - T1144 uses the same identity checks as a local move for a delayed rename. Refuse a changed selection before the write. Keep a completed rename final even if the new entry cannot be confirmed.
   - T1177 carries the original location through the New Folder prompt. Check that a late name cannot create a folder in a different window visit, even after going back to the same path.
   - T1187 checks the new directory against the open handle from Kit T1164. On Btrfs and ext4, T1182 saw New Folder select a different directory that had taken its name.
   - **Apps in Files (T771).** Moving a removable app to Trash must offer a choice of app only or app and data (T770). In T836 use the T818 trial to keep that choice tied to the installation the person confirmed. A reinstall cancels the choice even if the name and publisher stay the same. Try an Apps location with localized names and icons. Double-clicking an installed app would start it. Try dimming removed apps with retained data below the installed ones (Kit T772). Review the entry point, access to data, removal choices and resetting a built-in app. Coordinate the installed list and launching with Kit, and storage and removal with OS T756 and T770. Keep outside requests limited to Home.
   - Show the confirmation warning in T771 and keep app data read-only by default (T778, D525). Resolve the administrator setting’s scope in T1115 with Settings and OS. Keep the read-only view independent of that answer.
   - T1258 binds the removal choice to every installed branch. If one changes before Files gets the answer, ask again. Keep erasure off until OS T770.
   - In T1263 match the selected desktop app to the account inventory before asking about removal. Check that an outdated answer or a second app with the same name cannot open the question.
   - T1265 retires a removal question as soon as the selected app disappears, even if it returns before the next render. Ignore replies from the previous selection.
   - T1329 distinguishes a selection on the list still in view from a delayed callback after the next list is drawn. Keep the newer question open in the second case.
   - T1299 follows Remove App Only from the Files confirmation through the job result. Check a reinstall before the job runs, a second window and a lost reply without removing a real app.
   - T1301 retires other windows’ old confirmations once one window submits a choice. Wait for the outcome and a fresh inventory for that app. Keep other apps independent.
   - T1302 connects that session to a test recipient using Kit’s job and inventory calls. An answer can arrive after the job ends. Check the exact job, report a lost reply as unknown and never send Remove for an erase choice.
   - T1345 checks an outstanding removal question when the browser closes. Retire actions that have yet to begin and keep following any job already sent from that window.
   - T1365 follows a refused removal while the Store is still updating that app. Check what remains actionable after the installation changes, including another branch or window.
   - T1368 retires an older removal question when another browser reads a different set of installations. A delayed reply must not revive that question or dismiss a current one.
   - In T1152 check which app data Files can list after confirmation, including saved data kept after removing the program. Compare the current inventory with the folders the platform provides.
   - In T1327 compare the desktop list with the installed and retained records planned in T770. Check which actions still belong to the selected app after a removal or reinstall from another window.
   - T1154 checks what happens if the app is reinstalled during a copy from its saved data. Find when a change can still stop a copy without touching a file that is already visible.
   - T1155 asks whether removing or reinstalling an app should interrupt a recovery copy that has already started (Q531). Coordinate any change to the copy operation with Kit and OS.
   - In T1060 check which installation a removal would affect when two versions share saved data. Compare what the desktop shows with what the app service can verify before offering either choice.
   - In T1239 check both removal choices when the system app list becomes incomplete after confirmation. Keep the decision tied to a known account installation through delivery (Kit T1159, OS T770).
   - T965 found that the shared desktop list (Kit T869) can show system apps before the others arrive. Use it for starting an app in T968 (Kit T773). Keep the selected app through name changes. Check the current installation separately before offering removal.
   - **Move between folders (T727, Kit T726).** Move one entry within Home without overwriting. Refresh the source and destination even if a watcher has yet to report the change.
   - **Trash and restore (T721).** Keep discarded files and their original locations private from sandboxed apps with general Home access (T723, D516). Start with Home. OS T783 follows up the T724 trial. T819 connects Files to Kit’s reversible move (T784) so Undo and Put Back refer to the exact discarded item.
   - In T1200 adapt both moves to the private mount in T783. Check which saved file identities survive account migration. Leave every name in Home available to the person, including `trash`.
   - T1222 follows OS T783 to the private mount under /home. Check both Trash directories before use, including on a session where Trash is unavailable.
   - In T1339 connect one selected Home item to the reversible move. Drop a stale request while opening Trash. Keep Undo with the exact move even when the folder refreshes.
   - In T1353 try Trash and a copy or move of the same file in two browsers. Follow the contents and Undo through a replacement at the old name and a window closing.
   - T1355 checks the item that arrived under the name Kit chose in Trash. Offer Undo only when it matches the selected item. Keep a completed move final if verification fails.
   - T1356 checks how to prevent two browsers from moving the same item at once without holding up copies or unrelated entries. Kit T1357 covers the guarantees when another program changes the file.
   - T1361 checks the item in Home after Put Back. Retire the consumed Undo even if the item cannot be confirmed. T1362 reserves the parent and exact source name while a browser moves, discards or renames the entry.
   - T1405 follows the contents and Undo if the other browser moves the containing folder instead of the same item.
   - Keep thumbnails in Files’ own storage ([D507](../decisions/D507-files-thumbnail-storage.md), T636). Compare how file managers handle local changes and explicit defaults (T637). Take the options back to the owner before changing how sort order is saved. Kit owns atomic rename (T641, [D505](../decisions/D505-rename-without-overwriting.md)). The preview and local creation can proceed independently. T639 covers initial text selection for editing a name. T887 keeps the reason for a rejected name beside the editor.
   - T485 traced the launch path with no open window. In T552 keep the Files cache alive across the last close using Kit T486 ([D225](../decisions/D225-an-app-may-outlive-its-last-window.md)). Change a watched folder while the window is closed and measure to the first presented frame with the correct rows. Check a real second launch when Kit adds activation.
   - T557 follows activation with a desktop request to open a folder in Home. Kit T579 covers launches during shutdown and T558 adds file type declarations and requests through the session bus. Check cold and running launches. Keep the existing view intact on unsupported requests. Visibility outside Home remains open (Q31).
   - With Kit T663, accept a folder whose name is not UTF-8 (T1019). Use the same path checks as the folder hint in T954. Keep its exact bytes distinct from a similar-looking label through launch, navigation and restore.
   - T589 found that the first visible frame lacked rows in 35 of 36 cold starts. After Kit’s first-content change (T590), the first frame showed the right rows on all 24 cold starts and all 24 reopens after a rename (T703). This covered Home and a named folder on headless arm64 Linux with software rendering. Check launch time in the image (OS T704) and presentation on a physical display separately.
   - **Large folders (T717, T728).** The first frame showed the expected names on all 72 opens, changes and reopens. On the shared host, 12,000 entries added a median 241 ms over two entries on cold open in 12 paired trials. A separate measurement found 23 passes preparing table records in eight cold starts. Kit T734 traces the time from the first pass to presentation and checks why rows were prepared again.
   - T594 settled feedback for folders outside Home ([D504](../decisions/D504-files-refused-folder-requests.md)). Have Kit return a refusal to the caller (T630), declare the scope in Files (T632) and check the installed result with OS (T631). Keep the existing view intact.
   - T1326 checks whether callers still receive the refusal when Kit T1315 changes the desktop entry. Compare direct requests with a launcher that returns immediately.
   - T1370 repeats the caller and Files checks for the joint launcher build. Compare what a waiting caller hears with the folder the browser actually opens.
   - **Choosing an app to open a file ([D506](../decisions/D506-choosing-default-apps.md)).** Connect Files (T644) and Settings (T645) to Kit’s chooser (T625). In T713 open the selected document once, preserve its exact name and avoid sending a second request when delivery is uncertain. Keep one-time opening separate from changing a default. Support invitations to a particular setting (T646).
   - Carry [D413](../decisions/D413-nothing-runs-outside-the-sandbox-but-our-own.md) into Files (T644) and the Store (T508). Explain why a downloaded program cannot start. OS tracks enforcement in T276.
   - In T998 let Settings follow an invitation to Default Apps or to one known choice on that page. Opening an invitation never sets a preference. Keep first launch and later requests consistent. Kit T999 covers reading the choices for a file or link type without a document.
   - T1004 filters the choices from one read by extension, local name or file type. Keep a missing saved app visible and keep the selected type when the list refreshes.
   - T1006 keeps an invited file type available even if it has no installed viewer and is absent from the list. Follow the current choice when the list changes. A late invitation must leave a newer selection alone.
   - T1009 rehearses a slow or unavailable list with Kit’s public readers. Keep the invitation through a retry. A failed read cannot tell us which apps are installed.
   - T1012 connects the Settings controller to the two public Kit readers in T999. Share a pending list read and withhold old results until the current list is available.
   - In T1043 save the app the person explicitly chose in Settings through Kit T625. Refresh the choices when the write ends. Keep a late reply from replacing a newer selection and never repeat an uncertain write automatically.
   - T1044 tries Set Default and Open in Files with the same proposed writer. Track the result of saving separately from the result of launching the viewer. Keep Open Once free of preference writes.
   - In T1050 accept the chosen viewer and an explicit preference in the same Files controller action. A separate call from the view saved twice on a double press in T1044. Start Open first and keep each answer independent.
   - Kit T1051 checks whether Settings and Files can both save a choice at the same time. A fresh lookup should find both changes when the two apps choose viewers for different file types. Keep the report of changes to other defaults and refresh the list without undoing them.
   - T921 opens a selection of documents in one call to Kit T850. Keep the order and each file’s result. If a viewer takes only part of the selection, never resend a document automatically.
   - T1002 checks opening one row as the selection changes. Keep the invoked file until the controller can open that exact row once. Drop an unsubmitted request if the file, folder or selection changes. Once sent, follow T925. Kit T1001 covers the shared Table action during rename.
   - T1054 combines T1002 and T1050. Invoking a different row while the first viewer starts or its default is being saved must open the new row once. Keep each answer with its own file.
   - T925 keeps an explicit Open request alive while the viewer starts, even when the person browses elsewhere. Discard outdated chooser results and keep explicit cancellation available.
   - T929 asks what to do when a document is replaced before the receiving app gets access. Coordinate the answer with Kit T625 and OS T844 for Files and the Open dialog.
   - **Reopening from the first screen (T412).** T495 checks the Files database, two windows opening in reverse order and the difference between closing a window and quitting. T737 found that a replacement with the same name inherited the selection. T785 must restore only the same item at the same location (T739, D517). Compare large selections against T740. Kit T794 covers checking identity. [Spec 10](10-reactive-data.md#reopening-with-work-intact) covers app restoration (T413), placement (T414), drafts across upgrades (T415) and deriving onboarding from saved answers (T425). Kit tracks window identity (T423), restoring apps after a restart (T426) and seamless app updates (T112).
   - T1049 reproduced the selection of a replacement on Back and Forward. Files then remembered it for the next launch. T1052 asks whether the rule for reopening a window should also cover history.
3. **Run it on the development image.** Use the framework shipped in the image (D203). T559 checks the offline build and lists the runtime requirements in the Files folder for Kit T299 and OS T519. T562 uses Kit T561 to keep the approved size and title bar on desktop and service launches. Verify the app from a clean install, including what happens after closing and reopening it.
4. **Preview after Quick Look (T103, T643, [D510](../decisions/D510-preview-starts-with-viewing.md)).** Start with viewing images and PDFs. In T710 load the current document and page through the shared Kit decoder and discard superseded results. Use the wider title gap in Kit’s shared toolbar (T667). In T849 connect the reviewed viewer to the read-only document reader and check image scale, page changes and failed opens. Open a new image at its own size, allowing for the window minimum and display bounds. Coordinate initial sizing and restored windows with Kit (T668). At 100% use one point per image pixel. T685 asks where to open another document and how to size a PDF (Q512). Check default opening on both architectures. Editing comes up for a decision later.
   - **Document access (T738).** Connect the viewer to the file it was given. Verify how the Kit reader handles a change of page or a document replaced under the same name. Keep access to the selected document separate from browsing its folder. In T765 use the shared T681 picture reader and handle a shortage of picture memory separately from a damaged document. Check cancellation across page changes and the response where the helper is unavailable.
5. **Prove separate delivery for a packaged app.** Use the stock Freedesktop Platform we publish, plus one shared framework extension ([D402](../decisions/D402-first-party-apps-shared-framework-own-platform.md)). Test with a local signed repository in Flatpak’s native format ([D406](../decisions/D406-app-source-native-format-keys-in-the-image.md)). For core packages the store installs newer copies into the account. At sign-in keep the image copy when it is at least as new ([D403](../decisions/D403-older-account-copy-deleted-at-sign-in.md), T515). Files and Settings ship directly in the image ([D203](../decisions/D203-how-our-apps-are-built-and-delivered.md)).
   - T910 opens one image in a real Preview window using Kit T668. Check the first frame at both display scales and keep a window that is already visible stable when the picture arrives late.
   - T1120 connects Preview to Kit’s shared zoom and pan controls (T1118). Keep the approved T643 layout. Show animated zoom commands, a pinch starting in Fit and a two-finger pan to every edge in the next design round.
   - **Preview delivery trial (T103, T702, OS T245 and T701, Kit T656 and T661).** Keep `com.rougeos.Preview` for distribution. For an account-installed test build on each architecture, use a separate ID outside the reserved namespace (OS T527, Kit T883). Check the desktop entry, bus name and private folders under the trial ID.
   - Kit T920 writes the read-only declaration into the desktop entry for both IDs. In T1014 repeat the package check with an entry point that receives an image and starts the T910 viewer. Check generated files separately from an installed launch.
   - Kit T1016 read pixels in a disposable Flatpak on both processors. T1026 checked the generated viewer with a controlled launcher. In T1029 repeat closing a document with Kit’s revised cancellation method. OS T1017 covers the confined helper in the shared extension. Verify the installed grant separately in T844.
   - Declare [read-only opening](../decisions/D239-a-file-given-to-an-app.md) from the first package (T625, T844). Test Files and the Open dialog with fresh grants. Verify that Preview can read the selected file, cannot change it and cannot see an unselected sibling. Open a second document while Preview runs. Check images first. PDFs need additional tools in the shared extension.
6. **Try native Settings rows from an independently updated test Flatpak (T398, Q208).** The owner selected this [experiment](18-settings.md). T488 examines React across processes. In T489 test a React provider and a host with one switch and a status row, then try an update. T491 checks private pipes and test packaging independently of the UI. OS T494 checked the channel with a shell provider on the x86_64 image. T399 to T401 cover the page, service boundaries and precedents. T403 covers running a Flatpak process inside that flow.
7. **Propose the shared data design (Q209)** before starting a second app that needs libraries and adapters. The [first proposal](19-adapters.md) covers Mail and the Apple and Google packages (T405, D500). Shared protocol adapters ship as signed Flatpaks with an offline copy in the image ([D503](../decisions/D503-offline-protocol-adapters.md)). Trace how a configured account selects protocol adapters (T406) and how a local edit reaches one without delaying [reactive queries](10-reactive-data.md) (T407). Check that the same lifecycle works for other apps, including cloud storage in Files and separate Photos libraries (T408). Allow future first-party services to reuse the signed-in system account (T409).
8. **Terminal belongs with the developer experience (T458).** The system terminal is exclusive to development images. The [candidate review](../decisions/D502-terminal-and-development-images.md) keeps the emulator and multiplexing choices open (T459, Q150).
   - Coordinate a possible shortcut to a new terminal with Kit (T507, T742). Keep the selected development environment visible and never fall back to a host shell.
9. **Agent manager (T746–T748).** Start with usage reporting from the reference app. Check the supported account boundaries before proposing automatic switching. Agree with Kit and OS which system actions to expose through MCP. Background tasks can follow launch.
10. **Bootable USB tool (T745).** Coordinate image selection and verification with OS before designing the Kit app. This can follow launch.

## Weekly reviews

Alongside delivery, measure how long Files takes to show a folder and how much of a build is spent waiting (T717). Review the organization of Files and Preview as the shared features take shape (T718). Rank follow-ups by their impact on the running apps and the work they unblock.

## Data and implementation language

Use JavaScript and TSX when they shorten iteration. Most apps will derive the UI from live SQLite queries in controllers. T391 and T392 cover [what Kit supports and a proposal for migrations](10-reactive-data.md). Kit is following up on dependency tracking (T393), transaction failures (T394) and the first render after a click (T396).

For the first app that persists user data, demonstrate an upgrade from an earlier schema and a clean refusal of newer data. Keep the history usable if an app later moves to Rust. Files and the store are candidates. Neither rewrite has a start date. Take repeated needs to Kit with the app tables and examples that justify them.

## Starting points from T387

These are candidate first versions. Quick Look in Files comes before the standalone Preview app. The [app list](17-first-party-apps.md) holds the full requirements and platform commitments. The Files and Messages [prototypes](../kit/apps/prototypes/) use sample data. The [Tasks app](../kit/apps/tasks/) already watches a real folder and reconciles missed events.

**Parallel work alongside Files and Quick Look (T118, 2026-12-23).** The owner chose app installation and management as the priority and asked to start all five apps together.

- App Store (T508) needs to work for thousands of apps in the first release. Design for discovery, categories, search and an app’s own page. Keep the app’s purpose and publisher easy to recognize and explain permissions in context. Try the installed list, app details, current access and catalog refresh from OS T807. Kit T817 covers reading service replies and progress for the Store and Settings. T851 puts Install on the app page, keeps data on removal and shows when a new version will run at the next start ([D410](../decisions/D410-the-store-installs-without-a-system-question.md)). T782 compares requests with the access the system would grant.
  - In T885, match each access report to the app ID, source and commit. Show the offered build and installed copy separately. Distinguish missing information from a refused request or a partial grant.
  - T1197 checks how the Store and Settings can distinguish the two style files shared by the image (OS T1188) from an app’s own requests. Keep every grant and refusal in the full report.
  - T1220 prepares the list of grants to show for an offered or installed app. Omit only the two default style grants from that list. An app’s explicit request for the same file stays visible.
  - In T913, read the installed apps and their sources together. Keep the selected source through a refresh and request access details only for the open app page. Make it clear when a service failure leaves only an older answer.
  - T928 follows a catalog refresh that the person requests. Keep progress with its source, then check the local inventory again. A disconnected Store cannot tell whether the server stopped.
  - In T1233 check whether pressing a Reload action left over from an earlier page can fetch details for a different app. A catalog refresh should end with local reads until the person chooses another page or requests the details again.
  - T931 checks installed apps and access on the development image. Exercise the Store controller with local reads only and compare it with the answers from OS T807.
  - T1156 found that omitting unreadable system apps could make an uncertain update look available. OS T1158 and Kit T1159 cover incomplete readings. OS T1142 covers the lab check.
  - T1162 follows an incomplete list through the Store. Keep known account apps and matching access details. Check that an app missing from the answer stays unconfirmed and that the Store offers no uncertain update or installation.
  - In T1252 check how an incomplete system list affects the Install and Update actions from T851. Include a later Retry when the first request may have reached the service.
  - With Kit T1254 and OS T516, use the installation IDs of every branch and follow jobs across a disconnect. T851 and T852 need the same job snapshots and saved update setting. Removing the program keeps app data. Files’ separate choice to erase data still needs OS T770.
  - In T1255 recover the Settings switch for automatic updates from a new Watch after a lost reply. In T1256 follow a background download that restarts and an Update All that leaves some apps unchanged or failed.
  - In T1332 check Update All across Store windows. Count requests when the reply is lost or a background update is already running. Keep failures for individual apps visible.
  - T1337 follows a single Update All request across readers. T1338 asks whether to offer a way to take over an automatic update that has already started.
  - T1340 addresses the two Update requests from separate Store windows in T1332. Keep one pending action for an app while each window follows its own selection. Other apps can still proceed.
  - T1341 checks recovery if the jobs list stays empty after a lost reply. Compare the controlled timing with OS job retention and a fresh read before changing the Store.
  - T1344 recovers the app and group actions when the first update the window sees is a finished job. A lost reply still leaves the result unknown.
  - T1261 connects Store to the shared job list. Follow one stream across Store pages, keep each visible failure with its app, and take progress directly from the latest reading.
  - T1264 starts one installation for the offer on the current Store page. A changed build needs a new press. After a lost reply read the jobs and local inventory before offering Retry.
  - In T1268 follow Cancel from that installation to its exact job. If installing has already started, keep showing the actual outcome.
  - T1271 removes the account copy through the Store, keeping app data. If the set of installed versions has changed, read the inventory and ask again.
  - T1273 updates the selected app across its installed branches. Check whether a running version will change at the next launch.
  - T1372 follows the installed and running versions while the last old copy quits and a new one starts. Check whether the Store still tells the person to restart.
  - In T1375 recheck the installed version when someone returns to a page that last reported a pending restart. Use local information and preserve the job’s original result.
  - T1382 measures the local catalog and icon reads that accompany an inventory change. Compare routine visits with restart, job completion and replacement of the source.
  - T1385 compares preparing each listing for search once with preparing earlier sources again as later ones arrive. Keep each inventory reading and locale separate.
  - T1387 withdraws an older page description and picture when the current offer says there is no listing. A sparse entry can still have a picture.
  - In T1274 prepare a read-only check of the Store and Settings on an image with T516. Compare their first readings and later changes. Keep T931 available for the earlier image.
  - T1330 takes the read-only Store and Settings comparison to the image with the new service. Check the installed list and update setting without starting a job.
  - In T1349 run one install, update and removal through the Store controller and Kit client against the image test’s local app. Rehearse with recorded replies before the disposable test in OS T1335.
  - In T1352 repeat the same sequence and read-only checks with the shared Store actions in T1344. Verify that a second observer sees the jobs without repeating a write.
  - T1279 reads the automatic update setting from the Store’s existing subscription. The Updates page needs to know when Settings changes the switch even if every job stays the same.
  - T1366 checks both apps while Settings closes and reopens during a change. Follow one more press and a delayed reply through the confirmed setting and the Store’s live reading.
  - T1281 checks the open Store page after an automatic update or a removal requested elsewhere. A job can finish while the person is reading the old permissions.
  - T1286 refreshes the affected page from local records. After a disconnect the service can return the same jobs even though the installed version has changed.
  - T1310 checks whether someone can cancel while a runtime lookup stalls, including after changing pages. A failure can concern a different source from the one supplying the app.
  - In T1316 reopen Store while a job is running or after its result has disappeared. Check the first inventory and job readings in either order. Never infer a right to cancel from a matching name.
  - T1318 retires a stale Install offer when the first job reading was lost and the job is gone by the time Store reconnects. Recheck local state if installation wins a race with the press.
  - T889 measures offline browsing and search from each source’s AppStream catalog. Keep the selected source and app together through a refresh. Ask for build details when the person opens the app page.
  - T979 checks that the description and pictures on an open page belong to the branch the service now offers, even when a refresh replaces the catalog at the same location.
  - T987 keeps the other branches available for an exact lookup on the app page while showing one search result per source and app. Retire the old listings when the inventory changes.
  - T989 tries a streaming reader for the local AppStream files. Measure the first usable results and memory, and check how the reader releases work after a catalog change. Keep caching between launches separate.
  - In T995 search current listings by app, publisher, category and purpose. A refresh must retire results for a replaced source, even when its name and timestamp are unchanged.
  - T989 discarded obsolete results after the reader finished. T993 checks stopping that work early while keeping the results for other sources available. Kit T992 covers how the Store could ship the reader.
  - T1000 compares the same reader as WebAssembly in a worker with the native trial. Check the two catalogs, memory limit and cancellation before choosing how to ship it.
  - T1003 asks where the catalog reader should run (Q527). Keep the local catalog search independent of delivery until the package format and compiler input are settled.
  - T892 covers keeping a search index between launches. T893 covers which servers may receive requests for screenshots. Continue with local artwork while those questions are open.
  - T1023 found that different branches can claim the same local icon. In T1028 match the declared 64 and 128 pixel names to the exact bundle. Leave a contested size unavailable. Check the published files separately with OS T669 and T807.
  - T1033 measures how long it takes to decode a page of local icons. Change the search and replace a source while pictures are loading. Release obsolete pictures and keep them off the new results.
  - In T1036 load only the icons in view. Two readers finished 24 icons sooner than one in T1033, though the first icon could take longer. Keep that limit while a previous search winds down. Check access and timing in the installed Store separately.
  - T1063 checks what happens when the app service replaces the local catalog folder before the Store hears about the change. Keep a listing and its icon from the same version of the catalog.
  - T1065 connects the Store inventory to search. Publish each complete source as soon as it is available. A failed source must leave the others usable. Keep the reader replaceable until T1003 is settled.
  - In T1099 follow a search result as another catalog arrives or the first one changes. Keep the app page, its icon and the offered version tied to the chosen source.
  - In T1101 measure how long search takes to become usable as each catalog arrives. Check how much work repeats for earlier sources.
  - T1104 measured a stable merge as catalogs arrive. In T1106 sort only the new listings and merge them in the current read. Preserve search order and the selected listing, including ties.
- Task Manager (T506) starts with running apps and their resource use. [Ship with the desktop](../decisions/D523-task-manager-delivery.md) (T787). In T880 read this account’s app usage through Kit T788. Join it to the names from T613 by desktop ID. Keep unknown readings distinct from zero across restarts. In the image (T853), compare a known app with its session counters and verify its row disappears on exit. Review actions separately.
  - Prepare the comparison in T961. Sample each app over the same interval as the session counters. Compare two units of one app and distinguish a restart from an idle interval.
  - T1249 checks whether a second app appearing during the first interval can narrow the time of a CPU reading. Test the comparison without changing the reader or assuming every poll reaches the window.
  - In T506 remove the sample footer. Try Quit and Force Quit on a selected sample app, with a warning before discarding work. Keep the live reader read-only until the desktop action and its scope are settled.
  - T1148 asks which copies a person can quit when several are counted in one row (Q503). Kit T1151 tracks how Task Manager can use the desktop’s Quit and Force Quit actions (T662). Leave any copy started after the selection alone.
  - T1369 compares the aggregate reading with Kit’s new list of starts and exits. Check when the two disagree during a restart, without giving the live reader any action.
  - Kit T1371 aligns the unit names in the usage totals and launch records. A generated 25 MiB scope was absent from a total even though Kit recognized its launch.
- Notes (T496) starts with editing in a local library, synchronous updates and reopening after restart. Kit T791 covers a resizable editor and caret restoration. T923 measures the time from a keystroke to a consistent list and editor as the library grows.
  - T924 tried reading only the summaries the list needs. Kit T926 covers scrolling and revealing a selected note outside the loaded range. Keep editing and writes from a second controller visible to both readers in one cycle.
  - T969 found that a second reader changing the selection could prevent Retry from saving an edit. In T970 keep the latest draft available as a copy. One recovery must produce only one copy, even if an old action fires again.
  - T974 found a rejected edit can be lost if Close arrives before React renders. Register unfinished work at the failed write in T978. Keep the editor open through the decision and reveal only the draft count to the session.
  - T1202 checks that Notes can retry the latest edit after the library runs out of space. T617 can make space available again while the editor is still open.
  - In T1248 close just one Notes window after a failed edit. Check whether the draft survives if Close arrives before the next render while another window remains open.
  - T1251 checks whether Quit can be accepted while a note is being saved. Compare protecting the edit before a blocked write with registering a draft after the write fails.
  - In T1253 measure the cost of asking Kit to protect each edit on Linux. Include a burst of typing and separate keystrokes.
  - In T1259 protect the edit before saving in the Notes controller. Kit T1257 is reducing the Linux cost of a short save without delaying local Quit protection.
  - T1283 checks what remains after a failed save when the session ends. Test a temporary failure and a change made in another editor. Keep the choice about a separate recovery copy in T977.
  - In T1289 give a rejected edit one last chance to save to the open library at sign-out. Skip changed notes and conflicting drafts. Keep ordinary Quit separate.
  - A forced end can still lose the rejected text. T977 asks whether Notes should try a separate private recovery file after a failed write (Q526).
- Settings storage (T802) shows what uses space by app, file and user, with OS accounting in T803. T813 calculates the account breakdown and ranks apps and files. T831 checks which categories have complete readings and distinguishes an account installation from the copy in the system image. Keep shared runtimes and unmatched usage separate. Coordinate the Storage pane with Kit T372.
  - In T805 the owner chose one Other People total for ordinary accounts and individual totals for administrators ([D526](../decisions/D526-storage-by-account.md)). Check both replies with OS T803.
  - In T1129 check incomplete readings of Other People. Keep an unknown amount distinct from zero, and keep the previous administrator’s detail out of an ordinary account’s answer.
  - T1378 reviews the proposed account figures with OS before implementation. Check what a person can use, what the disk holds and what happens to a previous reading when access changes.
  - Kit T1379 supplies the account reading. T1380 compares the proposal with Settings, including two unowned folders, incomplete totals and a change of role. Keep shared unused space separate from free space.
  - T1384 calculates the disk breakdown and the amount writable now. Check each state of the account list, loss of access and figures that cannot add up. Leave live reporting to Kit T1379.
  - T1386 checks the disk calculation through the live Kit subscription. Withdraw account detail on a change of role or loss of the report, even if the totals stay equal.
  - In T1097 follow the same app through removal, retained data and reinstall. Compare a late program list with current storage readings before labeling data as retained.
  - T1392 checks the disk and app figures from separate readings. Keep a newer app estimate independent of earlier disk totals. Never infer retained data from a partial list.
  - T1395 calculates program estimates, app data and cache from one app reading. A smaller or unavailable disk reading must leave those figures alone.
  - T1404 checks how the app service distinguishes data kept after removal from unmatched directories or an unknown record. Compare what Files can show against what Settings can count.
  - T1243 checks Large Files against sparse files, hard links, clones and snapshots on disk. Find what Settings can say about shared space without promising how much a deletion would free.
  - In T1270 try the measured files in Settings with a separate identifier for each name. Keep logical sizes and shared disk usage separate from the account total.
  - In T1303 measure how much of the Large Files list Settings needs for its first screen. Check what happens when the listing changes before the next page and give OS T803 the results.
  - T1398 measures finding the leading files in a generated folder and checking the exact entry again before revealing it. A changed name or a replacement must not select a different file.
  - T1407 checks nested folders, incomplete readings and cancellation. Offer only measured files with exact names and identifiers from the active account.
  - In T1040 a folder name from Storage opened the wrong folder. Ask OS T803 for the exact entry and Kit T1041 for the result from Files. T1042 tries selecting the measured file when a search would hide it. Check Back and restore, and keep the existing window intact on refusal (D504).
  - T1402 follows a Show in Files press through a change to the list in Settings. A late answer belongs to the original measurement even if the row still looks the same.
- Settings (T498) connects battery and power status to the layout Kit is designing in T372. T793 covers a subscription race when the pane reopens. T852 adds the automatic app updates setting from the OS service. It includes the Store itself.
  - With Kit T1137, show one Automatic brightness switch for display and keyboard where the power service offers it (T601). The service remembers each person’s manual keyboard level. Turning off automatic adjustment leaves the brightness keys and idle dimming working.
  - T1319 connects that switch to the shared Kit hooks. Keep a failed read separate from a saved Off setting, and only offer a change on supported hardware.
  - T1260 connects the Settings controller to Watch and SetUpdates from Kit T1254. Use the confirmed value, including after a lost reply, and share a subscription between Settings windows.
- Onboarding (T497) derives the next question from saved answers and explicit skips. Show the entire first run, starting with Welcome and accessibility. Try the lock screen’s Sand background in gold. Hand off from the system to personal setup at first sign-in (T864, D528). Coordinate computer settings with OS T863.
  - Try restarting the personal setup in T964. Derive what remains after a partial answer, a deliberate skip, going back or a settings change. Use generated accounts and leave the first sign-in boundary open.
  - In T1245 compare the sample picture viewer choice with per-type defaults in Settings. Check what can be offered when a viewer opens only some pictures or setup is interrupted.

Use Mail and Calendar to exercise one account across two apps. Follow with Messages and Photos. The browser, local video, passwords, screen capture and the developer terminal depend on their platform capabilities. Revisit their order as those become available. This is a proposal for the owner, and the board numbers do not set priorities.

| App | First useful result | Dependency or choice |
| --- | --- | --- |
| [Files](16-files-app.md) (T117) | Browse Home (`~/user`), show every entry and follow changes without writing files. | The Linux watcher checks pass on generated data. Measure the first visible rows after closing every window. Cache budget and visibility outside Home remain open (Q206, Q31). |
| Notes (T496) | Edit a note in a local library and reopen it after quitting. | The template keeps titles in memory. Use persistent app storage and plan for multiple libraries. |
| Onboarding (T497) | Resume an interrupted [setup flow](10-reactive-data.md#onboarding-without-a-step-counter) at the first applicable unanswered question, including a partially edited answer. | Follow the [handoff at sign-in](17-first-party-apps.md#first-setup). Reuse Settings values for shared choices. |
| Settings (T498) | Show live battery state with [`power.battery`](../kit/packages/system/README.md) (T570). | Kit’s design and controls (T372, T279) and the helper in the image (T571). Battery history is separate (T379). Account and preference scope is open (Q208). |
| Preview (T103) | Open a local image, then a PDF. Zoom, fit and turn pages. | Share rendering with Quick Look (T102). Viewing only in the first release (D510). |
| Messages (T499) | Send and receive in one real conversation. | Choose a provider and account access. The prototype simulates replies. |
| Mail (T500) | Open an inbox and change a flag while offline. | Account adapters, local transactions and background sync. Additional platforms under D92. |
| Calendar (T501) | Show today's events for one configured source. | Calendar access and time zones. Additional platforms under D92. |
| Photos (T502) | Browse one local library without changing originals. | Folder access, thumbnails and a path to multiple libraries. |
| Browser (T503) | Open a URL and navigate back. | Kit's Chromium web view on Rouge, macOS and Windows (D69). |
| Video player (T504) | Play and pause a local file. | Media decoding, a video surface and audio output. |
| Passwords (T505) | Save and retrieve a login. | Keychain (Q180) and the owner's rules for agent access (Q210). |
| Task Manager (T506) | Show running apps and their CPU and memory use. | Decide which processes to include and what actions to offer (Q503). Coordinate with the desktop’s background activity indicator (D85) and low-memory dialog (D197). |
| Terminal (T507) | When the developer experience is defined, open a shell in the selected development sandbox. | OS session access, Kit support for grid rendering, keyboard input and composition. The system shell is limited to development images. |
| App store (T508) | Search the catalog and inspect permissions. | OS installation and permission interfaces. Store packaging remains open (Q212). |

Also in the queue are screen capture with window shadows (T065, compositor support and Q158) and the ChatGPT and Claude desktop clients (T082, distribution and sandbox questions in Q160). Discuss scrolling capture, extracting text and redaction when T065 starts. Music is open (Q207).

The owner’s T607 answers also extend the first battery reading to a full power panel in Settings (T498) and defer installing websites as apps to a possible later browser discussion (T503).
