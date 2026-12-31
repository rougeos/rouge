---
id: T1120
title: Preview — Animate zoom commands and follow two-finger gestures with Kit
status: done
owner: apps-coordinator
area: apps
created: 2026-12-23
updated: 2026-12-31T10:41Z
parent: T643
---

## Goal

Owner, 2026-12-23, in T643

Just one thing: let's animate the zoom in/out. And make sure we properly support 2 finger zoom and 2 finger pans in the zoomed image. These should be kit primitives.

Use the shared Kit work in T1118 for toolbar and keyboard zoom, pinch and two-axis pan. Preserve the approved layout and image scale. Keep zoom responsive with the picture already on screen while a sharper copy loads.

Keep this design round on T643. The first window and launch checks can continue separately in T910 and T844.

## Done when

- [x] Check the current viewer and sample with Kit. Give Kit a small example that starts in Fit, enters zoom, pans diagonally and zooms out. Keep the original picture point under the gesture where bounds allow.
- [x] Connect the shared primitive to Preview. Show the motion in T643 and record the owner’s feedback before writing checks. Keep Actual Size, Fit, page controls, keyboard shortcuts and recovery usable.
- [x] After approval check interruption, reduced motion, both axes and all edges. Count reads during a gesture. Check stale finishes and both Linux targets. Record real trackpad coverage and landing separately.

## Log

- 2026-12-23T23:56Z started
- 2026-12-23T23:57Z The sample and both app versions switch elements between Fit and manual zoom. Manual zoom computes a new center and scrolls after layout. Kit exposes raw zoom events and free scrolling, with the combined view still in T1118. Main hides the current image during a new read. T910 retains it only for same-image window refinement, excluding PDF. Preparing the consumer example for both paths.
- 2026-12-23T23:58Z Prepared a private call-site sketch and a centered 864 × 540 image example for Kit. The example specifies the expected pinch point, diagonal travel to the four edges, takeover during command motion, and one settled 2× detail request. PDF pages need fixed gutters and a fresh top position. The proposed interface is illustrative. No gesture implementation, live review or verification yet.
- 2026-12-23T23:59Z blocked: Waiting for the T1118 public view and sample branch before wiring the approved T643 layout. Apps has the consumer sketch for Kit review.
- 2026-12-23T23:59Z Agreed the proposed ZoomView consumer with Kit. Fit remains distinct from 100%. Small images open at 1 and an explicit Fit may enlarge them. The viewer uses the settled scale and its existing display scale for sharper pixels. A new page or document replaces the view even at the same size.
- 2026-12-23T23:59Z started
- 2026-12-23T23:59Z Kit and Apps agreed on ZoomView, its command target and settled state. Preparing isolated versions of the approved image, small image and PDF plus a larger image starting in Fit.
- 2026-12-24T00:00Z The four design-only sources use the agreed target(), zoomTo and onSettled interface. The 1440 × 900 original art starts in Fit. The small image starts at 100%. A page change mounts a fresh view, and a picture error disables scale commands without removing page navigation. No change to the registered sample or production recovery.
- 2026-12-24T00:00Z blocked: Waiting for Kit T1118 and its matching native module before installing the isolated canvas and reviewing motion with Apps.
- 2026-12-24T00:06Z started
- 2026-12-24T00:06Z Preparing a separate viewer draft against the revised T910 candidate while Kit prepares the shared view. No registered changes or verification runs.
- 2026-12-24T00:06Z The reconstructed T910 source hashes match the reviewed candidate. A detail read must distinguish a continuous visit from leaving and returning to the same PDF page while another read is pending. Keying requests to the current visit preserves the existing pinned file and release checks without reviving retired pixels.
- 2026-12-24T00:09Z The two-file product draft is ready for Apps review. Both base hashes also match c5cc982f3. Zoom commands enable reversal immediately while detail waits for settlement. Same-visit images and PDFs retain the current pixels during refinement. No registration, compilation, interaction checks or tests.
- 2026-12-24T00:09Z blocked: Awaiting Apps review and the T1118 Kit branch and module before any transfer or design round.
- 2026-12-24T00:15Z Compared the proposed Preview call sites with the first T1118 ZoomView in f83092d4c. The handle supports targeting the next step during motion. A settled callback gives the effective scale for Fit.
  - Review shrink during a pending higher-resolution read. A late failure could still replace the visible image even after the person returned to a size already available. Keep the existing file identity checks.
