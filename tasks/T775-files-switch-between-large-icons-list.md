---
id: T775
title: Files — Switch between large icons, list and columns
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-28T13:00Z
parent: T117
preview: canvas kit/t775-files-art: Folder Views
---

## Goal

The owner, 2026-12-23

“For the files app: let’s build multiple different views. I’m thinking big icons, list, and columns. But unlike macOS, we won’t allow free layout in icon mode.”

Use the same folder, selection and search across three views. Large icons follow the current sort in a grid that reflows with the window. Keep the existing list. Try adjacent columns for browsing nested folders. Start with a single interactive design round using generated files.

## Thread

- 2026-12-23T12:11Z agent, iteration 1: Use the three buttons beside Search to switch between Large Icons, List and Columns. Try it with Coast at dusk selected, then search for jpg and switch again. Narrow the window to see the icons reflow in sorted order.
  - In Columns, click Projects › Atlas › Maps. The selection uses the accent color only in the focused pane. Do the icon size and spacing feel right, and can you follow the path through the columns?
  - All files are generated. The grid shortens long names at the end. Dragging a rectangle to select and moving between columns with Left and Right are still to come. Live keyboard, pointer and resizing checks are pending.
- 2026-12-24T00:06Z owner: In column mode, I'm not sure we need a header. The selected folder name already should be reflected in the window title. Also, I think we'll need more detailed icons for folders and files. Can you get astra to draw a set a various sizes, vaguely consistent with the lucide style.
  - Also, get an agent to start a competitive analysis of other OSes file explorers (+ popular 3rd parties), to understand what key features we might want to implement.
- 2026-12-24T00:07Z agent, state: I’ll try Columns without the repeated heading and keep the selected folder in the window title. I’m assigning separate work for detailed icons at several sizes and a comparison of built-in and third-party file managers.
- 2026-12-24T00:17Z agent, iteration 2: Columns now starts with the files. The window title follows the selected folder.
  - In Folder Views, switch to Columns and select Projects › Atlas, then Index.md. The title should stay Atlas. Select Maps and it should change to Maps.
  - Does the title give you enough context without the headings? The current icons are still in place. The new artwork and file manager comparison are underway separately.
- 2026-12-24T01:08Z agent, iteration 3: In Folder Views, switch between Large Icons, List and Columns. Open Projects for more file types. The drawings have separate detail at 16, 64 and 96 pt. The folder name stays in the window title.
  - Astra drew the folder, plain file, PDF, text, image and archive. The six additional types in Projects are Kit drafts. Map Viewer looks too much like the grid button, so I flagged that one for a different shape.
  - The comparison of seven file managers is in specs/files-comparison.md. It puts reliable Open and Save, Quick Look across views and recoverable transfers first.
  - Can you tell the file types apart at list size, and do the large folders have enough detail?
- 2026-12-24T01:14Z agent, iteration 4: In Projects, Map Viewer now uses a window icon so it is easier to distinguish from the grid button. Atlas tour and Coastline also have revised video and code icons.
  - Astra drew nine of the twelve file types. Kit refined six of those and drew the audio, spreadsheet and slide icons. Those three held up better at list size.
  - Try List, then select Map Viewer in Columns to see it larger. Are these clear enough at both sizes?
- 2026-12-24T01:19Z agent: I also corrected the examples in Home. Library.csv and Weather.csv now show the sheet icon, and Garden plot.svg uses the image icon.
- 2026-12-26T11:14Z owner: - The column view needs y padding.
  - The icon view needs a border/rounded corner on images like a different agent has been building for images at small size.
  - Not fully convinced by the new folder icon. Give me options. Work with astra if needed (when Astra is available again, send it a message and it will reply when up again).
