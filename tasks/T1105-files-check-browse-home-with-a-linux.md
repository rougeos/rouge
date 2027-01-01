---
id: T1105
title: Files — Check Browse Home with a Linux assistive client
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-23
updated: 2026-12-30T22:29Z
blocked: Waiting for the Files group to land and reach the installed screen reader. Open folders with one and five rows without pressing Tab.
parent: T118
---

## Goal

T1013 and T1001 now limit the read-only browser’s Open action to folders. The regular Home runs do not attach a screen reader. Check what an assistive client actually receives from Files over AT-SPI. Record whether a real reader is available separately from a bus inspection.

Use an isolated Linux desktop, a private session bus and generated Home. Leave the owner’s desktop, VM sessions and settings untouched.

## Done when

- [x] Read the actions and names for files and folders with an assistive client. Confirm a selectable document has no Open, a folder offers it once and a change of kind updates the actions. Keep keyboard and ordinary selection usable.
- [x] Check the spoken or braille output with an actual reader if available. If the environment lacks one, identify the remaining verification and keep it open. Distinguish a fixture, the public bus, the screen reader and the installed image.

## Log

- 2026-12-23T23:20Z started
- 2026-12-23T23:22Z The isolated Linux guest has Weston and gdbus. The standard Kit session requires sway, dbus-daemon, the AT-SPI launcher and input tools, absent here. No Orca or braille reader found. Preparing a portable check for the existing Kit test image and keeping actual screen-reader verification separate.
- 2026-12-23T23:24Z The actual main Files bundle built under both locks, but the older available module refused the new window element before first frame on isolated headless Weston. Branch d04917fda has matching Files and AT-SPI client sources. Prepared the bounded Kit session command and verified its logic against generated replies, including an atomic Linux same-name folder and file exchange. This is not a bus result.
- 2026-12-23T23:25Z Reviewed the generated fixture and assistive client. Started arm64 trial gh-51463101921 on kit/joint-e2 at d04917fda with the matching modules from 51450202634. Files and the AT-SPI client match main. Check by 23:39 UTC if still pending. No full workflow or desktop registration.
- 2026-12-23T23:25Z The joint Kit revision d04917fda runs the unchanged Files and assistive-client sources with the available module on isolated Weston. The real inspect tree showed the file and folder names, preserved document selection across Change Folder to Change File and back, then selected Study. Inspect does not expose the public action list or test a reader.
  - The Apps coordinator owns hosted trial gh-51463101921 with the matching modules. Public-bus actions, keyboard, real speech or braille and the installed image remain separate checks.
- 2026-12-23T23:25Z blocked: Waiting for Apps review of the hosted assistive client trial and a suitable real screen reader.
- 2026-12-23T23:30Z On gh-51463101921 the public client read the right names and actions. Pointer, keyboard, client selection and both kind changes worked. The bus returned success for Open on an unselected folder but Files did not enter it. No screen reader is installed.
  - Comparing an already selected folder against one selected and opened in a single action. The browser checks its previous selection before navigation.
- 2026-12-23T23:30Z unblocked
- 2026-12-23T23:30Z Hosted comparison gh-51463933150 uses the same revision and generated files. Check by 23:42 UTC if still pending.
- 2026-12-23T23:32Z On Linux arm64 gh-51463933150, both first Open attempts with a document selected only selected the folder. Starting with the folder selected entered it and one Back returned. Tracked in T1112. The session had no Orca, speech dispatcher or braille service.
- 2026-12-23T23:32Z checked: Read the actions and names for files and folders with an assistive client. Confirm a selectable document has no Open, a folder offers it once and a change of kind updates the actions. Keep keyboard and ordinary selection usable.
- 2026-12-23T23:32Z blocked: Waiting for T1112 to correct first Open and for a Linux session with a screen reader. The public action list and selection checks passed.
- 2026-12-23T23:49Z With the T1112 trial on Linux arm64, public Open and one Back succeeded in all three cases in gh-51466578287. The changed row kind, keyboard and pointer checks passed. No screen reader was available.
- 2026-12-23T23:49Z blocked: Waiting on an actual Linux screen reader and an installed image. The trial verified the public actions and selection. Speech and braille remain unverified.
- 2026-12-24T04:26Z unblocked
- 2026-12-24T04:26Z Kit T1122 has since run Orca in an isolated hosted job. Prepare the Files case with the unchanged T1112 folder activation and the new table header support. Read what the actual reader would announce through its text output only.
  - Keep the earlier AT-SPI checks and installed-image requirements separate. No changes to the preview or the owner’s session.
