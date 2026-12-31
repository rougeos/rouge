---
id: T1126
title: Files — Draw detailed folder and document icons at several sizes
status: done
owner: apps-coordinator
area: apps
created: 2026-12-24
updated: 2026-12-31T10:24Z
parent: T775
---

## Goal

Owner, 2026-12-24 UTC, in T775

Also, I think we'll need more detailed icons for folders and files. Can you get astra to draw a set a various sizes, vaguely consistent with the lucide style.

Draw original scalable artwork for the file types that Folder Views actually shows. Match the stroke, curves and legibility of the controls at small sizes. Give the large tiles enough detail for quick recognition. Review both appearances in T775.

## Done when

- [x] Compare distinct small and large drawings of folders and common file types at their actual sizes. Preserve clear silhouettes, legible details and contrast when selected.
- [x] Show the drawings in Files alongside List, Columns and Large Icons for the owner to review in T775. Keep source artwork editable and independent of thumbnail generation.
- [x] After approval check the chosen icons, confirm the right file types use them and land with Kit on both architectures.

## Log

- 2026-12-24T00:11Z started
- 2026-12-24T00:12Z assigned: apps-coordinator
- 2026-12-24T00:12Z Measured the icon slots in the T775 branch. Both row views use 16 pt. The detail pane uses 64 pt and Large Icons uses 96 pt.
  - Kit T1128 will supply the original Astra drawings. Review PDF and text side by side at 16 pt, folder tint and selected ink, then the detail pane and grid alongside thumbnails in both appearances.
- 2026-12-24T00:12Z blocked: Awaiting the first reviewed drawings from Kit T1128 for the Files views.
- 2026-12-24T00:45Z unblocked: Kit shared the first six file kinds. Compare them in a separate copy of the T775 folder views before changing the registered design.
- 2026-12-24T00:45Z Preparing the first Kit drawings in a private copy of the signed Folder Views sample at 3b11f37cb. The registered preview stays unchanged.
- 2026-12-24T00:47Z The registered renderer predates T676. Kit T1141 tracks the missing List row tint and fill. A separate copy is checking the drawings with a newer renderer.
- 2026-12-24T00:48Z The T775 renderer predates Kit’s T676 support for faint ink and filled-only drawings. Columns uses List, which also lacks per-row icon colors. Found a compatible newer module and will compare the same Files sample in both.
- 2026-12-24T00:49Z Confirmed the older host draws no icons in Columns rows with the new glyphs. Compare the Columns PDF light and dark drawings in build/t1126/t775-1 and build/t1126/tone-1.
  - Replayed the signed T775 Files sample and the same six overlays on f33e18517. Its existing stamped renderer restores both the glyphs and the 30% fill. All Columns row glyphs inherit the same ink until Kit T1141.
- 2026-12-24T00:50Z Reviewed the two Columns drawings side by side. The old renderer dropped all the row icons and kept the detail icon. The newer one showed the row drawings. Folder tint and selected ink await T1141. The revised art is available.
- 2026-12-24T00:51Z Compared all 13 Files presets in light and dark at both scales. The second Kit drawing gives 16 pt pages more room. The PDF band and text lines stay distinct on selected rows. At 1× the archive pull can look like a keyhole.
  - The 64 pt details and 96 pt tiles read clearly alongside generated thumbnails. Revised drawings are in build/t1126/r2-1 and r2-2. The Apps-only design.patch needs a newer host and T1141 for Columns tint.
- 2026-12-24T00:51Z checked: Compare distinct small and large drawings of folders and common file types at their actual sizes. Preserve clear silhouettes, legible details and contrast when selected.
- 2026-12-24T00:51Z blocked: Waiting for Kit T1141 to draw folders and documents in their own colors in Columns before the T775 design round.
- 2026-12-24T00:55Z unblocked: Kit supplied the missing List option. Draw Columns with the new folder and page colors at the same sizes as List.
- 2026-12-24T00:56Z Applying the T1141 List patch to the isolated f33e18517 copy with the second icon set. Redrawing the same Files entries at both scales with folder color and secondary document ink in Columns.
- 2026-12-24T00:58Z Drew all 13 Files views in light and dark at 1× and 2× using T1141 on f33e18517. At each scale the 14 Columns pictures changed. All 12 other pictures are byte-identical to the previous set.
  - The selected PDF and folder take the row ink. Unselected folders use the accent color and pages use secondary ink. The archive pull is clearer at 2×. The registered T775 sample remains unchanged.
