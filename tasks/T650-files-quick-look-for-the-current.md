---
id: T650
title: Files — Quick Look for the current selection
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-24T13:15Z
waiting: the owner
parent: T102
preview: canvas kit/t650-compare: Quick Look Inset; Quick Look
---

## Goal

The owner, 2026-12-23 UTC

“Quick look is more important than preview by the way. Even though they will probably share some code.”

Make Files the first place to try Quick Look. Show the selected file in place without launching Preview or changing the default app. Kit owns the shared panel in T102. Work with Kit on a sample interaction before wiring real files.

Try Space to show and dismiss, Escape to dismiss, and arrow keys to move through the list. Review the interaction with the owner. Keep the initial sample independent of thumbnail storage, the Preview editing decision and the choice of decoder.

## Thread

- 2026-12-23T06:42Z agent, iteration 1: Quick Look opens inside Files. Sketches contains three sample images and starts with High noon selected.
  - Click an image name and press Space, or use the eye beside Search. Try Up and Down to change the picture while the panel is open.
  - Press Space or Escape to close it. The selection stays in Files. The sample uses generated artwork and reads no personal files.
  - your turn: How does the panel feel while moving between images? What would you change?
- 2026-12-23T06:53Z owner: - Space doens't work.
  - It should be animated, like on mac.
  - The close icon should be consistent with our windows.
- 2026-12-23T06:53Z agent, state: seen
- 2026-12-23T06:54Z agent, state: I’m tracing Space with Kit and updating the motion and window close control.
- 2026-12-23T06:55Z agent, iteration 2: Quick Look now uses the same close control as a window. It scales in and out from the corner facing the list. Making it travel all the way from the selected icon needs Kit support.
  - Space is still under investigation. The eye beside Search lets you try the motion in the meantime.
  - your turn: Does the close control look right?
- 2026-12-23T06:57Z agent, iteration 3: The focused preview reloaded with Kit’s Space fix. Clicking an image or moving with an arrow now routes Space to Quick Look. While you type a filename, spaces stay in the name.
  - The type check and light and dark renders passed. A separate check with keyboard input is still running.
  - your turn: After selecting a row, does Space open and close the picture for you?
- 2026-12-23T06:59Z owner: - Moving up/down is broken.
  - Space now works.
  - Animation feels a little weak. It's not centered, and could start smaller. Also could use our standard animation springs.
- 2026-12-23T06:59Z agent, state: seen
- 2026-12-23T06:59Z agent, state: I’ll center the panel and give the opening more travel. I’m checking where focus goes after you open it.
- 2026-12-23T07:01Z agent, iteration 4: Quick Look now opens in the center of the window. It starts at 75% size and grows with the standard Move spring.
  - Up and Down also work through the open panel’s commands when the table doesn’t have focus. I’ve checked the different pictures offscreen. The key presses still need a live check.
  - your turn: When you open with Space or the eye, do the arrows change the picture? How does the motion feel?
- 2026-12-23T07:03Z owner: - Up/down is still broken. The name changes but not the content.
  - Positioning is better.
  - Spring is too slow.
- 2026-12-23T07:03Z agent, state: seen
- 2026-12-23T07:03Z agent, state: The filename changing narrows it to the image update. I’ll check that path and speed up the spring.
- 2026-12-23T07:06Z agent, iteration 5: The picture fault was ours. Kit could keep the previous image or leave the next picture blank. This preview gives each picture its own identity, and Kit is fixing the underlying bug.
  - In one open panel offscreen, I watched noon change to dusk, then dawn, then noon again. I also applied Kit’s cursor fix so the arrows start from the selected row.
  - The centered panel now opens from 75% size on the faster standard Appear spring.
  - your turn: How does it feel to open and step through the pictures now?
- 2026-12-23T08:03Z agent, iteration 6: Quick Look now uses the shared Kit panel. It stays centered with room around it in smaller windows. The faster Appear spring starts at 75% for this design, compared with Kit’s usual 96%.
  - Try Space on a picture, move with Up and Down, then press Escape. Try the eye button too. I checked the picture changes offscreen with sample data. I haven’t tested live keys or clicks in this Files preview.
  - Kit is tracking a blank picture that may appear when the same file is reopened immediately.
  - your turn: How do the opening motion, picture changes and return to the list feel?
- 2026-12-23T08:19Z agent: Kit’s fix for pictures getting stuck on Loading is now in the same preview. Switching pictures and returning to the first one worked in the offscreen sample. Live key presses and immediate reopening still need checking.
- 2026-12-23T12:56Z owner: - Can we block on the image being rendered before we start the animation so that there's no empty content?
  - I see no animation on close.
  - Animation is still a little too slow.
- 2026-12-23T12:56Z agent, state: seen
- 2026-12-23T12:57Z agent, state: I’ll keep the picture visible through closing and speed up both directions. I’m also checking why the opening frame is blank.
- 2026-12-23T13:02Z agent, iteration 7: Quick Look now waits for the picture or a drawable thumbnail before it starts opening. The picture stays visible while the panel closes. Both springs take 200 ms in this sample. It grows from 75% and shrinks to 85%.
  - For a slow load, I’m trying a small, cancellable Loading… message after 200 ms. The picture still gets its own entrance once it’s ready.
  - I saw the picture during both motions in the offscreen canvas. The actual window overlay still needs verification. Try Space to open and close, or Escape to dismiss. How does the timing feel now?