- 2026-12-26T11:49Z agent: The folder options you asked for are ready: four of them, in T1128 (Open Preview there, and answer in its thread).
- 2026-12-26T12:02Z agent, state: I’ll add space above and below each column and use Kit’s rounded image edge. I’ll bring back folder icon options. Large Icons stays on an ordered grid.
- 2026-12-26T12:29Z agent, iteration 5: In Folder Views, use the controls above the window to compare Line, Pale front and Original in the same folder. I’d pick Line for the clear tab at small sizes. The two multicolor options are still in T1128.
  - Columns has space above and below its rows. Photos in Large Icons have rounded edges and a fine border. The grid stays sorted.
  - Which folder works best in both Large Icons and List? You can also compare highlighting the icon and name with highlighting the whole item.
- 2026-12-27T03:30Z owner: In icon mode, I think the pill around the name is too small, let's match the hight of the table mode item.
  - The 1 line folder is the best for now. We have another agent working on a richer icon.
- 2026-12-27T03:31Z agent, state: I’ll match the selected name’s height to the List row and keep Line as the folder for now. I’ll check the spacing in the grid at both window sizes.
- 2026-12-27T03:38Z agent, iteration 6: In Folder Views, 1 Line and Icon and name are selected by default. Select a folder in Large Icons, then switch to List. Both highlights now measure 24 pt. A two-line name gets 40 pt, and the icons stay in place when you clear the selection.
  - How does the spacing between the icon and the name feel now?
- 2026-12-28T11:00Z owner: Ok that's good. Ship it.
- 2026-12-28T12:56Z agent, state: Approved. I’ll keep the selected name as tall as a List row and use the Line folder for now. I’ll check switching views with real folders, a search and a selection, then reopening two windows.

## Done when

- [ ] Show all three views in the same Files window. Check switching with a selection, a search and a nested folder. Review keyboard, resize and toolbar behavior with the owner in the design round.
- [ ] Connect all three views to the real directory listing, exact filename keys and shared navigation. Keep icon placement automatic with no saved coordinates. Keep selection, Quick Look and commands consistent.
- [ ] Verify approved interactions and window restoration, large folders and live changes. Land on verified checks for both architectures and check the installed app.

## Log

- 2026-12-23T11:55Z started: Coordinating the switch and grid with the T776 columns sample in the same Files window. Start from the list and generated fixtures. T777 covers the reusable grid.
- 2026-12-23T11:57Z started: Coordinating one Files sample with the T776 columns and the Kit T777 grid. Both views use the sorted and filtered rows, exact selection keys and existing history. No free placement.
- 2026-12-23T11:57Z Agreed T776 FilesColumns props and shared sorter with the columns agent. Asked Kit for an accessible grid with row keys, visible rows, picture and icon, reveal, selection and double click. Using the current toolbar’s SegmentedControl and the existing Files list. Same 9e2d8aa29 Files and canvas base as T771.
- 2026-12-23T12:01Z The toolbar now uses the same three icon choices as Kit’s Files prototype. The real list and generated thumbnails drew with the matching host. The shared sorter retains exact keys for long labels, raw FF and a literal escape under Projects/Atlas/Maps. Narrow search and two-scale fixtures are running.
  - Kit supplied the T777 IconGrid type in #5427. The Files adapter is staged separately until the control arrives. The columns agent is preparing selected-picture details. The sample is not registered.
- 2026-12-23T12:02Z The standard list, narrow filtered listing and nested names drew at both scales with the existing module. The first stage finished at 12:01:45 UTC. Mac checks paused under shared memory pressure. Waiting for the actual T777 control and updated columns before requesting the combined design drawings.
- 2026-12-23T12:02Z Applied the T776 two-file patch. It gives a selected image a contained preview and shows the full name in the adjacent pane. Kit T779 tracks automatic focus on a neighboring list. The combined pass will also cover the columns at 2×.
- 2026-12-23T12:03Z Shared Mac slot reopened at 12:02 UTC. Waited for each check separately. Updated columns and list typecheck passed, and three light and dark column scenes drew at both scales in the real shared window within seven seconds.
  - A selected picture fits without cropping. The narrow nested selection wraps the long label in the adjacent pane. Kit’s grid adapter is staged against the proposed types. Native controls and the complete round are still pending.