- 2026-12-24T01:00Z Trying Kit’s third icon set in the separate design copy. Adding six example items to Projects in Folder Views only so the audio, video, code, sheet, slides and app drawings are visible without inferring executable status from a name.
- 2026-12-24T01:01Z Drew 21 Files states at 1× and 2× in both appearances with the third Kit drawing. The archive zipper reads more clearly. The app fallback resembles the grid switch above it. Sent that comparison to Kit.
  - The six extra items in Projects have explicit sample icons. No change to file detection or the registered preview. Apps-only patch against 3b11f37cb is ready for review.
- 2026-12-24T01:03Z Adapting the sample’s toolbar command imports and window fakes to 87eb2f712 in a new design copy. Using the current canvas and installed matching module for focused drawings.
- 2026-12-24T01:04Z Updated the sample on 87eb2f712 to use the shared Back and Forward commands, the window state getter and Table’s folder-only open rule. Reused the matching native module under the Apps lock.
  - Folder Views and five extra Columns and Projects states rendered at 1× and 2× in light and dark. The initial selection and thumbnails are present. The current toolbar leaves slightly more room between title and subtitle. The registered design and Kit overlays are unchanged.
- 2026-12-24T01:08Z checked: Show the drawings in Files alongside List, Columns and Large Icons for the owner to review in T775. Keep source artwork editable and independent of thumbnail generation.
- 2026-12-24T01:08Z blocked: Awaiting review of the artwork in T775 iteration 3. Kit is reviewing the app symbol separately.
- 2026-12-24T01:13Z unblocked: Kit accepted three revised drawings for the comparison. Checking application, video and code against the same six Files views before updating T775.
- 2026-12-24T01:14Z Reviewed the r4 application, video and code drawings at a0713f68d. Six sample views drew at both scales in light and dark. The window shape now stands apart from the grid button in all three views.
  - The revision changes only the three sets of icon paths. File detection remains unchanged.
- 2026-12-24T01:14Z blocked: Waiting for feedback on the revised drawings in T775 iteration 4.
- 2026-12-24T01:15Z unblocked: Three sample documents still show a generic page. Use the sheet for the two CSV examples and the image for Garden plot.svg in the trial only.
- 2026-12-24T01:17Z Adjusting three sample glyphs in the separate Folder Views trial. No change to Kit artwork or file detection.
- 2026-12-24T01:18Z Set the two CSV examples to sheet and Garden plot.svg to image in the Folder Views sample alone. The six Kit overlays and paths for the drawings are byte-identical.
  - All six presets drew in both appearances at 1× and 2× on the matching host. The Home grid crops the row with the SVG and the CSV examples lie below it. Drawings in the art worktree under build/t1126/r4-kinds/draw. No registration change.
- 2026-12-24T01:19Z Reviewed both CSV entries in a descending List and the SVG entry in an ascending List from the same sample. Signed 68dc1861e locally. Only the three sample assignments changed.
- 2026-12-24T01:19Z blocked: The revised artwork is in T775 iteration 4. Waiting for design feedback before checking real file types.
- 2026-12-28T12:58Z unblocked: The approved T775 screen uses the Line folder for now. Test real type recognition independently of the richer artwork in T1907.
- 2026-12-28T12:59Z started: Integrating live file types and thumbnails with the approved sizes using the current Kit icons. Checking the difference between shipping and comparison artwork.
- 2026-12-28T13:01Z Only the comparison branch has the Line drawing at all three sizes. Current Kit supports the three drawings and the faint fill.
  - Using real filename suffixes for file types. Directories, symbolic links and other special entries use their actual kind.