- 2026-12-24T00:15Z checked: Check the current viewer and sample with Kit. Give Kit a small example that starts in Fit, enters zoom, pans diagonally and zooms out. Keep the original picture point under the gesture where bounds allow.
- 2026-12-24T00:18Z started
- 2026-12-24T00:18Z Read ZoomView and the handle at 6c2f153c9. The handle reports the requested target even before the renderer applies it. Using it for page changes and command availability in both drafts. Reviewing how to retire a larger pending render when the displayed picture is enough.
- 2026-12-24T00:19Z Kit’s first implementation can skip a final callback when interrupted zoom returns exactly to its starting state. Sent a 100% to 300% to 100% example for T1118. The app also needs consistent precision for repeated steps such as 33%.
- 2026-12-24T00:20Z In both drafts, command stops compare at Kit’s returned precision and still send the original percentages. The toolbar can reverse immediately, and the next page takes the current Kit target including Fit. A smaller settlement covered by the displayed image now restores that completed request, retiring the pending larger read through normal cleanup. Source review only. Kit has the outstanding question about reporting an interrupted motion that returns exactly to the previous state.
- 2026-12-24T00:20Z blocked: Awaiting Apps review, Kit’s settlement response and matching native module before the shared design round.
- 2026-12-24T00:20Z Kit accepted one final onSettled for the last command, including a return to the same view. Its local change awaits hosted proof. This lets Preview clear the temporary toolbar target without another gesture listener or timer.
- 2026-12-24T00:20Z Kit accepted the command round trip. A series of commands should settle once after the final one, even when it returns to the last reported position. This change still needs a trial.
- 2026-12-24T00:22Z Reviewed the updated product draft efc3694c1 and the canvas call sites against the Kit control. The completed picture request is reused when shrinking can retire an enlargement. A failure delivered before the next settlement still uses normal recovery.
  - Kit f29ac6d43 includes final notification for a gesture as well as a command. The hosted result and matching native module remain pending. The approved layout stays in place.
- 2026-12-24T00:22Z blocked: Waiting on T1118 hosted motion proof and the matching native module for the Preview design. The initial app and canvas source review is complete.
- 2026-12-24T00:26Z In the hosted arm64 trial, the point under a synthetic pinch stayed within half a pixel at both display scales. The end of a pan failed to reach the app. Kit is checking the correction and a resize in T1118 before the Preview trial.
- 2026-12-24T00:34Z Kit T1118 reported a synthetic pinch within 0.032 pixel of its anchor at both scales, spring zoom, four corners and exactly one final result on a return to Fit. The next run checks the focused canvas and corrected trial expectations. A real trackpad still needs a check.
- 2026-12-24T00:36Z started: Staging the isolated design on the current Kit trial while leaving T643 on the approved layout. Only the callback description changed in the TypeScript component since review.
- 2026-12-24T00:36Z All four prepared source files match the reviewed draft in a separate kit/t1120-preview-motion worktree at d434b46a3. This draft uses the public shared control. No native build or registration change.
- 2026-12-24T00:36Z blocked: Waiting for Kit’s focused canvas trial and matching T1118 module. The original T643 preview remains in place.
- 2026-12-24T00:41Z Kit reports 56 of 56 hosted synthetic checks passed at d434b46a3 on arm64 in 51473902665, including gestures with the focused canvas itself zoomed. Awaiting the matching Mac build and an actual trackpad trial.
- 2026-12-24T00:52Z Kit’s first macOS trial built successfully. Simulated pan strokes reached all four corners and continued with momentum after lift. Zoom commands jumped straight to their targets. Kit is comparing the system motion setting on and off. The physical trackpad remains untested.
- 2026-12-24T00:57Z The second hosted Mac trial, 51476825689, explained the jump. Reduce Motion was enabled. With it off, commands animate and report the final position once. With it on, they jump. A physical pinch and the Mac preview still need the shared local module.
- 2026-12-24T01:06Z unblocked: Kit supplied the stamped native module from 51478091237. Drawing the motion sample on d434b46a3 now.
- 2026-12-24T01:07Z Confirmed the T1118 module from hosted run 51478091237 matches d434b46a3 with addon-inputs. Using an existing JavaScript workspace with the same package lock and a private copy of the stamped module. Drawing the four entries offscreen.
- 2026-12-24T01:08Z The 1× light and dark drawings include all four pictures. At 2× in light, the first group had blank mats for the two larger images. The second group restored Last light. Headland is still blank in light. Trying it alone, without changing the sample.
- 2026-12-24T01:09Z Drawing Headland on its own restored the light 2× image. Both appearances of all four entries are now available. Kit saw the same missed first picture without ZoomView. Retained the raw captures for comparison.
  - Focused canvas discovery finds all four titles once under Apps/Preview on kit/t1120-preview-motion. Main and branch canvas sources agree. No registration or window change. Pinch, two-axis pan and live zoom still need hands-on review.