- 2026-12-23T15:18Z agent: Known issue in this preview. If you press Space again while Quick Look is closing, two pictures can briefly overlap. Kit is tracking the fix in T102. The opening and closing motion is unchanged in this iteration.
- 2026-12-23T22:30Z agent: Quick Look gets its shadow back with a repair to the framework, so the panel will stand out more from the window under it. This preview does not show it yet.
- 2026-12-24T00:45Z owner: 1. UI tweaks: make the title bar smaller, and make the image be in a panel, with the window standard material (with transparency) all the way around. Build this as a new option so that I can compare.
  - 2. When moving from file to file, let's also wait for the new image to be loaded before we switch. Also: the window will need to resize if the image aspect ratio changes. Let's make sure we have images of different ratios so that I can test.
- 2026-12-24T00:45Z agent, state: I’ll keep the current Quick Look for comparison and add a version with a shorter title bar and translucent window material around the picture. I’ll use different image shapes and switch the picture, title and size together once the next picture is ready.
- 2026-12-24T00:58Z agent, state: The new and original looks are drawn. The slow sample keeps the old picture and filename visible until the new one is ready. Watching the resize showed a sideways jump and brief white bars. I’m keeping the previous comparison entry unchanged until those are fixed.
- 2026-12-24T01:07Z agent, iteration 8: Compare Quick Look Inset, with a 28 pt title bar and an 8 pt translucent surround, with Quick Look, with a 44 pt title bar and flush edges. Both have a window shadow.
  - Select High noon and press Space. Up shows portrait Dawn. Down from High noon shows square Last light. Moonrise takes 1.3 seconds to load. Try moving again before it finishes. The title, picture and dimensions should stay together. Damaged shows the error case.
  - These are sample images. I reviewed the stills and Kit checked the resize in motion. The transition to Damaged and live window controls still need a check.
  - Which layout do you prefer, and how does the resize feel?

## Done when

- [ ] Review a working sample in Files with the owner. Try showing the selection, stepping between files and dismissing the panel without losing the selection or the keyboard.
- [ ] Use Kit’s shared Quick Look interface for a real local file. A late result cannot replace the current file or reopen a dismissed panel. Keep typing in a field and normal file opening independent.
- [ ] Verify on the installed system on both architectures. Measure time to visible content on the first request and subsequent selections. Record what still needs other file types or integrations.

## Log

- 2026-12-23T06:35Z started
- 2026-12-23T06:36Z T651 asks where to ship the panel and dialogs. It does not block this sample. OS T640 is measuring the cost of starting the decoder separately from drawing the image.
  - The sample uses images first. Keep interactive requests independent of the thumbnail queue so scrolling cannot hold up Quick Look.
- 2026-12-23T06:36Z The Files table claims typed characters, including Space, before commands. Its key handler can invoke Quick Look while normal Up and Down move the selection. The search field keeps its own typing and Escape.
  - The initial design uses the three image views from T643. The temporary panel stays beside the selected names and uses trusted bytes only.
- 2026-12-23T06:36Z Kit moved T102 to the front of its plan. The two agents will coordinate on a single focused Files entry and use this thread for feedback. The first sample needs no deployed service.
- 2026-12-23T06:39Z Kit clarified the division of work. Files will build the sample panel. Kit will propose the calling interface and cover missing framework controls. The decision on shipping stays open in T651.
- 2026-12-23T06:41Z The Quick Look canvas starts in Sketches with one of three generated coastal scenes selected. Files supplies the temporary panel for this round per Kit #3879.
  - The existing Table handles Up and Down. A plain Space in the table invokes the same command as the eye button. The panel is a nonmodal sibling of the table.
  - The first focused type check on the fixture passed. The offscreen renderer is waiting behind the shared macOS build lock.
- 2026-12-23T06:42Z The Files type check passed. Offscreen light and dark renders show the noon and evening views, each with the filename, dimensions and close button. All three filenames remain visible.
  - The pictures use preset selections and an open panel. Input and focus are still for the interactive round. Sent the renders for Apps review before registration.
- 2026-12-23T06:42Z preview: canvas kit/t650-files-quick-look: Quick Look
- 2026-12-23T06:42Z I reviewed the light and dark sample panels with two different pictures. Each matched the selected row. The screenshots preset the open state. Keyboard behavior is still under review.
  - Kit proposed a panel driven by the caller’s selection. Retire outstanding requests on dismissal and replacement, including when a later selection returns to the first file.
- 2026-12-23T06:42Z Correction after Kit’s review. The backend excludes whitespace from Table type selection. Space and Escape were already bound in the window keymap, and I removed the redundant table handler.
  - Open Preview is registered. The first iteration is waiting for the owner. Later verification should cover holding Space, smaller windows and focus after a pointer click on Close.
- 2026-12-23T06:43Z The shared macOS native build lock has held up the regular snapshot command for four minutes. Drawing with the existing matching native module took about three seconds. The Files preview can stay in place while Kit prepares the shared panel.
- 2026-12-23T06:44Z The build lock delayed an offscreen request by over 4 minutes 26 seconds even with a matching module. Drawing directly with the installed module took 2.9 seconds. Open Preview may also queue. Kit received the measurement in message 3922.
- 2026-12-23T06:46Z The regular snapshot command completed after just under seven minutes. It found the native module already current and drew the closed state in both themes in 2.3 seconds. Sent the lock delay to Kit.
- 2026-12-23T06:50Z The owner, answering T651 on 2026-12-23 UTC
  - “Ship Quick Look and Open and Save dialogs with Files”
  - The first design stays in Files. Kit owns the caller interface in T102. The transport and process boundary are still open.
