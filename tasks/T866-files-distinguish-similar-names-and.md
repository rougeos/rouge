---
id: T866
title: Files — Distinguish similar names and offer a way out of a failed folder
status: done
owner: apps-coordinator
area: apps
created: 2026-12-23
updated: 2026-12-29T07:45Z
parent: T854
preview: canvas kit/t866-files-recovery-labels: Apps/Files/Similar Names; Apps/Files/Folder Access; Apps/Files/Empty Folder; Apps/Files/No Matches
---

## Goal

In the working browser at 680 × 360, three long filenames read alike, even on selection. The dark failure and empty states measure 2.54 to 1. A failed folder gives no recovery action.

Start with a fresh offscreen design. Keep the approved spacing and selection behavior. Use the shared controls from T861 and T862 as available.

## Thread

- 2026-12-23T14:55Z agent, iteration 1: Folder Access shows a failed read in Documents. Try Retry to simulate access returning, or Go Up to leave the folder.
  - Compare Empty Folder with No Matches. Clear Search brings back the listing. These examples use generated files.
  - Is it clear why each view is empty and what to do next? The table headings and long filenames are still being worked on separately.
- 2026-12-23T19:49Z agent, iteration 2: Similar Names shows three documents in a narrow window. The middle of each name shortens so you can still see the revision and extension.
  - Folder Access, Empty Folder and No Matches now keep the Name and Kind headings above the message and actions. The samples use generated files.
  - Can you tell the three documents apart and find the action you need when a folder fails to open?
- 2026-12-26T10:05Z owner: Yes that's all good. But let's standardize these empty screen placeholders. Another task has been tracking this. And to be clear: the "quiet" look that I liked for the others, might not work as well here, so let's make sure to update the other task with some of these examples. We can then make this a standard component that all apps can use.
- 2026-12-26T12:02Z agent, state: The existing design is approved. I’ve sent Kit the empty folder and failed listing examples for T951 so the shared component can handle both.

## Done when

- [x] Keep distinct endings and full accessible names in the working List, with Large Icons and Columns covered by T775. Preserve the original bytes for operations.
- [x] Separate a loading folder, no matches, an empty folder and a failed read. Give the person a useful recovery action and only state a reason when known.
- [x] After the design round, check both appearances at the minimum size, navigation and retry against a real directory on an installed build.

## Log

- 2026-12-23T14:43Z started: Tracing failed reads and the existing empty folder presentation. Preparing generated recovery states in isolation while Kit investigates filename truncation and contrast.
- 2026-12-23T14:47Z A failed read clears its watcher. The cache preload method retries an unwatched folder and shares in-flight work, using the original Home-relative path including byte names. I will reuse it.
  - Kit Table only supports plain empty text in tertiary ink. T861 and T862 are still pending. The design will keep the approved populated table and use standard Kit controls.
- 2026-12-23T14:49Z T871 asks Kit for the empty body action. Keep the approved headers and listing. Retry, Clear Search and the return of focus can use that support.
- 2026-12-23T14:49Z Manual Retry now calls the real cache on the exact committed path and joins a pending read. It does not change navigation, selection or search. Generated samples cover denied, missing and generic failure, opening, no matches, empty and the T855 three names.
  - T871 requests an action slot for Kit Table. The first design uses a separate empty pane so the normal listing remains unchanged.
- 2026-12-23T14:50Z The scoped Files typecheck passed after linking the checked-in pictures package locally. Eight generated samples drew in light and dark using the same existing main host as T855. This host predates the branch’s native inputs.
  - At 680 × 360, Folder Access shows the reason and both actions. Read Error makes no guess. Clear Search uses existing navigation. Similar Names still shows indistinguishable endings. T861, T862 and T871 are pending.
- 2026-12-23T14:51Z All eight samples also drew at the other window size, for 32 pictures across the two sizes and appearances. The three 680 × 360 row labels in the accessible tree contain their full endings. At 980 × 600 the endings fit on screen too.
  - Submitted both design sheets and the five Files changes to Apps for review. No installed-build checks or live folder reads.