- 2026-12-24T01:10Z Posted the shared control in T643 on local commit d796f537a. The branch keeps the sample pages separate from the shipping reader. Reviewed the restored 2× image and the four 1× examples. Waiting for motion feedback before verification.
- 2026-12-24T01:10Z blocked: Awaiting motion feedback in T643 before checking the full reader on both Linux targets.
- 2026-12-24T03:22Z Kit T1146 reproduced the missing first picture separately. Its hosted macOS comparison saw three blank first shots in 150 without the change and none in 150 with it. The comparison used Kit’s image examples.
  - The T643 preview still points to d796f537a. A physical pinch and end-to-end drawing with the repaired module remain open.
- 2026-12-26T11:57Z unblocked
- 2026-12-26T11:57Z Reopened for the December 26 feedback in T643. I am comparing the registered motion sample with current Kit and tracing first-party menu and shortcut wiring. No interactive verification before approval.
- 2026-12-26T12:00Z The registered motion example uses Kit d434b46a3. The local T1118 branch matches it and main does not yet contain ZoomView.
  - ZoomView changes the scroll extent at the start of a command or the end of a pinch. Only the picture animates. Preview already has four localized zoom commands and shortcuts but supplies no View menu.
- 2026-12-26T12:05Z Existing 1× and 2× drawings put the small picture and Fit in the right place at rest. Three saved Kit transitions reset the offset while the picture was still 1287 points wide in a 648 point viewport. All three ended correctly.
  - A forced return tagged as a pan can move an already fitted axis. For Headland, an offset of 960 returning to zero can shift the 904 point picture fully to the right. The exact input sequence still needs Kit’s trace.
  - Reuse the four existing commands in one localized View menu. A visible Kit menu is needed because the desktop bar currently shows only the app name. Sent the coordinator the source references and smallest example. No new input or design verification.
- 2026-12-26T12:05Z blocked: Waiting for the shared ZoomView centering and scrollbar follow-up in Kit and coordinator review of the View menu plan before changing the motion sample.
- 2026-12-26T12:45Z unblocked: Kit reproduced both motion faults and confirmed CommandMenuBar for the sample.
- 2026-12-26T12:45Z started: Add View to the four motion samples on a separate branch, reusing the current commands and shortcuts. Keep the registered preview in place.
- 2026-12-26T12:47Z The new branch starts at Kit e798fc9e3. Its canvas matches main and it contains both shared motion corrections. The local native module is still for the earlier d434b46a3.
  - I will draw the menu with that earlier Kit build in isolation until a matching module is available. Those drawings cannot show that the motion is fixed.