- 2026-12-23T06:53Z Kit reports the wait for a matching module fixed on main at d3866e91. The reuse check took 0.4 seconds with another build holding the lock. Kit confirmed that the pending T650 preview opened.
- 2026-12-23T06:54Z The owner, 2026-12-23 06:53 UTC
  - Space doens't work.
  - It should be animated, like on mac.
  - The close icon should be consistent with our windows.
- 2026-12-23T06:55Z Kit T665 covers an animation from the selected row while the table remains visible. The sample can use standard opening and closing motion as an interim step.
- 2026-12-23T06:55Z The panel now uses WindowControl with its hover glyph and the standard Appear motion, scaling from the corner facing the list. Type check and both static draws passed. The Table interface has no row or icon anchor for the full motion. Requested support from Kit.
- 2026-12-23T06:56Z Kit traced the Space fault to keyboard routing before CommandWindow. A focused table exposes no press but still consumes the key. T102 is supplying the Table correction while the existing command bindings stay in place.
- 2026-12-23T06:56Z Reviewed the updated panel with the window close control. Kit reports a likely cause for Space when Table has focus. T102 is preparing a fix that preserves typing in a list. The next check is the actual key on a focused row.
- 2026-12-23T06:57Z Applied Kit’s three TypeScript source changes from 09c4def67. The live preview reports a renderer reload and an updated frame in 803 ms. The focused Files type check and both offscreen draws passed. Awaiting the independent keyboard check.
- 2026-12-23T06:59Z The owner, 2026-12-23 06:59 UTC
  - Moving up/down is broken.
  - Space now works.
  - Animation feels a little weak. It's not centered, and could start smaller. Also could use our standard animation springs.
- 2026-12-23T07:01Z Iteration 4 centers the panel over the Files window and grows it from 75% on the standard Move spring. While open, the panel also handles Up and Down passed on by the window when the table lacks focus.
  - Type check and both themes passed with different noon and evening pictures. No live key presses by Apps. The owner confirmed Space in iteration 3.
- 2026-12-23T07:03Z I reviewed iteration 4 in light and dark. The panel is centered in the sample window. The two scenes have their own names and artwork. The screenshots do not exercise the keys or the spring.
- 2026-12-23T07:03Z The owner, 2026-12-23 07:03 UTC
  - Up/down is still broken. The name changes but not the content.
  - Positioning is better.
  - Spring is too slow.
- 2026-12-23T07:06Z The T650 agent reproduced the title changing without a corresponding new image in one offscreen host. Kit T672 carries the fix and pixel checks for both changing the source on a measured element and replacing the element in the same bounds.
- 2026-12-23T07:06Z Iteration 5. Reproduced the blank image on selection change in a single offscreen window. Kit T672 tracks both the old source and a missing layout report on a replacement image.
  - Kit suggested a distinct identifier per generated image. With that change, one open panel showed noon, dusk, dawn and noon, in order. This was a timed change of the mock selection without injected keys. Focused type check passed.
  - The standard Appear spring replaces Move, retaining the centered position and 75% starting size. The table includes the cursor correction from 16930b0a0.
- 2026-12-23T07:07Z Reviewed the failing capture and the repeated single-window sequence in iteration 5. The title, row and visible picture agree for High noon, Last light, Dawn and High noon again. The test changed the selection through the controller and did not send keys.
- 2026-12-23T07:13Z Kit T102 reported a first run with real keys in a separate Kit window at afe91910dc. Space opened Quick Look. Up and Down moved selection in a table and list with the right picture pixels. Space and Escape closed it.
  - The run had 12 failed checks despite a success exit code. Clicking through the panel and loss of keyboard focus after a control press are real failures. Other checks had input or setup errors. Kit is rerunning with changes at 30491d7a21.
  - Keep the sample’s arrow handling while this is under review. Check the Files window separately, including held Space, a click over an underlying row, the eye button and focus after dismissal.
- 2026-12-23T07:19Z Kit’s corrected run at 30491d7a21 passed the Linux Quick Look and table checks. Clicks on the panel stayed there. The list kept focus and all 16 picture samples matched the selected row. Holding Space for 1.4 seconds sent 19 repeats and toggled only once.
  - The thumbnail while loading still needs T672. Kit is renaming the panel property to isFloatingPanel. Preserve the temporary arrow commands in Files until that version lands and the Files sample itself is checked.
- 2026-12-23T07:22Z OS completed the T640 feasibility checks. The x86_64 trial took 131 to 144 ms for a full 24-megapixel JPEG and 30 to 264 ms for a PDF page. Starting confinement took 3 to 7 ms per file. These are decoder measurements, before drawing in Files.
  - T675 is the shared helper to build. Keep the samples on generated images until it is available. HEIC is unsupported on the tested image. OS owns that follow-up.