- 2026-12-24T04:26Z blocked: T1224 covers the available hosted reader. Installed image and braille checks remain separate.
- 2026-12-24T04:37Z T1224 ran Orca with text output only. It identified the rows and restored selection on Back, but it announced three rows in a one-file folder. T1226 tracks the count with Kit. No physical device was exercised.
- 2026-12-24T04:48Z T1224 reproduced stale counts in real Orca on arm64 in gh-51511646459 with 02425fd8d. The public row counts were 3 → 1 → 3 → 5 → 3. The reader kept saying 3 even when it correctly named the fifth file.
  - Kit T1226 has both traces. The installed image and device checks remain open.
- 2026-12-24T06:19Z Kit reproduced the stale counts in T1226. T1278 will repeat the Files trip through the small and large folders with both proposed changes. A pair of changes less than a tenth of a second apart can still give an old count in the Kit test.
- 2026-12-24T06:45Z The paired trial in T1285 still heard three rows for both one and five after Back. The attributes signal arrived before focus this time. Correct exposed rows alone do not establish a correct announcement. Kit T1226 has the transcript.
- 2026-12-24T06:46Z Kit confirmed the remaining issue and is testing whether Orca gives focus priority over changed attributes. This is still a hypothesis.
- 2026-12-24T06:56Z Kit traced the remaining case to Orca 50.3. Focus runs at higher priority than a changed attribute and can read a cached row count. Reordering signals in T1285 did not help. Kit withdrew that reorder and retained the separate count corrections for review. Preserve the failing example.
- 2026-12-24T07:00Z Kit accepted the two table corrections and documented the remaining Orca focus issue. T1285 remains the failing test. Keep the table identity stable and avoid delaying focus. The installed check remains open.
- 2026-12-29T11:35Z assigned: apps-coordinator
- 2026-12-29T11:35Z T2423 makes the built-in reader a launch goal. Files and desktop menus go first. Kit landed the table corrections in 1106105a0. Repeat T1285 on the installed image and compare speech with the visible rows, including focus and selection on Back. Time the audit so the lead can estimate the remaining apps.
- 2026-12-29T11:35Z blocked: Waiting for the first image with the T2423 built-in reader and voice. T1224 and T1285 used hosted transcripts. The actual speech, installed workflow and device checks remain open.
- 2026-12-29T11:38Z unblocked
- 2026-12-29T11:38Z The first phase can run in parallel with Kit T2602 on a hosted machine. Delegating the hosted audit with current Files to estimate repair work. Keep T1285 intact and keep the installed check for the image with T2423. No product changes in this pass.
- 2026-12-29T11:39Z started: Repeating the Files trip with current Kit and generated folders. Comparing what Orca writes with focus, row counts and selection after each action.
- 2026-12-29T11:40Z Found a pushed checkout with the same Files and Kit trees as desktop 71. The hosted test will compare four columns and shortened names, then repeat the older assistive Open sequence after the keyboard trip.
- 2026-12-29T11:42Z Started hosted arm64 trial gh-52513066519 on 0d008627b1 at 11:42 UTC. Kit and Files match desktop 71, with built modules found from run 52506046860.
  - The keyboard trip and a separate replay of T1285 use private generated Home folders. Check by 11:56 UTC if pending.
- 2026-12-29T11:44Z The hosted wait has run about three minutes while I checked the earlier result. T1226 found that Orca 50.3 could reuse a stale count even after the bus data changed.
  - The current Files toolbar already shows the item count and changes to selection count on Back. The new trial separates the opening moment from the next key.