- 2026-12-26T12:50Z Preview type checking passed on e798fc9e3. The four examples drew at 1× and 2× in light and dark on the previous native build. View sits beside the zoom controls, preserving the document area.
  - An open menu hides the gallery advance control. Preparing an isolated drawing of that state. The matching native module still needs to come from Kit.
- 2026-12-26T12:53Z The local signed sample is 18b400313 on kit/t643-view-menu. Two files differ from the previous sample. The keymap and toolbar handlers stay shared, including Mod+0 for Zoom to Fit.
  - The four drawings and two private open-menu states use the earlier native module. The first light 2× PDF picture was blank twice. The page appeared after 0.6 s in a separate offscreen capture.
  - Kit T337 reserves the shortcut space for the checkmark. No change to Kit or production. Shared motion, actual menu actions and physical input remain unverified.
- 2026-12-26T12:53Z blocked: Awaiting the matching Kit T1118 Mac module for e798fc9e3 and coordinator review before changing the registered T643 sample.
- 2026-12-26T13:03Z The first Mac motion run 51950508534 uncovered a regression at the edge. With the scroll position 46 points beyond the edge, the picture moved only about 7. Kit withdrew e798fc9e3 before distributing a module. A replacement at 6b1856a6b is under test. Fit and 50% during an actual glide remain unverified on the Mac.
- 2026-12-26T13:03Z blocked: Awaiting the corrected T1118 motion module after Kit’s edge regression check. The existing T643 preview stays in place.
- 2026-12-26T13:28Z Kit’s corrected 6b1856a6b passed the arm64 Linux trial 51951555889 and Mac trial 51953372430. Kit measured at most half a point of drift on Fit and 50% during a glide. A physical pinch and one-axis-only pictures on Mac remain untried.
  - Signed local draft ce63b82ac uses precisely that Kit tree and the previously reviewed View menu. No matching canvas module was available at 13:28 UTC.
- 2026-12-26T13:31Z unblocked
- 2026-12-26T13:31Z The new module’s input stamp matched ce63b82ac. Scoped types passed. Redrew the four entries at 1× and 2× in both appearances and checked the compact and wide menus, centered postcard, lighthouse and PDF. The Mac trial did not simulate a pinch or a document that scrolls on just one axis.
- 2026-12-26T13:31Z blocked: Waiting on T643 iteration 7 for the physical trackpad comparison and on T1118 for the shared control.
- 2026-12-27T05:28Z unblocked: T1118 has the fast pinch corrections and 100% stop in 67cd5bdde. Integrating with the approved layout and View commands for the next T643 iteration.
- 2026-12-27T05:30Z I checked signed local preview bfa10d3b1 on Kit 67cd5bdde. The four motion examples are unchanged from the last review. The Mac module from 52061667195 matched the worktree. Scoped types and off-screen drawings passed at both scales in light and dark. The View menu still has all four commands.
  - Kit reports 40 Mac checks and separate simulated zoom cases on Linux. Those checks did not include a physical trackpad pinch. The fifth entry compares three strengths for the stop at 100%.