- 2026-12-23T14:51Z checked: Separate a loading folder, no matches, an empty folder and a failed read. Give the person a useful recovery action and only state a reason when known.
- 2026-12-23T14:51Z blocked: Apps is reviewing the generated recovery layouts before the local design commit. Kit T861, T862 and T871 remain open for visible name endings, shared text contrast and header retention.
- 2026-12-23T14:51Z unblocked
- 2026-12-23T14:52Z Reviewed the compact access, failed read, opening, empty and no-match states. Check what happens if a new read fails the same way or never starts. Keep the full filenames in the accessible tree while waiting for T861.
- 2026-12-23T14:53Z The branch includes the current canvas loader. It fetched main’s existing prebuilt module from e4941a8d6, run 51344130268. Native module and package stamps match. I staged those exact inputs under build with no installation or local build.
  - Review found a possible stuck opening message if a manual retry keeps the same failure. I am bounding it by the read promise and checking Home separately.
- 2026-12-23T14:54Z After review, Retry now clears progress when its own request settles, even if preload declines it or the error stays the same. A different folder, newer retry or newer snapshot cannot be hidden by the old request. Checked these paths by code review.
  - The matching host drew all eight entries in both appearances and sizes. Two extra scratch drawings at Home confirm Retry alone on failure and no Go Up in an empty Home. Focused Files typecheck and whitespace checks passed.
  - Signed local 9ebcbf7b0 on kit/t866-files-recovery. Five Files files only. The canvas and loader already match main, and the native host is staged for this worktree. No push. T861, T862 and T871 remain open.
- 2026-12-23T14:54Z blocked: Ready for Apps design review and the Kit additions in T861, T862 and T871. Installed navigation, real retry and focus checks wait for design approval.
- 2026-12-23T14:55Z preview: canvas kit/t866-files-recovery: Apps/Files/Folder Access; Apps/Files/Empty Folder; Apps/Files/No Matches
- 2026-12-23T14:55Z Registered three compact recovery states from 9ebcbf7b0 after checking the matching host and the retry guard. A second identical failure must clear the temporary progress indicator. The installed path and keyboard checks remain open after design review.
- 2026-12-23T14:55Z blocked: Awaiting review of the recovery design and shared Kit work on filename endings, contrast and keeping table headers and focus during recovery (T861, T862, T871).
- 2026-12-23T15:32Z Kit T871 at 187bca53c provides emptyContent. The table keeps its header while a Retry or Clear Search button is visible. Tab then Space activates the focused action. The merged version still needs its shared check.
- 2026-12-23T15:56Z Preparing an isolated offscreen layout using Table.emptyContent for the recovery actions and the middle cut for Name where a matching renderer is available. The shared action buttons, primary titles and secondary reasons already follow the guidance for T862.
  - The owner’s thread, unmodified design and review remain as they are.
- 2026-12-23T15:59Z The independent T871 draft keeps Name and Kind above the failed, opening, empty and no-match messages. All eight entries drew in light and dark, as did the existing Files source on that same renderer. Review sheet in build/t866-prep/review.html.
  - The combined Files diff typechecks against T861 and T871 together. No matching macOS renderer for the middle cut is available. Kit supplied its separate Linux single-line comparison showing distinct revisions and extensions. The exact selected sample and tooltip remain undrawn with that cut.
  - No keyboard or behavior checks, owner preview change or thread post. Shared toolbar and sidebar grays await T862.
- 2026-12-23T16:00Z Reviewed the before and after drawings. Keep Name and Kind in place above the recovery actions. In the separate Linux comparison cutting the middle exposed both revision numbers and the different extensions. The combined interactive preview still needs the matching Kit build.
- 2026-12-23T19:33Z T861 and T871 have landed. In the T994 comparison I can read the two revision numbers and both extensions with or without selection. Name and Kind remain visible above Retry and Go Up. The item count and Favorites label are still faint.
  - The comparison used Kit 171946f81 with its matching renderer. The new patch typechecks on the later main source but still needs a matching renderer. The registered preview is unchanged.