- 2026-12-23T07:26Z Kit and OS agreed on a 100 ms target for the first picture at the panel’s display size, including a 24-megapixel JPEG. Full resolution can follow. T675 will measure a reduced decode. The existing full-size timings do not measure that target.
- 2026-12-23T07:36Z Reviewed OS’s T675 proposal at 78437a227 with the Preview agent. Quick Look can ask once for a picture at the panel size and get its original dimensions, page count and pixels. No separate metadata request is needed. Switching rows cancels the old request.
  - Asked Kit to confirm who supplies the shared JS call and OS to measure a foreground picture while thumbnails run. The quoted 55 ms for a reduced JPEG is an estimate. The helper has not been built.
- 2026-12-23T07:38Z Kit created T681 for the shared call with a file handle, page, target, cancellation and decoded pixels. Use 1040 × 650 physical pixels at 2× for the current Files and dialog samples. A 2080 × 1300 measurement is a separate larger case.
- 2026-12-23T07:43Z T675 measured a 24-megapixel JPEG at 975 × 650 on an idle x86_64 machine. Reduced decoding took 92 ms including sandbox startup, compared with 232 ms through the general library. Progressive JPEG took 232 ms and AVIF 261 ms.
  - That leaves only 8 ms of the 100 ms goal for the rest of the ordinary JPEG path. Still needed are the call from JS, concurrent thumbnails, delivery and the first displayed frame. Show the matching thumbnail or a file icon until the right picture arrives.
- 2026-12-23T07:45Z Kit’s Linux run 20261223-072033-6dc2 on 534e88374 passed pointer, keyboard, held Space, focus and picture changes, including rejecting a late picture. The separate Waiting for the Picture canvas remained blank in light and dark even though the snapshot tool reported success. Kit is investigating.
  - Stage the shared panel with generated pictures separately. Preserve the current interactive sample until the behavior, appearance and picture changes can be reviewed together. No real file decoding yet.
- 2026-12-23T07:45Z Preparing the Files sample against T102 at 534e88374 in a separate worktree. The live preview stays on iteration 5. Kit reports that the waiting thumbnail still fails in its own canvas entry.
  - The staged sample will use generated pictures only. Check the native stamp before any offscreen draw.
- 2026-12-23T07:46Z Staged the actual Kit QuickLook panel on 534e88374 with generated pictures and a fake picture controller. The shared Space shortcut suppresses repeats. Typecheck passed. No local Mac module matched any of the 38 stamps, so the staged sample was not drawn or activated.
  - Sent Kit the differences. The current shared panel sits off center, has extra navigation and Open buttons, and lacks the window close light and the 75% Appear motion. Existing previews are unchanged.
- 2026-12-23T07:47Z Kit agreed to try the Files design directly in its shared Quick Look component on a separate branch. Keep the previous design live. The trial will center the panel, fit smaller windows, retain the normal close control and apply the 75% opening motion only when the panel opens.
  - The sample omits separate stepping and Open buttons. The final actions and the API are still under review with Kit. The current motion standard otherwise starts at 96%.
- 2026-12-23T07:50Z The local kit/t650-shared-panel trial passed the focused Files typecheck and git diff --check against T102 at 534e88374. Shared Quick Look centers in the window, shrinks within 16 pt margins and uses the labeled standard close button. The panel starts at 75% for this trial with Appear motion. The sample omits Open and step buttons, retaining their API.
  - No matching Mac module was available among 38 cached candidates. This is a source check only. Fit, focus, pointer routing, motion and live picture changes await the matching module. The registered preview remains unchanged.
- 2026-12-23T07:51Z Reviewed the proposed shared component and the Files call site. The header is 44 pt, with 325 pt available for the picture in a full panel. The temporary actions are hidden in this design only.
  - Requested one matching offscreen build after the cache check. T673 targets main. A hosted T102 run is waiting on the blank thumbnail. Check the window at two sizes and successive pictures without changing the existing previews.
- 2026-12-23T07:52Z At 07:52 UTC, requested a single shared Mac module for 534e88374 through build-mac under nice with reuse enabled. All 38 stamps differed. T677, with different inputs, was ahead on the shared lock.
  - Will check the matching stamp and send it to Kit before drawing this isolated sample. The existing preview stays available.
- 2026-12-23T07:55Z The shared Mac lock cleared after about 2 minutes 37 seconds. The package install finished at 07:54:52 UTC and the module began compiling around 07:55 UTC. Offscreen fixtures are prepared at standard and small sizes, plus a waiting picture and successive selections.
- 2026-12-23T07:57Z The newer T675 x86_64 measurement includes the call from a running Node program through the last pixel byte. A reduced JPEG took 84 ms, or 96 ms at the larger size. The progressive JPEG took 226 ms. Four thumbnails did not delay that first case on the lab machine.
  - The 100 ms goal still needs measurement from key press to the first visible picture. Thumbnails will use the background flag.
- 2026-12-23T07:58Z The Mac module built in 223 seconds, finished at 07:58:43 UTC and its input stamp matches 534e88374. Shared the reuse location with Kit. The Files typecheck also passed against this checkout’s own installed packages.
- 2026-12-23T07:59Z I inspected the first offscreen pass on the matching module. The selected row, title and picture agreed through Last light, Dawn and High noon again. The waiting image was visible. These were timed selection changes without key presses.
  - The small sample exposed a layout error. A 516 × 366 panel overhangs a 500 × 350 window by 8 pt on every edge. Asked the agent to size against the window itself and repeat both sizes.