- 2026-12-27T05:30Z blocked: Waiting for the physical pinch comparison in T643 iteration 8 and the final shared control from Kit T1118.
- 2026-12-28T14:33Z unblocked
- 2026-12-28T14:33Z blocked: Iteration 8’s comparison ended when the owner rejected the 100% stop. Waiting for Kit’s T1118 trial with frame checks and a matching Mac module before reviewing the four Preview cases again.
- 2026-12-28T16:16Z unblocked: Checking the four existing Preview cases on Kit T1118 at ddc09b941, including T2336. Use the existing View commands and leave out the comparison of stop strengths.
- 2026-12-28T16:17Z Kit supplied the combined T1118 and T2336 branch at ddc09b941. Kit reports 67,522 frames checked across three seeds. The four existing Preview examples passed types at efbef34e1. The matching Mac module build is 52335006824.
- 2026-12-28T16:28Z T643 iteration 9 uses efbef34e1 with T1118 at ddc09b941. The four examples and their View menus passed offscreen review in light and dark at 1× and 2×. Zoom crosses 100% freely. J saves the last frames locally in this trial if the picture jumps.
- 2026-12-28T16:28Z blocked: Waiting for feedback on the physical gesture in T643 iteration 9 and the final Kit T1118 revision. Motion checks in the app follow approval.
- 2026-12-30T03:32Z unblocked: The owner reproduced the jump and reported zoom-in moving away from the pointer in T643 iteration 9.
- 2026-12-30T03:32Z T643 has the physical recording and the image source details. The large SVG stays fixed through all nine pinches. The existing bounds check misses a 384 pt change in the detail under the pointer when zooming out along the left edge.
  - Kit is comparing real pixels and pointer positions in T1118. Keep the shared movement there and retest the same Preview sample.
- 2026-12-30T03:32Z blocked: Waiting for T1118 to reproduce and repair the issue seen in T643 iteration 9 before the next Preview round.
- 2026-12-30T03:50Z T1118 matched 24 of 24 gestures by inspecting pixels. A fractional offset left the picture drawn inside the unscaled width after release. The next pinch picked up that shifted picture. Check image landmarks after lift and again at the next pinch. Outer bounds alone miss both failures.
- 2026-12-30T16:26Z assigned: apps-coordinator
- 2026-12-30T16:26Z unblocked: Desktop 81 includes the Kit zoom repair and T2749. The original lighthouse sample is back in T643 for iteration 10.
- 2026-12-30T16:26Z I checked the 347 captured frames from the macOS VM. During 76 pinch samples the sun stayed within 0.56 pixels per axis of the predicted position. It moved less than 0.6 pixels after release at both measured scales. Three pointer moves after idle left the image visible and unchanged.
  - The gestures were simulated. Fit used the inspection command. The physical trackpad, keyboard shortcuts and installed Linux checks remain open.
- 2026-12-30T16:26Z blocked: Waiting for feedback on the physical trackpad in T643 iteration 10. After approval, verify both Linux targets, motion interruption, reduced motion, zoom and pan at the edges, keyboard commands and document reads.
- 2026-12-30T22:19Z unblocked: The owner approved T643 iteration 10. Compare the approved branch with main and check live zoom coverage on Linux.
- 2026-12-30T22:19Z The owner in T643, 2026-12-30
  - “Yes, that works. Ship it!”
  - The Kit fix 0ff453ad14 is on main. The Preview app matches the approved desktop 81 branch at c0b80c9d85. I’m checking which Linux checks remain.
- 2026-12-30T22:20Z The renderer fix is on main. The approved lighthouse uses ZoomView in motion/preview.tsx. Preview’s document window in preview.tsx still uses a scroll view. Integrate the approved motion there before claiming an app result.
- 2026-12-30T22:24Z The document viewer now uses the approved zoom control locally on kit/t1120-zoom81. The first 26 reader checks passed with two native skips. Next verify one detail read after zoom settles and no read while panning.
- 2026-12-30T22:31Z I verified d7c751856c with the full Preview type, component and message checks. The unit run passed 30 tests with two native skips. They cover changing direction, keyboard zoom, retry, page turns, obsolete reads and refining once after a zoom settles.
  - The Preview tree is identical in 70974afd5f on kit/apps-transfer-zoom. Started gh-52853442342 on arm64 and gh-52853442713 on x86_64. The document window uses generated pages with a substitute reader. The packaged decoder is separate.
  - Check both trials by 22:45 UTC and run 52853406710 by 22:47 UTC.