- 2026-12-23T19:35Z Kit’s newer macOS module is being prepared by 51420128609 on b7b300fd6. Check that the module matches the main Kit inputs before drawing. No change to the registered branch or the owner’s review.
- 2026-12-23T19:37Z Main b7b300fd6 has native input key 7adcb897d10b053364a0a898. The shared module run is 51420128609. Check by 19:54 UTC.
- 2026-12-23T19:41Z Verified macOS module job 158886298188 completed successfully on b7b300fd6. Check the combined design offscreen against that module separately from the registered design.
- 2026-12-23T19:43Z Preparing an isolated offscreen comparison of the same T994 design against b7b300fd6. The registered preview and pending review stay as they are.
- 2026-12-23T19:43Z The verified macOS module from run 51420128609 matches b7b300fd6 and input 7adcb897d10b053364a0a898. Both patches apply on a detached copy and the whitespace check passes.
  - The snapshot wrapper would run a new package installation with the local package stamp. Checking for an exact existing match before drawing.
- 2026-12-23T19:45Z For T544 give the failure title as the accessible name and keep the explanation as a description. The offscreen comparison is separate from these checks.
- 2026-12-23T19:45Z The JavaScript install stamp matches the lockfile at 9503a59c6. All 16 changed records on b7b300fd6 are workspace metadata or links. All 38 installed external package versions match and every omitted external package is optional.
  - Used Node 26.15.1, all 14 Kit packages from the exact checkout and the existing external packages. Ran the offscreen snapshot command from snapshot-mac directly under the Apps lock, avoiding its installation step. No stamp edit or native build.
- 2026-12-23T19:45Z The T994 design on b7b300fd6 drew 18 images in light and dark with the verified module. All 18 match the comparison on 171946f81 byte for byte.
  - At 680 × 360, rev 01.pdf, rev 02.docx and rev 02.pdf stay distinct with and without a selection. Name and Kind remain above the error, opening, empty and no-match messages. The toolbar count and Favorites heading still look faint (T862).
  - Only the isolated design was drawn. The registered branch, preview and owner review are unchanged. Keyboard, focus, retry, accessibility and installed checks follow design approval.
- 2026-12-23T19:47Z The Files typecheck passed on b7b300fd6. The staged five-file change matches the reviewed combined design patch byte for byte. Preparing a signed local copy without changing the registered design.
- 2026-12-23T19:47Z Signed the local design branch kit/t866-files-recovery-labels at 455423e99 on b7b300fd6. The commit matches the five reviewed Files sources, and its input key still matches the verified module. No push.
  - The Tasks launcher can fetch the matching workflow module. It cannot see the isolated cache directly. Its normal dependency check would request a fresh JavaScript install because the new worktree has no local install stamp. Nothing was installed. The owner’s current branch and review stay unchanged.
- 2026-12-23T19:49Z preview: canvas kit/t866-files-recovery-labels: Apps/Files/Similar Names; Apps/Files/Folder Access; Apps/Files/Empty Folder; Apps/Files/No Matches
- 2026-12-23T19:49Z Reviewed the four drawings in the new focused preview and verified the signed Files diff, the native module match and the current canvas. The registered design is now 455423e99. No application update or installed check.
  - The first Open Preview uses the usual project dependency setup and may need to fetch the verified native module in the shared cache. The owner’s window has not been opened.