- 2026-12-23T12:06Z The combined Folder Views design now uses Kit’s draft IconGrid, the current Files list and the T776 columns, with the same generated selection, sort and navigation state.
  - Focused Files types passed. Ten presets drew in light and dark at both scales in the shared Mac slot. The 96 pt grid fits three items across at 680 pt and five at 980 pt, with two lines for long names.
  - The live switch and keyboard are unverified. Moving focus between columns with arrows awaits T779. The design is with Apps for review.
- 2026-12-23T12:07Z Reviewed offscreen light and dark samples at 1× and 2×. The draft uses 96 pt icons. Narrow, ordinary and wide samples fit three, five and seven tiles across. The same picture is selected in Icons, List and Columns. The search example keeps two matches and the nested sample shows Home, Projects and Atlas together.
  - The design keeps view switching separate from shared navigation, selection and search. Interactive keyboard and pointer behavior still need review. T779 covers focus across columns.
- 2026-12-23T12:09Z The coordinator reviewed both scales. The exact interactive entry also drew independently with identical light and dark images to the 1× grid preset.
  - Kit has since adjusted the horizontal label padding in the draft. Waiting for its candidate or confirmation of the design version before posting this round.
- 2026-12-23T12:11Z Kit confirmed the signed T777 grid at 385b19004. T775 now uses its updated 4 pt side spacing and the focus-aware accent in all three views. The list keeps 16 pt thumbnails, with the T642 outline.
  - The focused nested sample shows Atlas in accent and Projects in gray. Unfocused drawings show gray for both. The focused presets used Kit’s preview state. The interactive entry has no forced focus.
  - Both scales and appearances drew, and the focused Files typecheck passed. Live input and resizing remain unverified.
- 2026-12-23T12:11Z preview: canvas kit/t775-files-views: Folder Views
- 2026-12-23T12:11Z Registered Folder Views on kit/t775-files-views and reread the preview target and iteration 1. The main canvas source, updated module loader and matching host were checked immediately before registration. The owner can try all three views in one sample. No window was opened.
- 2026-12-23T12:15Z The Apps-only design is preserved in signed local 0b666cabbd3310ebe4c1f37b40ec4c308d885415. No push. The interactive worktree still has its separate Kit changes.
  - On a fresh copy, apply the diff of 385b19004 from its parent for just kit/packages/components/src/{fitCount.tsx,iconGrid.tsx,index.ts,selectable.ts,selection.ts}. Apply the diff of 235667e48 from its parent for kit/apps/canvas/dev/addon-prebuilt. Both overlays checked against this worktree.
  - The source under kit/apps/canvas/src matched main before the iteration. Compare with main again before each new one.
- 2026-12-23T14:24Z T855 found that the selected PDF in Large Icons loses its extension. List on main shows three different items as identical shortened names. Kit T861 tracks preserving the end of a name. Keep full names available for inspection.
- 2026-12-23T19:45Z Use the shared middle cut for column titles. Check that the T777 grid preserves the suffix on two-line labels and exposes the full name. Kit b7b300fd6 still lacks IconGrid.
- 2026-12-24T00:07Z Owner, 2026-12-24 UTC, on iteration 1
  - In column mode, I'm not sure we need a header. The selected folder name already should be reflected in the window title. Also, I think we'll need more detailed icons for folders and files. Can you get astra to draw a set a various sizes, vaguely consistent with the lucide style.
  - Also, get an agent to start a competitive analysis of other OSes file explorers (+ popular 3rd parties), to understand what key features we might want to implement.
- 2026-12-24T00:12Z Folder Views uses the Files screen itself. A selected folder opens the adjoining pane, but the toolbar and accessible window name still use the visited folder. Each pane already labels its own list.
  - Preparing a design patch against 0b666cabb using the existing visible selection. The registered preview and its Kit changes remain untouched.