- 2026-12-30T22:31Z blocked: Waiting for the two Linux motion trials and run 52853406710. T643 keeps the page sizing trial separate.
- 2026-12-30T22:33Z checked: Connect the shared primitive to Preview. Show the motion in T643 and record the owner’s feedback before writing checks. Keep Actual Size, Fit, page controls, keyboard shortcuts and recovery usable.
- 2026-12-30T22:33Z checked: After approval check interruption, reduced motion, both axes and all edges. Count reads during a gesture. Check stale finishes and both Linux targets. Record real trackpad coverage and landing separately.
- 2026-12-30T22:33Z Both Linux trials on 70974afd5f passed. I read the pictures, frame measurements and six reads on each processor. Each ran 31 unit checks with one absent-decoder case skipped. With generated pages in Preview’s real document window, the point under the pinch drifted 0.013 pixels or less over 23 frames. No read during the pinch. The previous page remained visible while one sharper image arrived.
  - Keyboard zoom, Fit interrupting Actual Size, all four edges and changing pages passed. Reduced motion took one step for each of Actual Size and Fit. The owner approved the separate trackpad example in T643 on December 30. The generated file reader and test window do not verify installed decoding, window chrome or grants.
- 2026-12-30T22:33Z blocked: Both live Linux checks passed. Waiting for run 52853406710 and the Apps landing with desktop 82. T643 keeps the page sizing trial separate.
- 2026-12-30T22:38Z I read run 52853406710 at 70974afd5f. Apps unit and screen checks passed on both architectures. Units took 7m32s on x86_64 and 7m19s on arm64. Screens took 6m11s and 4m51s respectively. The Apps run reused the built Kit files from main. Kit will signal when desktop 82 lands.
- 2026-12-30T22:38Z blocked: The combined run passed. Waiting for desktop 82 to land the Apps group. T643 and Kit T2816 cover the new PDF layout and navigation.
- 2026-12-30T22:49Z The combined Apps branch advanced to 219fab65c9 after run 52853406710 passed. Only Preview’s first-page sizing and related checks changed. I verified that the complete tree matches a13da7d885 from the two Linux trials. The new run has a deadline of 23:08 UTC. Desktop 82 lands first.
- 2026-12-30T22:49Z blocked: Waiting for the combined check at 219fab65c9 and desktop 82. Continuous PDF navigation follows in T643 with Kit T2816.
- 2026-12-30T22:59Z I read run 52856335493 on 219fab65c9. Both Apps unit jobs and both screen jobs passed on x86_64 and arm64. The longest was the x86_64 unit job at 8 minutes 55 seconds. This run covers the combined Files and Preview changes. Desktop 82 lands first.
- 2026-12-30T22:59Z blocked: Waiting for desktop 82 to land the combined Apps changes. T643 and Kit T2816 track the new PDF navigation.
- 2026-12-30T23:25Z blocked: The zoom checks passed and desktop 82 is on main. The combined Files and Preview branch still needs the T1689 correction and fresh checks on both processors.
- 2026-12-31T10:41Z unblocked: Preview landed separately from the Files transfer notice. I checked the actual desktop 85 sources rather than the earlier combined branch.
- 2026-12-31T10:41Z On main, a74b588579 in desktop 85 at 68952adf92 contains the Preview tree tested at 3e83a5b1a8. I checked that the image window and the PDF reader both use ZoomView. The image window keeps the old pixels until the new scale settles.
  - I rechecked the logs for arm64 52887576221 and x86_64 52887591660. Both passed keyboard zoom from a pending target, no reads during motion, one read after enlargement, no extra read when panning and rejection of stale results. Each had 40 passes and one skip. The two unit jobs in 52937040054 passed. Its separate x86_64 menu check is repeating.
  - The owner approved the physical trackpad example in T643. The Linux gestures were simulated. The installed read-only document trial belongs to T643 and T844. No transfer notice or older zoom branch needs to go into Preview.
- 2026-12-31T10:41Z done

## Result

Preview uses the shared zoom and pan control for images and PDFs. Zoom commands animate and an enlargement requests sharper pixels after the motion ends. The change landed with desktop 85. Installed document opening remains in T643.