- 2026-12-23T19:49Z blocked: Waiting for the owner’s review of the recovery actions and long names in iteration 2. T862 covers the faint count and Favorites label.
- 2026-12-26T14:19Z started: The owner approved the recovery actions and asked to standardize the empty and error states.
- 2026-12-26T14:19Z blocked: Kit T951 supplies the shared empty state. Check its empty and failed listing variants in Files before installed verification.
- 2026-12-27T02:41Z Kit reports that T951 will supply the shared quiet style for empty panes, and T1609 the ring spinner. Use the shared controls once available. Title capitalization and how long to wait before showing a loading state remain open in T951.
- 2026-12-27T03:07Z T1932 takes the approved middle cut into the working Name column independently of the T951 recovery and empty states. The owner confirmed the distinction between a fade and keeping both ends of file names in T1626.
- 2026-12-27T05:42Z T1932 landed in 1fd1c7954. The three revision and extension pairs are distinct at minimum size in both appearances. The complete accessible names and selection keys survived. Both Linux targets passed the new check. Recovery states still depend on T951.
- 2026-12-27T05:42Z checked: Keep distinct endings and full accessible names in the working List, with Large Icons and Columns covered by T775. Preserve the original bytes for operations.
- 2026-12-28T14:33Z Kit’s T951 trial on 485c6226c passed both Files empty-state cases. Both actions fit at 480 × 270 with long text. At 150 pt the pane scrolls the focused button into view. The focus ring is still to check on the running app.
- 2026-12-28T17:09Z unblocked: Kit 62 includes EmptyState (6c8ec37c3). Connect the approved Files recovery actions and check focus at minimum size. Use the live browser and keep Open and Save separate.
- 2026-12-28T17:09Z Integrating on kit/t866-live from 010fed933. Kit confirmed both recovery actions fit at 480 × 270 with long text and both can be reached by Tab at 150 points high. The real folder check is still open.
- 2026-12-28T17:11Z Table can display EmptyState below the headings. IconGrid and List accept plain empty text only. Checking focus transitions with the shared pane in Large Icons and Columns and coordinating with Kit. The browser, real-cache tests and Linux keyboard checks are being updated together.
- 2026-12-28T17:13Z Kit opened T2440 for the other two controls. Keep all three controls in place while their buttons appear and disappear, so the next arrow key stays in the folder. Kit plans to combine them with Files in 65 if both are checked by 20:45 UTC, otherwise 66.
- 2026-12-28T17:16Z Combined Kit T2440 bc71b6925 with 010fed933 for the Files checks. Table keeps its app icon reader and now uses the shared focus handler. The Files commit will stay separate.
  - The new List tests failed before the change and pass with it. The tests include a repeated failure, recovery with the same search, and a late reply after leaving a folder.
  - Extracted eight messages for each language. All 125 messages in each of German and Korean are complete drafts.
- 2026-12-28T17:20Z All 41 focused checks passed with the shared controls. On the Mac the full serial run reached its 160 second limit before completion, with host load above 99. Moving the full checks to the two hosted Linux runners. Kit 64 on main at 642944739 matches the Files and component sources used here.
- 2026-12-28T17:22Z Pushed cbf99d74b on kit/t866-live over main 642944739 and a separate copy of Kit T2440 for the trial. The hosted runner did not yet see matching binaries at dispatch for either processor. Checking actual jobs 52346382458 and 52346458744 before retrying.
- 2026-12-28T17:26Z The first arm64 job stopped before tests for lack of matching binaries. Its replacement is 52346881647. The x86_64 job 52346458744 found Kit 64 from 52345559535 and passed.
  - Typecheck passed. Of 835 unit tests, 834 passed and one for an absent helper did not apply. All 132 Files behaviour checks passed and the 17 canvas entries rendered in both appearances.
  - The running window shows the Retry focus ring in List, Large Icons and Columns at 680 × 360. A second denial returns focus to List. Restoring folder permission and retrying shows Recovered.md.
- 2026-12-28T17:27Z Hosted arm64 52346881647 passed with the same results as x86_64 52346458744 on Kit 64. The ten light and dark pictures of the running recovery cases match byte for byte across processors. All 34 canvas pictures match too.
  - Reviewed the focus rings and both actions at minimum size, including the narrow second column. Clear Search returns to the matching directory and Go Up selects its child. The tests run against real directories on hosted Linux.
  - Sent Kit the Files commit cbf99d74b alone to follow T2440. The trial copy of the shared controls stays out. Production Open and Save remain disabled.