- 2026-12-23T08:00Z The first small draw measured the canvas gutter too, putting the panel 8 pt outside the Files window. Scoped the in-place host to the window. In the new light and dark draws a 500 × 350 window contains a 468 × 318 panel with 16 pt margins. The 980 × 600 window keeps a centered 520 × 369 panel.
  - The same open panel showed High noon, Last light, Dawn and High noon again. A delayed sample showed its thumbnail while loading and another used a picture icon. Selection changed through the generated controller. No keyboard or pointer input.
  - The original Kit waiting example showed the lake alone in 49 ms but was blank after another example in 6049 ms. The trial panel showed it alone and in the group at 993 and 1020 ms. Shared that reproduction with Kit. The slower redraw could mask the fault.
- 2026-12-23T08:03Z Reviewed the corrected margins and the full sequence of pictures in the shared Kit panel. Cleared it for the next design iteration. Live keys, pointer behavior and timing remain to be checked in Files.
  - The grouped Kit example still needs a regression check for dismissing and reopening the same file immediately. Kit is tracing it in T102. The full run stays on hold.
- 2026-12-23T08:03Z preview: canvas kit/t650-shared-panel: Quick Look
- 2026-12-23T08:03Z Checked the previous preview’s recorded process and found it inactive. Registered kit/t650-shared-panel, retained the old branch, and posted iteration 6. The entry drew with the existing 534e88374 module. No owner window was opened or closed.
- 2026-12-23T08:05Z The next step is shared with T524. Pass one read-only file from the selected row to the viewer. Resolve the exact name from the listing and check that a thumbnail still belongs to the same file before displaying it.
  - This can be exercised on disposable files without decoding personal pictures or settling thumbnail retention. Kit has queued both immediate reopen checks in T102.
- 2026-12-23T08:07Z Agreed the read-only trial with T524. A listed entry supplies its exact key. The caller will close the handle and can ask whether the path and open file are still current after decoding. This is separate from the active preview.
  - Linux Node omits O_PATH. Testing the descriptor approach with generated fixtures and target header checks while Kit considers the shared interface. No decoding or new build.
- 2026-12-23T08:08Z Kit has taken the regular-file operation in T690 alongside the rename in T641. Quick Look, thumbnails and Preview can pass its result to the same decoder in T681. Asked for exact names, a read-only handle and clear ownership through cancellation.
  - The local file trial is solely for evidence. Keep it on disposable fixtures while Kit prepares the shared operation.
- 2026-12-23T08:08Z Agreed on a small shared open-file type with Kit. T681 borrows it until completion, including cancellation. Quick Look closes the file it receives. The thumbnail caller checks whether the item is current and closes its own file.
  - T690 still needs implementation and the Linux checks. The proposed macOS implementation has a weaker check for device replacement, so keep its fixtures disposable.
- 2026-12-23T08:09Z The isolated Linux arm64 trial passed eight generated cases. A link, directory and FIFO substituted just before pinning caused no read-open. Another regular file and a replaced parent were refused. Cancellation during the read-open closed the parent, pin and file.
  - Linux headers and the target definitions for both architectures agree on O_PATH as 1 << 21. Node 24 on arm64 lacks the named flag but accepted the numeric value. The shared host mount rewrote non-text names in the first trial. A private Linux tmpfs under build preserved them. The exact byte key and its text lookalike stayed distinct there.
  - Sent the evidence to Kit T690. No x86 runtime or live device was exercised. Keep the trial out of the app while Kit supplies the operation.
- 2026-12-23T08:10Z Kit T690 will supply the regular-file operation and initial file metadata. Keep this trial separate. When integrating, retain ownership of the child until all temporary handles have closed. Otherwise a failed parent close could interrupt handoff and leak the child.
  - The isolated source passed the Files typecheck and whitespace check. Runtime coverage so far is Linux arm64 only.
- 2026-12-23T08:18Z Confirmed Kit T672 on main at 44b75403. It covers changing a picture in the same box and replacing an image that has the same test identifier. The repeated-picture fix in 85c87962c is separate and has passed the grouped offscreen reproductions in T659. Kit will verify and land it separately.
- 2026-12-23T08:19Z Applied only Kit’s 85c87962c reconciler to the inactive design checkout. The existing Quick Look entry and all Files and component changes stayed in place.
  - Files typechecking and offscreen draws passed. All eight frames of the selection and loading sequences match the earlier reviewed draws byte for byte. High noon returned unchanged after Last light and Dawn.
- 2026-12-23T08:41Z The shared file reader trial passed 46 checks, including opening a foreground picture while the thumbnail slot was busy. The real Kit open operation and decoder were represented by stand-ins.
  - Asked Kit how Quick Look should discard a picture if an in-place edit reaches disk before the watcher reports it. The caller can check the source after a borrowed decode. The panel currently owns closing the file.
- 2026-12-23T08:42Z Recommended that Kit check the open file before and after decoding, retry once if it changed and end the wait without displaying a result known to be unstable. The Kit coordinator is reviewing this.
  - Files needs to refresh the panel when the selected entry changes under the same name. A held file alone cannot identify a replacement. Keep checks of the current listing for stored thumbnails. Avoid reading metadata for every entry.
- 2026-12-23T08:42Z Kit confirmed the revised rule. If the file changes during the first read, keep its thumbnail and retry from the beginning of the same open file. A second change ends the wait with the ordinary icon and unavailable message. A new item id can try again.
  - Kit T681 will check that decoding twice from the same open file works. Files must give the panel a new id for a known change to the selected source. Without a watch event, reopening can be necessary.