- 2026-12-28T13:04Z The browser uses the approved Line drawings at 16, 64 and 96. The picker still uses Kit’s standard folder. Files now chooses the other icons from the real entry kind and suffix in one place.
- 2026-12-28T13:05Z The focused Files test build stops in T777's IconGrid on two uses of text-tertiary. Reported to the coordinator for the Kit overlay.
- 2026-12-28T13:07Z Compared all three Line paths byte for byte with the approved sample and verified 17 filename variants including byte collisions and symlinks. Three grid tests and three focused List tests passed with Kit a3314d774 under the Apps lock. Both architecture checks and installed verification remain with the coordinator.
- 2026-12-28T13:15Z The approved Line folders and regular-file glyph tests are in 902938700. With Kit 0fc6706ab only a folder can offer Open. No cross-architecture result yet.
- 2026-12-28T13:17Z blocked: The Line folder and type icons are in local commit 902938700. Waiting on T777 and T2382 for the T775 app run on both architectures and the installed check.
- 2026-12-28T14:34Z unblocked
- 2026-12-28T14:34Z blocked: Kit 61 contains Files’ folder and type drawings on origin/main 26caf9275. The live app still needs x86_64 checks and installed comparison with T775. T2382 covers inline Rename.
- 2026-12-28T15:14Z Checked the Kit 62 test images from main run 52317358443. List shows the Line folders, a generic file, text and the selected PNG after the extension change. The type mapping is in fileIcon.ts. Both architectures passed the Files tests.
  - T2386 will let rows and tiles draw the newer T1907 folders. Its check of the first frame is still in progress. The 64 pt fallback in Columns uses a standalone icon.
- 2026-12-28T15:14Z blocked: Waiting on the installed Files comparison with T775 and support for the new folder drawings in T2386.
- 2026-12-28T15:32Z Kit confirmed that T2386 is in the next combined build. When a new icon grid appears, it can have one empty frame while the layout learns the available width. This also happens before the icon change. T2395 tracks the fix.
  - Check the initial view and switching to icons separately from opening another folder when comparing the drawings.
- 2026-12-28T15:48Z unblocked: Kit 63 includes the colored folder and file icons in rows and tiles. Check their use on that candidate while its workflow runs.
- 2026-12-28T15:48Z started: Compare List, Columns and Large Icons with the new drawings at c096ddacb. Preserve real thumbnails, selection and the 64 pt preview. Leave both design branches alone.
- 2026-12-28T15:50Z Kit 63 draws each icon at the control’s size and handles selected rows. Columns opens a folder as another pane, so only non-folders need a standalone glyph.
  - Keeping thumbnail lookup and the picker’s existing glyphs. Checking the browser tests with Kit’s drawing hook.
- 2026-12-28T15:52Z The three browser views now share the same file classification. PDF has its own drawing. The picker and the 64 pt Columns fallback keep their existing glyphs.
  - Scoped Files types passed. Updating the test hosts to exercise Kit’s drawing and thumbnail paths together.
- 2026-12-28T15:55Z Passed 59 focused Node tests across List, Large Icons, Columns, editing, the picker, first rows and visible pictures. Verified the focused selection gets a separate drawing and late thumbnails cannot replace current ones.
  - Files type checking and git diff --check passed. Node uses stand-in drawing handles. The installed visual comparison and checks on both architectures remain with the coordinator.
- 2026-12-28T15:58Z Signed Files change 9b9f10441 on kit/t875-t1126 follows T2419. Confirmed its parent has the same Files tree as 62c86af76.
  - The whole local suite passed on repeat with 731 passes and 100 skips. Hosted Linux arm64 run 52331440914 checks the app, sidebar actions, restoration and both appearances at two scales.
- 2026-12-28T16:03Z The arm64 check 52331440914 counted 44 visible rows for a 22-row folder. The trace matched both the row and its new drawing by prefix. Restricting this count to exact fixture row IDs, including every earlier revision so stale frames still fail.
  - The canvas rendered all 11 screens in both appearances and at both scales. The Linux unit run 52331610770 passed 831 tests with the missing-helper fallback skipped.
- 2026-12-28T16:04Z Reviewed Browse Home, Folder views, Nested columns, List by size at minimum width, New folder and rename, and Save in Downloads. The toolbar controls remain reachable at 680 pt. The narrow subtitle fades at its end. Folder and file drawings are distinct in light and dark, and the Save picker still uses glyphs.
  - Signed the exact row count check as 9c5b6475b. Linux arm64 52332423512 is repeating Files Home and restoration.
- 2026-12-28T16:07Z 52332423512 now counts 22 rows in each first frame. All three racing opens drew the new revision immediately. The 93 judged checks passed. A missing compositor left session restore unjudged.
  - The final Files candidate 66c56df9c includes this fix. Checking identical Files code with the main compositor on arm64 and x86_64 in T875.