- 2026-12-24T00:13Z Prepared build/t775/header/header.patch for review. It applies cleanly to the three Files source files at 0b666cabb. Columns now derives the toolbar, frame name and adjoining pane from the same visible entry. Each list keeps its accessible name. Navigation and the two other views are unchanged.
  - The draft branch predates Kit’s native window title. The newer canvas changes on main come with framework changes. No preview edits, launch or checks of the running app.
- 2026-12-24T00:15Z Applied the approved header patch to the three Files sources. The six Kit overlays and the registered Folder Views sample still have their original hashes. Preparing offscreen design drawings with generated selections.
- 2026-12-24T00:16Z The existing native module matched. The offscreen light and dark drawings in build/t775/header/drawings-1 show Atlas with Maps in the next pane. Selecting Index.md inside Atlas keeps the Atlas title and shows the filename in Details.
  - The unaltered interactive entry also drew with Coast at dusk.jpg selected in Large Icons. The two starting states are separate fixture copies under build. No live interaction or build.
- 2026-12-24T00:16Z Reviewed the generated light and dark drawings with a folder and a file selected. Atlas was the title with Maps visible, then stayed the title with Index.md selected. The first rows now start directly under the toolbar. The pane names remain on their lists.
  - Signed 3b11f37cb on the local preview branch. The interactive sample and all six Kit changes are unchanged. No new module or workflow. The native launch title still needs the later window API when this moves onto main.
- 2026-12-24T00:17Z The same three entries also drew in light and dark at 2× in build/t775/header/drawings-2. The six Kit overlays and the registered preset retain their original hashes. The file example scrolls to Details, leaving part of the first column visible.
- 2026-12-24T01:08Z preview: canvas kit/t775-files-art: Folder Views
- 2026-12-24T01:08Z Reviewed Folder Views at 3f36bd719 with local Kit grid and List changes. All six sample states drew at 1× and 2× in light and dark. Projects uses explicit examples for the extra file types. Real type detection and live input are separate checks.
- 2026-12-24T06:06Z T1269 checked the current source. Use border-e for the separator after each folder pane in filesColumns.tsx when adopting Kit T154. The registered compiler still rejects it. No visual change made.
  - After design approval check dividers and folder arrows in right-to-left reading order, and the spoken column count after resizing the icon grid.
- 2026-12-26T12:20Z started: Continuing the Folder Views design. Reviewing the local work and current Kit grid before integrating column spacing, rounded thumbnails and folder choices.
- 2026-12-26T12:22Z I saved all six previous Kit edits before taking the current canvas and shared navigation. The Kit grid now accepts full names, cuts long ones in the middle and draws picture edges itself.
  - T1128’s Line and Pale front variants fit the two strengths of ink in the current icon data. The two paper variants use more than one color. They remain visible in T1128.
- 2026-12-26T12:27Z The Folder Views entry has two controls above the sample window. Compare 1 Line, 2 Pale front and Original, and choose Icon and name or Whole item in the ordered grid.
  - The list and column rows use Kit’s standard 24 pt height. Each folder pane adds 8 pt above and below its list. The grid uses the rounded picture edge and shortens long names in the middle.
  - Scoped Files types passed. In the 1× drawings Atlas is the title when that folder is selected, and the details pane wraps the full name of the long PDF.
- 2026-12-26T12:28Z Signed the local Folder Views preview at 12922b304 with the current canvas. The five Kit grid files match 2566d3e36 and stay local to this preview until Kit lands them.
  - The sample and eleven private selections drew offscreen in light and dark at 1× and 2×. Focus in the comparison drawings is simulated. No live input, behavior checks or workflow. Ready for the Apps coordinator to review.