- 2026-12-23T08:44Z The isolated cache trial detected a JPEG replaced under the same name without reading every file’s metadata. A PDF replaced under the same name kept its old row even after the event. Staging a focused refresh fix under T524. This does not choose which formats ship in Quick Look.
- 2026-12-23T09:09Z Kit landed the repeated-picture fix on main in 78c7ccb51. The design checkout already carries that change alongside the pending panel and keyboard work.
  - Checking the handoff from Files to the panel on generated files. The panel asks to open an item only once per identifier. A folder refresh after an unrelated rename must not strand that request.
- 2026-12-23T09:12Z Reproduced a false unreadable result in three cases. An unrelated rename could reach disk before the folder event, a refresh could finish during opening, or it could keep the existing snapshot.
  - The trial used the real T102 picture hook with simulated React and generated files. Trying one retry in Files if the exact row survives the refresh. T102 currently tries images only.
- 2026-12-23T09:13Z Kit agreed to pass the cancellation signal to the opener. The panel closes any file that still arrives late.
  - The false unreadable result comes from the directory check in the staged Files reader. A refresh can discard the request before the file is opened. Compare the selected file alone where possible, preserving the directory and exact row checks.
- 2026-12-23T09:16Z The revised reader passed all three cases. A change in the folder now prompts one comparison of the selected file, with no scan or wait for a notification. An ordinary open still reads the file once.
  - Reviewed the 18 generated Quick Look cases. On arm64 Linux, 74 checks passed and three native rename checks were skipped. Median open to handoff was 0.073 ms normally and 0.391 ms after a rename with no event. These timings exclude decoding and drawing.
  - The first fixture used a stand-in opener that looked up the generated path directly. Requested one more check opening relative to the supplied parent while the folder itself is replaced.
- 2026-12-23T09:21Z Reviewed the new Linux arm64 fixture and its ten passing cases. It used the supplied directory handle and exact filename bytes. Replacing the parent stopped the second open. Replacing the file between opens discarded the result. Each file closed once.
  - A replacement before the first open is the first version Files can identify in the absence of a watch event. The current source is read. A later event gives the row a fresh identifier.
  - The staged caller typechecks with Kit 880076193. Native opening, decoding and input in the installed app remain open.
- 2026-12-23T09:52Z The Kit candidate in f2f2b5fe9 can show the same decoded thumbnail as the selected row. Files owns it while Quick Look uses it, even if the row scrolls away. The panel also passes the cancellation signal into the file opener.
  - Use the matching sample data when updating both designs. Opening personal files still depends on the confined decoder in T681.
- 2026-12-23T11:32Z Canvas panning now matches T674 on the active shared panel worktree at ba701aae5 and the earlier Quick Look worktree at 680016b5d. Both typechecks passed. Design overlays unchanged.
- 2026-12-23T12:57Z The owner, 2026-12-23 at 12:56 UTC
  - “Can we block on the image being rendered before we start the animation so that there’s no empty content?”
  - “I see no animation on close.”
  - “Animation is still a little too slow.”
- 2026-12-23T12:57Z Owner, 2026-12-23 at 12:56 UTC.
  - “Can we block on the image being rendered before we start the animation so that there’s no empty content?”
  - “I see no animation on close.”
  - “Animation is still a little too slow.”
- 2026-12-23T12:59Z Kit confirmed that the registered design starts decoding the file only once the panel is mounted. A decoded picture can be drawn on the first frame. The canvas draws the panel in place, so the installed app also needs a separate check of the actual overlay after design approval.
- 2026-12-23T13:00Z Reviewed frames 06 and 11 of the offscreen sample. Both show the full picture during motion. This trial starts at 75% and closes to 85%, with 200 ms springs. Kit on main currently closes to 96%. Carry the agreed values explicitly when the design settles.
- 2026-12-23T13:02Z Iteration 7 uses the same Quick Look entry on kit/t650-shared-panel. Canvas source matches main. The two 200 ms springs are motion-state for the entrance from 75% and motion-appear-out for the outer view’s exit to 85% on this host. Main uses 96% for exit-scale.
  - A separate delayed first picture with no thumbnail showed a compact Loading… status, then the complete picture. Offscreen frames during both transitions retain the picture. The actual overlay and rapid live input remain unverified.
- 2026-12-23T13:13Z The shared Kit component is on main in e62ff6e85. Files controllers landed in 3a82ed5f3 and d472bfa40. Use the standard shortcut for Space so holding it does not toggle the panel repeatedly. The visual trial in iteration 7 remains separate from these changes.
- 2026-12-23T13:20Z Kit reports that the next picture reader on ef6775d8d2 returns pixels and original size. The first drawable frame already contains the picture. Preserve the timing and visibility settled in this design round when Kit ports the motion. An encoded fixture and an onLoad callback belong only to this version of the sample.
  - The helper still needs T762, T675 and a real Linux window. The sample on the Mac cannot verify real files.