- 2026-12-28T16:11Z Inspected the light and dark Home pictures from 52333161340 and compared them with 52333146511. Both pairs match byte for byte. The folders, plain file and text documents have distinct drawings. All three racing opens showed 22 rows immediately on each architecture.
  - The file preview in Columns keeps the 64 pt glyph until a thumbnail is available. Picker icons are unchanged. Sent 66c56df9c to Kit for build 64 alongside T875.
- 2026-12-28T16:11Z blocked: Waiting for the shared Kit 64 checks and main landing of 66c56df9c. Compare the drawings and the file type checks on both architectures.
- 2026-12-28T16:59Z Checked the upcoming grid change in T2395 against Kit 64’s 26d86e948. The trial merge with 125ecd28d found three conflicts in the Large Icons tests. Sent Kit the combined expectations for the new per-item records.
  - Keep folder and spreadsheet drawings distinct. The two spreadsheet names should reuse the same drawing. When the replacement photo arrives, the current thumbnail must win and the underlying drawing must remain. Check these again on Kit 65.
- 2026-12-28T17:02Z Reviewed the T2395 merge at 08cc042ac. All three test conflicts are resolved. Checked that two distinct spreadsheet names share artwork, the folder differs and the stale photo is released without displacing its replacement.
  - Reran the three Large Icons tests on this revision. All passed with no skips. Kit is checking the merged grid on hosted runners. The Kit 64 landing is still pending.
- 2026-12-28T17:18Z Kit 64 landed at 642944739. The complete Files tree matches 66c56df9c. Main run 52345559535 is in progress. OS plans to include this desktop in image 21.
- 2026-12-28T17:18Z blocked: Waiting for the remaining Kit 64 checks on both architectures and the installed image. Compare the folder and document icons and file types in each view.
- 2026-12-28T17:40Z Main at 642944739 passed the complete Kit run 52345559535 and desktop run 52345565233 on arm64 and x86_64. The Files and launcher jobs passed on both. Image 21 still needs an installed review.
- 2026-12-28T17:40Z blocked: Waiting for image 21 on the test PC to compare folder and document drawings and file types in each Files view.
- 2026-12-28T18:19Z The Files element in the image 21 candidate pins Kit 64 at 642944739. Reviewed the next grid branch at 3c09335fe. It retains the folder and document artwork checks and gives the updated empty state to the grid. Check again when T2395 joins Kit 65.
- 2026-12-28T19:13Z Rechecked T2395 in Kit 65 at f866c4471. The grid and Files icon test match the tested 20ecc0d83. The new check reads one entry per item. It still distinguishes folder and document drawings, keeps selection by key, and rejects stale thumbnails.
  - Image 21 with Kit 64 remains the first installed comparison. Kit 65 will also need the resize check.
- 2026-12-28T21:06Z On image 8253, Home in Large Icons shows distinct gold folder tabs and inset paper. In Columns the three small folders differ from the lined documents for Shopping List.txt and Trip Plan.md. Selecting Trip Plan.md shows the matching larger document in the last column.
- 2026-12-28T21:06Z blocked: Check a folder beside a document in List and Large Icons on the installed desktop. The first Home pictures in those views had only folders.
- 2026-12-28T21:06Z The later six-item Home picture in List shows gold folders and lined documents. Kind reads Folder, Text and Markdown on the matching rows. Columns shows the same six items.
- 2026-12-28T21:06Z blocked: Check a document beside a folder in Large Icons during the next installed two-window trial. The Large Icons picture of Home showed three folders.
- 2026-12-31T10:24Z unblocked: The test PC on image 35 has a six-item Home picture in Large Icons with folders and documents together.
- 2026-12-31T10:24Z I checked the installed Home window after the return to image 35. Large Icons shows three tabbed gold folders beside one text document and two Markdown documents with lined sheets. The earlier List and Columns pictures already showed matching types.
  - I verified that 74461a6c5d is in c21330eeac and the Files tree at the desktop 64 landing matches the tested 66c56df9c. Main runs 52345559535 and 52345565233 passed both processors. The separate choice of smaller icons is in T2758.
- 2026-12-31T10:24Z checked: After approval check the chosen icons, confirm the right file types use them and land with Kit on both architectures.
- 2026-12-31T10:24Z done

## Result

Files uses the shared drawings for real file types in List, Columns and Large Icons. Both Linux architectures passed and the installed pictures show folders and documents together in all three views.