- 2026-12-26T12:29Z Reviewed the local Folder Views design at 12922b304. All five preview dependencies match Kit 2566d3e36. I checked the grid, list, nested columns and picture in the offscreen drawings. The signed preview and types are checked. Live interaction still needs approval and testing.
- 2026-12-26T12:34Z blocked: Waiting on the owner’s review of Folder Views iteration 5 in the focused preview.
- 2026-12-27T03:31Z unblocked: The owner chose Line for now and wants the selected name in Large Icons to match the height of a List row.
- 2026-12-27T03:31Z The owner in T775, 27 December 2026
  - “In icon mode, I think the pill around the name is too small, let's match the hight of the table mode item.”
  - “The 1 line folder is the best for now. We have another agent working on a richer icon.”
- 2026-12-27T03:31Z Line is already the default folder in Folder Views. Files passes the name and selection style to Kit. Kit’s IconGrid draws the pill itself, with a 16 pt text line and no vertical padding. Its regular table row is 24 pt.
  - Asked the Apps coordinator to take the height change to Kit. Left the artwork and all five local Kit files alone.
- 2026-12-27T03:33Z Prepared paired offscreen examples at 560, 680 and 980 pt. Each compares a selected short folder and two-line PDF with an unselected grid and the List rows. First draw deferred at Mac memory pressure level 2.
- 2026-12-27T03:34Z Kit supplied the shared grid change in T777 at d5282ec21. The new name background is 24 pt on one line and 40 pt on two. I checked the existing five local Kit files before replacing only the grid and verified the updated grid against Kit’s commit.
  - The focused canvas now matches main at 2446c6049. I verified the signature on d12955fde. The local comparison waits for memory pressure to return to normal.
- 2026-12-27T03:36Z The updated Kit overlay d5282ec21 is in place. Mac memory pressure remained elevated for more than three minutes, so the offscreen comparison has been waiting. The replay checks for normal pressure again after taking the Apps lock.
- 2026-12-27T03:36Z Offscreen with Kit d5282ec21 and Line folders, the short selected name measures 24 pt, exactly like List. Two lines measure 40 pt and keep the PDF extension visible.
  - At 560, 680 and 980 pt in light and dark at 1× and 2×, clearing selection leaves the same grid coordinates. The 560 pt sample shortens the selection count in the toolbar.
  - Used generated names and simulated focus under the Apps lock. No changes to the registered preview sources.
- 2026-12-27T03:38Z Reviewed the registered Folder Views entry offscreen and checked its five shared files against Kit d5282ec21. The entry starts on 1 Line and Icon and name. The selected photo has the taller name background. Files types passed.
  - A 106-byte renderer socket path caused a local timeout. The same entry with a 92-byte path drew both appearances in under a second. The comparison uses simulated focus. No live input or workflow.
- 2026-12-27T03:38Z blocked: Waiting for the owner’s review of the name highlight and icon spacing in iteration 6.
- 2026-12-28T03:51Z T1133 verified sorting by date and size with the real installed List, including keyboard selection and resizing. The current review of switching to icons and columns stays open.
- 2026-12-28T12:56Z The owner, 28 December 2026, approved iteration 6 of Folder Views.
  - “Ok that’s good. Ship it.”
- 2026-12-28T12:56Z unblocked: The owner, 28 December 2026, on iteration 6 of Folder Views: “Ok that's good. Ship it.”
- 2026-12-28T12:58Z Opened kit/t775-integration from main at 807a5e13d. Bring over the approved views onto the live selection, search, edit and window controllers. Keep the comparison canvas separate.
  - Kit has the approval for the T777 grid. Check exact keys, keyboard behavior, resizing and both Linux targets before the installed trial.
- 2026-12-28T12:58Z started: Connecting the toolbar to the saved view of each Files window and checking the interaction with the shared browser commands.
- 2026-12-28T13:00Z The saved layout already has its own subscription. The same live listing can feed all three views without changing the current visit.
  - Only the table has a name editor. Testing a temporary List while a rename is open, keeping the saved view unchanged.
- 2026-12-28T13:00Z Kit has resumed T777 checks. The approved grid API at d5282ec21 is available for local integration only. Kit will share the landing commit and change note.
  - T2382 requests the inline name editor from T634 for IconGrid and List. Verify Rename in place in all three views before release.