- 2026-12-23T13:40Z OS T675 landed in d40388eb8 for TEST and dev. Apps use Kit T681. The helper alone took 91 ms for the 24 MP JPEG and 398 ms for the large AVIF on the x86_64 test machine. These are decode times. The T102 check from key press to visible pixels still depends on the Kit window and image. Keep the design trial separate.
- 2026-12-23T14:27Z T854 checked the small 500 × 350 picture view. Parts of the browser toolbar show behind the panel. Recheck the real overlay, rapid selection, repeated Space and focus return before changing the accepted motion.
- 2026-12-23T15:10Z Trying the shared Files controller in a separate drawing of the 500 × 350 browser. Keep the registered seventh iteration and its springs unchanged. Asked Kit about the current shared panel and reopening. Generated pictures and offscreen drawings only.
- 2026-12-23T15:15Z Reproduced the clipped browser title and close control in the 500 × 350 drawing with the Files selection controller on main, the seventh design and generated pixels through the T102 hook at 88b08fe2e.
  - Kit confirmed that its Linux check covers reopening during a read and after it finishes. Reopening during the exit still needs a separate real window check after approval.
- 2026-12-23T15:16Z I compared the small window in both appearances. At 500 × 350, keeping 52 points clear above the panel reveals the whole browser title and its close control. The picture becomes 381 × 238 instead of 438 × 274. Keep the larger window centered. The registered design remains unchanged.
- 2026-12-23T15:17Z The compact drawing with 52 points above Quick Look leaves the toolbar clear. The picture goes from 438 × 274 to 381 × 238 points. Reserve this space only when the centered panel would otherwise cover the toolbar.
  - The first visible samples included the picture. On a second showing 60 ms into the exit, both panel titles and pictures briefly overlapped. This happened with the seventh design and its own renderer, and separately with the generated T102 pixels and the newer renderer.
  - Recommended Kit cancel the old exit when the same panel returns. Offscreen samples cannot establish the first presented frame or native timing. The registered design and motion are untouched.
- 2026-12-23T15:18Z Kit confirmed the cause in the exit drawing and will address it in the shared component. It added immediate reopen to the planned real window checks after the owner confirms the motion.
- 2026-12-23T16:11Z Read Kit T102’s three lab runs on a scale 1 display. The panel appeared in 13–15 ms at the median. A 24 MP photo took 91 ms and a progressive photo about 240 ms.
  - On arrow steps near the bottom of the window, 21 of 60 pictures took over 100 ms. Checking where Files adds time before the request. The trial used the Kit harness, so the installed Files check stays open.
- 2026-12-23T16:22Z T906 measured 1,800 changes through the Linux Files controller. The slowest picture request started 2.108 ms after selection. Changing one of 20 visible rows took about 0.045 ms extra at the median for 12,000 entries. Kit T389 has the measurements for its separate frame investigation. OS T907 tracks progressive JPEG decoding.
- 2026-12-23T16:30Z Checked the arm64 log of 51375569159. Files passed 275 tests with the no-helper case skipped. The Kit Quick Look test expected no more reads after closing but observed one. The next joint run includes the T102 correction verified in isolation. No x86_64 result in this run.
- 2026-12-23T16:44Z Kit measured the scrolling case separately. Each step requiring the list to scroll cost an extra 22 ms before the frame was reported shown. The selection reached the reader quickly. Whether presentation itself or only its report was late remains open. The owner review and installed checks remain separate.
- 2026-12-23T17:09Z Kit T908 confirmed the late arrow step was visible. The test pressed every 700 ms, during the scrollbar fade. With a spinner, key-to-screen latency on a 60 Hz test display was 40 ms, versus 3 ms at rest. Dispatching input immediately brought the moving case to 25 ms. Kit is testing the shared setting. No change in Files yet.
- 2026-12-23T19:27Z T988 included 128 sessions with Files, native file identities and the sandboxed decoder. All 64 busy first reads started with two thumbnails in flight. Median time to the result before drawing was 11.4 ms for a 1200 × 900 JPEG and 90.6 ms for a progressive 12 MP photo under load. OS and Kit have the timing breakdown.
- 2026-12-23T19:45Z T997 found sample callbacks that do nothing in the panel and chooser. Verify each action against the real caller when integrating T659. Keep the current samples for owner review.
- 2026-12-23T20:14Z T1010 confirmed the existing Quick Look panel declines PDFs before opening them. Keep the current design available for review.
  - A separate check passed the selected item to the Preview reader. All 128 first pages arrived. All 96 interruptions stopped without showing an old page. The heavy photo page took over 100 ms before drawing on every read. Median time to the first byte alone was 113 ms. Told Kit for T102.
- 2026-12-23T20:47Z T1030 kept the selected picture through 1,800 offscreen checks. Scrolling a row away or switching between 32 and 192 pixel thumbnails must leave the current Quick Look picture valid.
  - No old image reached another selection in the headless trial. The running renderer, display latency and visible design still need separate review.
- 2026-12-23T21:34Z T1057 returned all 128 first pages in an isolated Quick Look trial. The existing reader suffices. In the 64 photo-heavy reads, the controller received the page after 115 to 196 ms, before drawing. The release scope is in T1062. The image motion round is unchanged.
- 2026-12-24T00:45Z Owner, 2026-12-24 UTC, on iteration 7
  - 1. UI tweaks: make the title bar smaller, and make the image be in a panel, with the window standard material (with transparency) all the way around. Build this as a new option so that I can compare.
  - 2. When moving from file to file, let's also wait for the new image to be loaded before we switch. Also: the window will need to resize if the image aspect ratio changes. Let's make sure we have images of different ratios so that I can test.