- 2026-12-29T11:45Z gh-52513066519 used Kit run 52506046860. Orca 50.3 still said three rows in both the one-file and five-file folder after toolbar Back. AT-SPI was correct. All four toolbar returns named the restored folder.
  - Alt+Left left the keyboard trip in Study and gave no words. A shorter keyboard-only follow-up will try Ctrl+[ and continue to Rename and the view switch even if Back fails.
- 2026-12-29T11:46Z Started keyboard follow-up gh-52513761448 on the same sources at 11:46 UTC. Check by 11:59 UTC.
  - The first run compared sorted names with an unsorted expected list. Its final directory comparison is inconclusive. This run compares both sorted lists.
- 2026-12-29T11:48Z About three minutes into the keyboard follow-up. All 23 first-run observations now checked against the current four-column table.
  - Row counts, positions and selected children agreed with the generated listing. The two stale counts remained uncorrected on the next selection.
- 2026-12-29T11:49Z gh-52513761448 recorded 34 keyboard stops in 92 seconds. Ctrl+O named both folders. The first Down gave one or five rows and each arrow named the right item. Ctrl+[ returned Home with Study or Change named and focused the list.
  - Alt+Left did nothing in both sessions despite being listed. Shift+F10 named File Actions and Rename. Menu and direct Rename both read the selected draft. Escape restored Readme and the Home names were unchanged.
  - Large Icons was silent on Space. Entering the grid gave its shape without the selected Study. Right moved to Readme.txt in Files and on AT-SPI but Orca said nothing.
- 2026-12-29T11:51Z Compared both transcripts with their original logs. In 57 intervals the two jobs recorded 154 Orca phrases and 46 public accessibility snapshots. Each hosted job took about three minutes to return.
  - Highest impact is silent icon selection, estimated 2–4 hours in Kit. T1122 covered table rows and left selected grid cells out. Allow 4–8 hours for stale counts only if reproduced with the shipping reader.
  - Allow 1–3 hours for view confirmation, 0.5–1.5 to isolate Alt+Left and 0.5–1 for repeated Home labels. This sample totals about 8–18 hours, counting shared work once. It falls to 4–10 if counts are fixed.
  - This covers Orca 50.3 text on Linux arm64 with generated folders. The installed T2423 speech, devices and additional workflows remain open.
- 2026-12-29T11:51Z Reviewed the two hosted transcripts against the reported focus and selection. Sent results to Kit and the lead. T2607 asks Kit to check view confirmation and grid selection together. Kit T2602 has the earlier T1226 finding and our new stale counts.
  - The sampled routes are an estimated 8–18 active engineering hours with focused retests. Allow 2–4 for the silent grid, 1–3 for view confirmation, 4–8 for stale counts, and 1–2.5 for the shortcut and repeated names. Count shared changes once.
  - If the shipping reader handles counts, the estimate falls to about 4–10 hours. This excludes other workflows, full build waits and installed speech.
- 2026-12-29T11:51Z blocked: Waiting for the first image with D478 speech and the T2607 grid review. Listen for the selected item and folder count, compare Alt+Left with the primary Back shortcut and check focus on the installed desktop. Hosted transcripts cover neither voice output nor devices.
- 2026-12-29T12:12Z Kit T2602 traced the wrong row count to the reader’s cache when focus and replacement rows arrive together. The first test used Orca 50.3. The same behavior in 51.2 is a source reading only. OS is weighing a shared repair. Keep the one-row and five-row cases for the shipping reader.
- 2026-12-29T13:05Z Kit T2607 is in the desktop 72 candidate at 98b52d0e38. Checked the two revised Files test lines against IconGrid. Linux exposes the view as a list with options and macOS keeps the grid.
  - Kit’s Orca 50.3 trial heard the name and position on entry and arrow presses, and the selected segment on Space. Extending with Shift is still silent. Repeat the actual Files route with the matching desktop build and retain the one-row and five-row counts.
- 2026-12-29T13:05Z blocked: Repeat the Files keyboard route with the desktop 72 binaries, then listen on the first image with D478 speech. Check the new Linux list role, Shift selection, folder counts, the Back shortcut and focus.
- 2026-12-29T14:10Z unblocked: Desktop 72 is on main. Its Files, Kit, desktop and package trees match the pushed joint revision. The T2607 Linux list and option roles are ready for an Orca keyboard check.
- 2026-12-29T14:10Z Repeat the hosted arm64 keyboard route on desktop 72, including Shift selection and one-row and five-row folders after Back. The job has its own seat, generated files and no speech server. Installed speech remains separate.
- 2026-12-29T14:10Z Hosted arm64 job 52538113108 is using the matching native module from 52532393984. It verifies the Files and Kit tree IDs and both package manifests against 5d1470103d before launch.
- 2026-12-29T14:16Z Desktop 72 on hosted arm64, job 52538113108. The two Files walks completed 36 and 17 steps in 119 and 71 seconds. Captured Orca speech requests on an isolated seat, with generated files and no speech server.
  - Large Icons announced Home, three items and Study when selected and on return by Tab. Right announced Readme.txt. Shift+Left selected both items in Files and AT-SPI but Orca said nothing. Left alone announced Change.
  - Orca reported three rows on both first visits to the one-file folder and on all three visits to the five-file folder. It got one row right on a later visit. Back by Ctrl+[ and the toolbar worked. Alt+Left stayed on Echo. Rename and Escape both announced the expected item.
- 2026-12-29T14:16Z blocked: Waiting for the installed reader with D478 speech in T2423. Listen for multi-selection in Large Icons, folder counts after navigation, Back, Rename and focus in the shipping app.
- 2026-12-29T14:17Z Kit opened T2623 for Shift selection and the stale counts in five of six folder visits. Repeat both routes when that change lands.
- 2026-12-29T14:17Z blocked: Waiting for Kit T2623 and the installed T2423 reader. Recheck Shift selection, folder counts, Back, Rename and focus with actual speech.
- 2026-12-29T14:35Z OS T2423 reports that a patched Orca gave the right row count in a test program on arm64. That container had no compositor for a keyboard trial. Kit T2623 is tracing Shift selection in three controls. Keep the six Files folder visits as the check of the combined reader and desktop.
- 2026-12-29T18:49Z unblocked: Kit’s Linux selection announcements landed in desktop 74 at 6e252fc20d. The row count repair in T2423 needs the installed reader.
- 2026-12-29T18:49Z started: Repeat the Files keyboard walk on desktop 74. Check Shift selection, navigation and the six folder visits. Keep the OS reader trial separate.
- 2026-12-29T18:51Z Hosted arm64 job 52590040513 is repeating the two keyboard walks on kit/joint-74 at a3d0a9f604 with modules from 52583605089. I compared the Files and Kit sources and the package manifests against 6e252fc20d. The only Kit difference is the author note about web links.
  - The reader records its speech requests. T2423 still needs a check with the installed voice. I found no app binding for the new reader keys or Control-F3, and no duplicate selection announcements in Apps.
- 2026-12-29T18:51Z blocked: Waiting for the desktop 74 Files trial in job 52590040513. The previous run took four minutes. Review the observations separately from the job result.
- 2026-12-29T18:56Z unblocked: The two desktop 74 walks finished on Linux arm64. Job 52590040513 took 38 seconds to prepare and 116 to run. Reviewed 53 reader intervals and 46 AT-SPI observations. The accessibility bus agreed with Files.
- 2026-12-29T18:56Z Shift+Left in Large Icons now produced “Study added, 2 chosen” exactly once. Right and Left still spoke the item. Rename, Escape, Ctrl+[ and toolbar Back worked. Alt+Left still left Echo selected.
  - The hosted reader said three rows on every visit to the one-item and five-item folders. This reader lacks the T2423 fix. These are captured speech requests. Listening to the installed voice still needs an image with the reader and desktop 74.
- 2026-12-29T18:56Z blocked: Waiting for an installed image with T2423 and desktop 74. Listen to folder counts on all six visits, Shift selection, Back, Rename and focus. Check Alt+Left with the system reader enabled.
- 2026-12-29T18:57Z blocked: OS will tell Apps when image 30 is built. It is the first planned image with both the reader’s row count repair (T2423) and desktop 74 or later (T2623). Recheck speech for selection, folder counts, Back, Rename and focus.
- 2026-12-29T22:10Z Read the desktop 76 screen reader change (T2644). With several items selected, focus the list, table or icon grid and listen for the count once. With no selection, the first arrow should announce one chosen.
  - Keep the image 30 folder count check. Check these additions on image 31 with desktop 76. The Files dialogs reviewed in source have no named group repeating a dialog description.
- 2026-12-29T23:24Z OS started the full image 30 run 52635974972. I checked the branch at 67e55ac12e. It includes the image 29 reader and pins Files to cbceefe867, which includes the selection change from desktop 74.
  - Wait for the TEST image to check the actual speech on all six folder visits. The shortcut to turn on the reader is separate (T2603).
- 2026-12-30T01:00Z The arm64 artifact is available. Use image 30 after the Settings trial in T498, subject to the shared VM memory limit.
- 2026-12-30T01:00Z blocked: Waiting for the image 30 guest in T498 to finish the Settings trial. Then use the installed reader for the Files checks.
- 2026-12-30T01:04Z unblocked: While the image downloads, prepare the six folder visits with the installed reader. Use the same sample names and counts as the hosted run.
- 2026-12-30T01:04Z Compared the image 30 sources with the base voice and reader checks G47 and G48. Use their output monitor and speech log in the disposable guest. Capture only generated example folders.
  - Run the installed reader through its user unit. Its keyboard shortcut is separate in T2603. Check the spoken folder name and count against Files each time, including the return visits.
- 2026-12-30T01:13Z blocked: Waiting for the arm64 image 30 disk in T498. The reader walk and audio capture are prepared.
- 2026-12-30T01:27Z blocked: Waiting for Settings T498 and T2559 in the same image 30 guest to finish. The disk is ready.
- 2026-12-30T01:36Z unblocked: Settings finished on arm64 image 30. Starting the installed reader and Files in the same isolated TEST guest.
- 2026-12-30T01:38Z Opened the installed Files app from the launcher with the image 30 reader running. The reader spoke the Home table and the generated ReaderWalk folder. The first Study and Change visits sent the correct one and five rows to the voice. The hosted desktop 74 run had sent three for both.
  - The evidence compares row labels excluding the column header, speech dispatcher requests and the guest’s audio output monitor. This guest has a virtual sink and no microphone input.
- 2026-12-30T01:41Z With the installed voice, Alt+Left from Echo returned to ReaderWalk with Change selected. Ctrl+[ and toolbar Back also worked. Shift+F10 and Return opened Rename. Escape restored the table with the same selection. The seven sample documents were unchanged.
  - Large Icons announced Study added, 2 chosen once. On one repeat opening with Ctrl+O after toolbar Back, focus stayed on Back and the reader gave no row count in the interval. Repeating with the public accessibility Open action used in the earlier comparison.
- 2026-12-30T01:43Z Listened to the installed reader through the virtual sound output and matched the recordings to speech requests and the rendered rows. For the two keyboard opens and four AT-SPI Open actions, the reader gave 1, 5, 1, 5, 5 and 1 rows in order, with four columns. All six were correct. Folder names repeated two or three times. The two-item selection announcement played once.
  - A different case was reproducible twice. Click toolbar Back and press Ctrl+O to reopen the still-selected folder without returning focus to the table. Focus stays on Back. The reader said only Study over 8 seconds. Moving focus to the file gave the count and name.
  - Stopping the reader and voice together after the walk hit the one-second stop timeout. A separate clean start and stop of the reader alone succeeded. Sent both observations to OS and Kit.
- 2026-12-30T01:43Z checked: Check the spoken or braille output with an actual reader if available. If the environment lacks one, identify the remaining verification and keep it open. Distinguish a fixture, the public bus, the screen reader and the installed image.
- 2026-12-30T01:46Z blocked: The original six spoken counts and selection trial passed. On image 31 with desktop 76 or newer, verify T2644 including returning to a multi-selection, the first arrow and opening a folder while the Back button retains focus.
- 2026-12-30T01:47Z blocked: Waiting for image 31 with desktop 76 or newer. Check returning to a multiple selection, the first arrow and Ctrl+O while Back keeps focus. The six original count checks passed on image 30.
- 2026-12-30T14:29Z The image 31 PC visit covered keyboard navigation without a screen reader. No speech result from that visit. The six folder counts on arm64 image 30 still stand.
- 2026-12-30T14:29Z blocked: Repeat with the installed reader on desktop 76 or later. Check returning to a multiple selection, the first arrow and Ctrl+O with focus on Back.
- 2026-12-30T14:38Z started: Image 31 with desktop 77 is on main. Use a fresh arm64 TEST guest for the remaining Files checks with the installed reader and generated folders.
- 2026-12-30T14:38Z unblocked: The full image run passed. Check the Back button, the first arrow and returning to a multiple selection with the installed reader.
- 2026-12-30T14:39Z The arm64 TEST disk for run 52733309392 was absent from the shared cache. Started the download for a fresh headless guest with its own disk and audio capture.
- 2026-12-30T14:40Z The desktop 77 pin 904a450a45 includes T2644. Its first-arrow change applies when the reader is already on the first row. The keyboard return change applies to both the table and Large Icons.
  - Use Shift+Tab then Tab before the first Down and again after extending the selection. Check Ctrl+O from Back against the same shortcut from the table, with one and five rows.
- 2026-12-30T14:42Z After three minutes about 1.5 GiB of the TEST image has arrived. The walk is ready to compare the installed reader’s output with Files, AT-SPI and recordings from the virtual output monitor.
- 2026-12-30T14:47Z The download and checksum check took 415 seconds. Run 52733309392 is at 302c7af90c on main and pins Files to 904a450a45. The shared build lock is preparing the disk.
- 2026-12-30T14:52Z The sealed disk is ready for reuse. Starting the isolated TEST guest and checking its desktop version before opening Files.
- 2026-12-30T14:52Z Another guest already holds 1.5 GiB of the shared 4 GiB. Starting this one with the tool’s suggested 2 GiB and checking its available memory.
- 2026-12-30T14:53Z The guest reports aarch64 TEST and desktop 904a450a45, with 508 MiB available after the desktop opened. Starting the installed reader’s user unit in this session only.
- 2026-12-30T14:55Z With no selection, Shift+Tab then Tab put AT-SPI focus on Change. The first Down selected Change in Files and on the bus. The guest recording says “one chosen” exactly once.
- 2026-12-30T14:56Z Shift+Tab then Tab restored each two-item selection. The recordings say “two chosen” once in List and once in Large Icons. Files and AT-SPI agree about the selected names.
  - Large Icons also says “List with 1 available item” on both entries despite three visible items. In the installed Orca, that phrase counts sensitive children. Checking what the bus exposes for these three icons.
- 2026-12-30T14:57Z The one-row control read “table with 1 row 4 columns” and Marker. Clicking Back restored Study selected. Ctrl+O reopened it with Back still focused in both Files and AT-SPI.
  - Only “Study” played over 10.36 seconds, with no row count or file name. Repeating for the five-item folder.
- 2026-12-30T14:59Z Confirmed the five-row case. Ctrl+O from the table gave five rows and Alpha. After toolbar Back, Ctrl+O reopened the same five rows with focus on Back and the voice said only “Change” in 10.42 seconds.
  - In both folders it took six Tab presses to reach the table and hear the count and first item. The main walk took five minutes. All seven generated documents kept their names.
- 2026-12-30T14:59Z Orca 51.2 counts sensitive direct children of the list box for “available”. AT-SPI reports setsize 3 and one direct child, a sensitive panel containing three sensitive list items.
  - This explains “one available item” independently of the correct selection count. The installed reader checks this in speech_generator.py at line 786 and ax_utilities.py at line 1292.
- 2026-12-30T15:00Z I compared the installed speech log with the public accessibility trees. Both Ctrl+O cases left focus on Back. The sixth Tab restored Marker or Alpha and the correct count. I will keep the Files focus work here.
  - Kit has T2797 for the extra panel in Large Icons. The repeated reports of one available item are independent of the correct “2 chosen”.
- 2026-12-30T15:00Z Repeated with one and two icons selected. The voice always said “one available item”. Right still selected and spoke Readme.txt, the third item.
  - Both reader stops succeeded. The isolated guest is stopped and its 5.2 GiB clone removed. Retained the recordings, AT-SPI snapshots and screenshots for Apps review. This covers virtual output only, without physical audio or braille.
- 2026-12-30T15:00Z assigned: apps-coordinator
- 2026-12-30T15:01Z The Open command in FilesTable and FilesIcons calls the same folder handler as opening an item. FilesBrowser changes folders there without requesting focus. Next check a targeted keyboard fix with one and five rows, while preserving toolbar navigation and avoiding stale counts.
- 2026-12-30T15:05Z started: Check the smallest Files change that sends keyboard focus to the newly opened folder after Ctrl+O from Back. Compare with opening from the table. Keep Back and normal sidebar navigation unchanged.
- 2026-12-30T15:07Z The one-row and five-row recordings agree with AT-SPI. Back kept focus on each reopen, and the sixth Tab reached Marker or Alpha.
  - List and Large Icons use startup autofocus, which leaves Back focused. Columns already requests focus for an accepted visit. Kit can move focus in the same update as Open.
- 2026-12-30T15:09Z Added a component test that enters two nested folders, presses toolbar Back and invokes Open while the listing’s command scope is still current. Before the fix, both List and Large Icons opened the child without sending Kit a focus request.
- 2026-12-30T15:10Z Open now requests focus in List and Large Icons only when navigation accepts the command. A direct item action still follows its original path, and Columns keeps its own focus handling.
  - The two new component checks and Files type check pass locally. The installed reader still needs a repeat on Linux.
- 2026-12-30T15:11Z Files type checking, the structure rules for the four changed sources and the diff check passed. Of 90 local checks for navigation, editing and the three views, 87 passed and three Linux byte-name checks were skipped.
  - The patch applies cleanly to main at 962fbd1edc and desktop 81 at 9ee16c6053. Sent to Apps for review. The component tests record the focus request. Actual Linux focus and speech need another installed walk.
- 2026-12-30T15:12Z assigned: apps-coordinator
- 2026-12-30T15:13Z I reviewed the focus change and repeated the Files type check and 90 navigation and view checks. Both regressions passed. Three Linux-only byte-name checks skipped, with 87 passes. Signed and pushed 58b5e71b2e on kit/t1105-focus for a focused Linux reader check.
  - The hosted reader may differ from the installed version. Check the keyboard target on the public accessibility bus as well as the spoken count, then repeat on the installed system. Group the change with the Files integration for landing.
- 2026-12-30T15:13Z started: Compare Ctrl+O from Back and the table with the actual Files branch and a Linux reader. Test one and five rows. Record where focus lands separately from the count the reader announces.
- 2026-12-30T15:14Z Confirmed 58b5e71b2e on the pushed branch. The hosted environment can use the earlier private Wayland session with generated folders and Orca text output. I will compare each shortcut with its public focus and selection.
- 2026-12-30T15:17Z Linux arm64 job 52778827846 started at 15:17 UTC on 58b5e71b2e. The tool found matching modules from 52751277648. Review by 15:30 UTC.
  - The check sends End, then uses Down to reach Echo since End only scrolls. It also checks the five Files test files, Large Icons and whether Search keeps focus through a folder refresh.
- 2026-12-30T15:17Z blocked: Waiting for the hosted keyboard and reader trial 52778827846. The installed image needs a separate walk.
- 2026-12-30T15:20Z unblocked: Hosted arm64 52778827846 completed on 58b5e71b2e. The runner took matching modules from 52733309240. All 90 Files tests passed, including both regressions and the three Linux-only cases.
- 2026-12-30T15:20Z Across 32 observations, toolbar Back kept focus and restored Study or Change. Ctrl+O without Tab then focused the table with nothing selected. AT-SPI focused Marker or Alpha and reported one or five rows and four columns, just as when opening from the table.
  - Orca 50.3 requested the first item twice and three rows on all four opens. The public counts were correct. This job captured speech requests with no audio device. Repeat on the installed reader with the T2423 fix.
  - In Large Icons, Ctrl+O from Back focused the Study list with nothing selected. Right selected Marker and Orca requested its name. After a click on Search, it kept focus when the folder gained and lost a file.
- 2026-12-30T15:21Z assigned: apps-coordinator
- 2026-12-30T15:21Z I compared all four List opens in the hosted recording. Direct Open and Ctrl+O from Back now agree on focus, selection and row count over AT-SPI. The hosted Orca 50.3 count is stale for both routes. The installed 51.2 reader on image 31 had the correct direct count before this change. Repeat the two routes on that reader with the fix.
- 2026-12-30T15:21Z blocked: Waiting for desktop 81 and the next Files group with T659 and T797. Include 58b5e71b2e and repeat on the installed reader. Keep the separate Large Icons count in T2797.
- 2026-12-30T15:37Z unblocked: Include 58b5e71b2e in the Files integration on desktop 81. Keep the installed reader check separate from the hosted keyboard result.
- 2026-12-30T15:37Z The focus change merged with the updated FilesBrowser and shortcut tests on the desktop 81 tree. Verify the integrated command paths with the four related navigation suites.
- 2026-12-30T15:40Z Both Open-from-Back tests passed on the integrated desktop 81 Files sources, in List and Large Icons. The same run kept the selection on Back and allowed a direct open without selecting a child.
- 2026-12-30T15:40Z blocked: Awaiting the Files integration under T797 and the installed reader check with the updated Open behavior. Test the one-row and five-row cases without pressing Tab.
- 2026-12-30T16:09Z Confirmed both Linux runs at b82ccd1fc3 passed Open from toolbar Back in List and Large Icons. Each of the four checks focused the new folder once. This covers the command handler. The installed screen reader still needs the one-row and five-row visits after integration.
- 2026-12-30T22:29Z Both Linux trials of eff6f969eb passed Open from the Back button in List and Large Icons. The transfer buttons also describe both paths in the accessibility tree. The installed reader has not been checked with these changes.
- 2026-12-30T22:29Z blocked: Waiting for the Files group to land and reach the installed screen reader. Open folders with one and five rows without pressing Tab.