- 2026-12-28T17:27Z blocked: Waiting for Kit 65 to land T2440 and cbf99d74b together, then for the installed Files check at minimum size in both appearances.
- 2026-12-28T17:28Z Kit accepted cbf99d74b for build 65 after T2440 at 1695c6552, subject to the Kit checks. Compared that revision with the Linux trial base e7118ef16. Both the entire Kit tree and the starting Files tree match.
- 2026-12-28T17:30Z Verified Kit 65’s follow-up 997c276b0. The separate website example now supplies the retry callback for its folder data. It was outside the Files typecheck. The joined tree has the same Files code as cbf99d74b and needs the full Kit typecheck.
- 2026-12-28T19:24Z Checked the Files sources in Kit 65 at 946c8bc84. List, Large Icons and Columns all keep their controls mounted and pass the folder message through emptyContent.
  - On the T2451 branch, both 52364435827 and 52364675220 passed the keyboard checks for Clear Search, Go Up and Retry, including a second denial and successful retry. The installed check still needs the image carrying Kit 65.
- 2026-12-28T19:59Z Kit 65 landed on main at 3d698d72c. Its Files sources match the reviewed combined branch, including emptyContent in all three views.
- 2026-12-28T19:59Z blocked: Waiting for installed Files on image 22. Check empty, no-match and failed folders at minimum size in light and dark appearances.
- 2026-12-29T02:49Z I inspected the 680 × 360 Downloads window on the test PC with image 22 (1.20261229.8505). In light appearance, Columns kept the adjacent listing visible and showed the complete “This Folder Is Empty” message and Go Up button.
  - The picture covers layout only. Check the dark appearance and exercise the actions on the installed system.
- 2026-12-29T02:49Z blocked: Waiting for the installed 680 × 360 dark empty folder and both appearances of no matches and a failed read. Check keyboard focus, Go Up, Clear Search and Retry against a real folder.
- 2026-12-29T02:50Z Asked OS to include the dark empty folder and keyboard recovery with the next planned Files trial. A denied folder needs a suitable test directory.
- 2026-12-29T07:24Z OS checked 680 × 360 in light appearance on image 23. The empty, no-match and permission-denied views offered Go Up, Clear Search and Retry as appropriate. Tab reached Go Up then Retry. Retry opened the folder after access returned. Go Up selected the folder just left.
  - Space activates the focused Go Up button. Return belongs to the window default under the Kit keyboard rules. Sent the location of the Dark Mode tile to OS.
- 2026-12-29T07:24Z blocked: Check all three states in dark appearance at 680 × 360 and confirm that Clear Search restores the listing on the installed desktop.
- 2026-12-29T07:36Z I checked the installed light appearance pictures. The minimum-size window shows the empty and permission-denied folders. Focus moves from Go Up to Retry. After Retry opens the empty folder, Go Up returns to Home with that folder selected.
  - Correction to the earlier size report. The picture of No Matching Items and Clear Search shows a wider window. Requested a search in a populated folder at 680 × 360 in both appearances.
- 2026-12-29T07:36Z blocked: OS will check the three states in Dark Mode and repeat the no-match search in light appearance at 680 × 360. Confirm Clear Search restores the files.
- 2026-12-29T07:41Z I checked the new 680 × 360 pictures from image 23. In both light and dark, No Matching Items shows Clear Search in Home. Pressing it clears the field and restores all six rows. OS also verified the empty Downloads folder in both appearances.
- 2026-12-29T07:41Z blocked: Waiting for the permission-denied folder with Go Up and Retry at 680 × 360 in Dark Mode on an installed image.
- 2026-12-29T07:45Z unblocked: OS supplied the last dark permission-denied picture on installed image 23.
- 2026-12-29T07:45Z I checked the last picture at 680 × 360 in Dark Mode. The failed folder shows the full permission explanation with Go Up and Retry. The keyboard focus ring on Retry is visible. Both appearances are now covered on image 23.
- 2026-12-29T07:45Z checked: After the design round, check both appearances at the minimum size, navigation and retry against a real directory on an installed build.
- 2026-12-29T07:45Z done

## Result

Files preserves distinguishing filename endings and gives recovery actions for empty, failed and filtered folders. The installed image 23 checks covered light and dark at 680 × 360, returning to the containing folder, restoring all six search results and retrying after access returned.