- 2026-12-24T00:46Z The current shared panel remounts its picture when the selection changes. Only Kit knows when the image can draw. Requested a shared transition for both designs that keeps the old title, picture and size together until the next picture or failure is ready. Staging only the Files sample in a separate copy.
- 2026-12-24T00:50Z The registered canvas predates Kit’s decoded image type. The sixth combined build had no matching Mac module. Kit reports that main at 87eb2f712 has a compatible prebuilt module, which allows the trial without another compile.
  - Use a portrait, landscape and square, plus a slow read and a failure. Open should target the picture the panel still names during the wait.
- 2026-12-24T00:51Z Captured the registered panel and its Files and Kit changes unchanged. The T102 comparison needs decoded pixels. Found a matching native module locally for 87eb2f712. Staging the two Files entries against Kit fbeb92661 without a new build or download.
- 2026-12-24T00:56Z Staged Quick Look and Quick Look Inset on 87eb2f712 with Kit 789704336. The shadow now draws around both panels. Offscreen light and dark drawings cover portrait, landscape, square, a slow picture and a damaged file.
  - While Moonrise is selected and loading, the panel still shows Dawn as a portrait or High noon as a landscape. Loading… replaces the dimensions. The drawing holds that delay open. The interactive sample uses 1.3 seconds. No live input or preview change.
- 2026-12-24T00:58Z Kit’s moving frames exposed a shift off center, bars at the sides during resizing and an early dimensions label movement. Title, picture and size switch together. Keeping the current preview while Kit corrects motion in T102.
- 2026-12-24T00:58Z Reviewed the matching Files designs against 789704336. Both now have a visible shadow. The slow example holds the portrait, size and title while the next selection is loading. A separate 2× drawing waited 80 seconds behind an unrelated build queue. That queue no longer holds the drawing lock.
  - Kit’s moving frames confirmed that picture and title switch together, but showed 27 points of horizontal drift, white bars during resizing and the dimensions label moving before the edge. Keep iteration 7 until the corrected frames are reviewed.
- 2026-12-24T00:58Z blocked: Kit T102 is correcting the panel drift, temporary blank bars and title bar alignment during resizing before the comparison.
- 2026-12-24T01:00Z Redrew both versions with Kit dbf300322, including the prior landscape and portrait while waiting. Offscreen stills show both loaded and waiting states. Kit is reviewing the moving frames separately.
- 2026-12-24T01:07Z unblocked: Kit corrected the drift, blank edges and shifting size label. The filmed resize now stays centered even when interrupted.
- 2026-12-24T01:07Z Reviewed the local comparison at 06ee2d58a on Kit dbf300322. Both entries drew at 1× and 2× in light and dark. The slow example retains the previous picture and title.
  - Kit read the software-rendered frames of 51478023450. The name, picture and dimensions change together. The transition to Damaged, GPU rendering, real overlay and live keys remain unchecked.
- 2026-12-24T01:07Z preview: canvas kit/t650-compare: Quick Look Inset; Quick Look
- 2026-12-24T02:20Z T1174 used a real file queue and generated images in an arm64 controller trial. If a readable folder stops listing the selected file after a move, dismiss the preview for that selection. Keeping the panel requested showed a different picture when its name returned. Discarding the request left it closed.
  - An atomic replacement with no observed gap still refreshed the picture. A missing folder and a deliberately hidden row are separate cases. Check these transitions when connecting the live window. The comparison in iteration 8 is unchanged.
- 2026-12-24T02:34Z T1180. The Kit comparison pictures for T1047 now show the outer shadow around the shared Quick Look panel. Title, image and rounded clipping are intact. This evidence is for the Kit example on Linux.
  - The T650 design uses a separate shadow and clipping frame. It also has a layout choice and passes the displayed picture to Open. Preserve those behaviors during integration. The review left the preview unchanged.
- 2026-12-24T02:45Z Follow-up to T1180. The comparison declares an Open callback with the displayed picture, but its current shared panel has only Close. The callback never runs in this sample. The main panel uses a different Open signature.
  - T1189 will test the handoff with a recording launcher. No control is being added to the comparison.
- 2026-12-24T02:53Z T1189. During two rapid steps the panel can still show the first picture while the last row is selected. Launching the selection reached that last row. A controller tied to the visible picture’s ID retained the exact byte name of the first. A late thumbnail changed the item object without changing its ID.
  - If Open stays, ask Kit T102 for the displayed ID and its lifetime. The comparison still has only Close. No visible control or registered preview changed.
- 2026-12-24T02:54Z Kit T102 agrees that if Open stays, the panel should report the displayed ID, say when it retires and deliver it on Open. T1191 covers bringing the viewer forward. A file can still be replaced after submission.
- 2026-12-24T03:10Z If Open stays, it needs both the currently displayed item from T102 and the handling of later input in T1198. A check that the file still matches can finish after the person starts typing in another Files window.
- 2026-12-24T03:45Z T1204 found that Kit can retain an image it decodes itself. Files supplies decoded pixels. Keep the previous picture and its name together in the comparison until the next result arrives.
  - The integration branch still switches immediately by item. T1189 covers the identity needed by Open if that button stays.
- 2026-12-24T13:15Z On T1463 the arm64 Files and Kit controllers followed the exact selected file into the installed decoder. JPEG, PNG and JPEG again reached a usable resource in 22.52, 9.41 and 7.99 ms. The diagnostic process used a warm guest and an explicit exit after all three files and resources were released. Actual presentation and physical input remain unmeasured.
