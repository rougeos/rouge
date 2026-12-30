---
id: T643
title: Preview — First image and PDF viewing window
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-23
updated: 2026-12-30T22:23Z
blocked: Waiting for review of the portrait and landscape opening sizes in iteration 11. T1120 continues with the approved zoom behavior. Installed image, PDF and unreadable-file checks remain.
waiting: the owner
parent: T103
preview: canvas kit/t643-zoom81: Apps/Preview/Read a PDF; Apps/Preview/Read a landscape PDF; Apps/Preview/View a large image in Fit; Apps/Preview/View an image; Apps/Preview/View a small image
priority: high
---

## Goal

Show a local picture and a multipage PDF in the second first-party app. The initial design uses sample content and ordinary Kit controls for zoom, fit and page navigation.

Keep the viewing path useful whatever the editing decision in T103. Reuse the image work with Files and Quick Look. Take new storage, decoding and delivery choices to the owner.

## Thread

- 2026-12-23T06:28Z agent, iteration 1: Preview has two sample windows. View an image opens a coastal illustration. Read a PDF shows a three-page print proof.
  - Try Actual Size, zoom in and out, then use the corners button to fit the whole picture. The arrows beside the PDF title turn pages.
  - With the document focused, ⌘+ and ⌘− zoom, ⌘1 shows actual size, ⌘0 fits, and Page Up or Page Down turns pages.
  - These are sample pages only. Opening your files will come later.
  - your turn: How do the toolbar, page controls and space around the picture feel?
- 2026-12-23T07:00Z owner: Looking good. But we might need 1 or 2 more pixels between title and subtitle in the standard window layout. Let's test changing the base control.
  - Also, I think the default should be that the window opens at the exact size of the image, except for content under the window min size (in which case we see space around).
- 2026-12-23T07:00Z agent, state: seen
- 2026-12-23T07:01Z agent, state: Sizing the window around the image and trying a small image at the window minimum. The shared title spacing request has gone to Kit.
- 2026-12-23T07:05Z agent, iteration 2: The first picture opens at 100% and fills the content area. The small postcard stays centered at 100% in the minimum window.
  - Compare title spacing shows the same toolbar with the current gap, one more pixel and two more pixels.
  - Your turn: which gap looks best, and do the two image sizes feel right?
- 2026-12-23T07:50Z agent, iteration 3: Switch documents adds a sample selector above the window. Try Harbor.jpg and Print order.pdf, then return to Coastal prints.pdf. The selector belongs only to this sample. All three files are generated.
  - The picture and its controls give way to an explanation when opening fails. Password entry is unavailable in this trial. Future password support is still open.
  - Are the two explanations clear? In Compare title spacing, which gap looks best (current, +1 px or +2 px), and do the two image window sizes feel right?
- 2026-12-23T08:04Z agent, iteration 4: Compare 100% at 2× simulates a 2× screen for T685. Use the switch above the picture to see the same image at one screen pixel or one point per image pixel.
  - Both show 100%. One gives a 500 × 322 pt window with narrow side margins, the other an 880 × 592 pt window. The defaults haven’t changed.
  - Please record the opening choice in T685. The title spacing, image sizes and error messages are still open for feedback here.
- 2026-12-23T14:00Z owner: - Title: let's do 2px more.
  - My first choice would be 1 pixel image = 1 point. But check what macOS does. Rest looks good.
- 2026-12-23T14:00Z agent, state: seen
- 2026-12-23T14:02Z agent, state: I’m applying the extra 2 px between the title and subtitle and checking how macOS Preview measures 100% on a 2× display. I’ll keep the rest of the design as shown.
- 2026-12-23T14:03Z agent, iteration 5: The title and subtitle now have the extra 2 px. I’ve kept the rest as shown.
  - Your first choice matches [Apple’s default for images](https://support.apple.com/guide/preview/if-images-or-pdfs-arent-the-correct-size-prvw15556/mac). [Preview’s image settings](https://support.apple.com/guide/preview/change-preview-settings-prvw5518ecc0/mac) specify one image pixel per screen point.
  - Compare 100% at 2× now opens with that choice. The 864 × 540 picture occupies 864 × 540 points on either display. I checked both appearances in the simulation. The test Mac has a 1× display.
  - The two remaining window questions are in T685. No need to repeat the spacing or scale choice there.
- 2026-12-23T23:52Z owner: Ok. We're good here then!
- 2026-12-23T23:53Z agent, state: Design approved. I’ll take the image and PDF windows into verification and keep the separate window choices in T685.
- 2026-12-23T23:53Z owner: Just one thing: let's animate the zoom in/out. And make sure we properly support 2 finger zoom and 2 finger pans in the zoomed image. These should be kit primitives.
- 2026-12-23T23:54Z agent, state: I’ll keep the approved layout and add a motion pass for zoom, two-finger pinch and two-finger pan. The gestures and animation will live in Kit so other apps can use them too.
- 2026-12-24T00:58Z agent, state: The shared Kit view passed 56 simulated checks on Linux and 13 on macOS. Zoom animates unless Reduce Motion is on. The native preview build and a physical pinch are still pending. Your approved layout remains in place.
- 2026-12-24T01:10Z agent, iteration 6: The approved layout now uses Kit’s shared zoom and pan control. Start with View a large image in Fit. Put the pointer over the lighthouse and pinch out, then pan diagonally with two fingers. The image should move while the surrounding canvas stays still.
  - Try a few quick presses of Zoom In, then Fit. Zoom animates unless Reduce Motion is on. Read a PDF has the same controls on three sample pages.
  - Kit checked simulated input on Linux and macOS. A physical trackpad is still unverified. Does zoom stay where you expect, and does panning feel right at the edges?
- 2026-12-26T11:10Z owner: That's pretty good.
  - When zoomed smaller than window size, there's a bug where the content disappears to the right. In the same way, zoom to fit is glitchy.
  - Let's make sure we have menu items (and corresponding keyboard shortcuts) for zoom in/out/actually size/zoom to fit.
  - When zooming in/out, the scrollbars don't change size seamlessly.
  - Overall: good direction, but very buggy as-is.
- 2026-12-26T11:56Z agent, state: I read your December 26 report. I’ll trace the centering and Fit glitches and scrollbar motion in the shared Kit control. Preview also needs menu commands and shortcuts for Zoom In, Zoom Out, Actual Size and Zoom to Fit.
- 2026-12-26T13:31Z agent, iteration 7: Try View a small image, zoom out and check whether the picture stays centered. Then open the large image, zoom in, pan and press ⌘0 while it’s still gliding. Watch how the scrollbars resize.
  - The View menu now has Zoom In (⌘+), Zoom Out (⌘−), Actual Size (⌘1) and Zoom to Fit (⌘0). Linux and Mac motion trials passed. A real trackpad pinch is still unverified.
  - Do you still see any drift or jump?
- 2026-12-27T04:06Z owner: - Still bugs when zooming out quickly where the image ends up out of screen. It resets to the center after a while.
  - Let's have some snapping around 100% zoom so that it's easy to find it when zooming on trackpad, and a little harder to exit it.
- 2026-12-27T04:07Z agent, state: I’ll keep the rapid zoom-out bug open. The image needs to stay visible throughout the gesture. I’ll work with Kit on a stop at 100% that takes a little more movement to leave.
- 2026-12-27T05:30Z agent, iteration 8: Open View a large image in Fit. Zoom in, pan to a corner, then pinch out quickly. The picture should stay in view as it returns to the center. Pinch slowly through 100% to feel the stop. It switches off when Fit is already within 5% of actual size.
  - Preview uses 12% extra movement to leave the stop. The last example, Zoom view, lets you compare 6%, 12% and 20% on a grid. It only changes that example.
  - Does a fast pinch still lose the image? Which stop feels right?
- 2026-12-28T11:19Z owner: Still some glitches with the image jumping partly out of screen. We clearly don't have good tests on this.
- 2026-12-28T11:21Z owner: Forget about the stop at 100%. It doesn't feel good. We'll revisit later.
- 2026-12-28T12:15Z agent, state: The stop at 100% is being taken out. The jump gets a check that judges every drawn frame before the next repair.
- 2026-12-28T16:28Z agent, iteration 9: Does the large picture still jump out of view? Zoom now moves straight through 100%.
  - In the large picture, zoom in near a corner, pinch back out quickly and go straight into a two-finger scroll. Also try a fling just after Zoom to Fit (⌘0).
  - If it jumps, press J right away to save the last few seconds of movement locally and tell me which gesture did it.
- 2026-12-30T03:27Z owner: Yes. Still the same problem when zooming out. ALso, when zooming in, it moves it too (it doesn't zoom to the pointer).
- 2026-12-30T03:28Z agent, state: I’ll treat both directions as broken. I’ll check where the picture moves during zoom-out and whether the point under the pointer stays there during zoom-in. I’ll look for a recording from this run and compare it with what the frame checks actually measure.
- 2026-12-30T03:32Z agent, state: I found your recording. Thank you for saving it. In one zoom-out, the left edge stayed pinned while the detail under the pointer moved 384 points. The old checks could pass because the picture still filled the window.
  - On zoom-in the recorded frame followed the point reported by the gesture. We still need to check the actual pointer and the pixels you saw. Kit is doing that with your recording before I ask you to try another version.
- 2026-12-30T03:40Z agent, state: We reproduced the jump on the test Mac. About 50 milliseconds after the fingers lift, the picture shifts sideways by 64 points and stays there. The window still reports the correct position, which explains why our checks missed it. We’re tracing what draws the picture in the wrong place. You don’t need to repeat the trial.
- 2026-12-30T04:00Z agent, state: We found two causes. During the pinch we pulled the picture toward the center or stopped it at an edge too early. After you lifted your fingers we sometimes drew it at the wrong width, so the next pinch also started in the wrong place. We’ll check both fixes together before asking you to try again.
- 2026-12-30T15:57Z agent, iteration 10: Does the same detail stay under your pointer when you pinch in and out?
  - Close the old preview and press Open Preview. In the large picture, put the pointer on the lighthouse, zoom in past 100%, then pinch back out quickly and lift your fingers.
  - On the test Mac the picture stayed within one pixel of where we expected it during the pinch. The sideways jump after release was gone too. We used simulated gestures, so I’d like to check how it feels on your trackpad.
- 2026-12-30T22:17Z owner: Yes, that works. Ship it!
- 2026-12-30T22:17Z owner: Like for our Peek feature, we should start the window at the PDF page size.
- 2026-12-30T22:18Z agent, state: Thank you. I’ll keep the approved zoom behavior and match Preview’s starting window to the PDF page, as Peek does. I’ll check how it fits on a smaller display too.
- 2026-12-30T22:22Z agent, iteration 11: Does the opening size feel right for both tall and wide pages?
  - Reopen the preview and compare Read a PDF with Read a landscape PDF. The first page sets the shape of each window. I used the same portrait page width as Peek and kept Preview’s margins.
  - Try Next Page in the landscape example. The second page is tall and should fit inside the same window. These are sample pages.

## Done when

- [x] Identify what Kit and OS can already display and what is missing for safe image and PDF viewing.
- [x] Review a focused design with the owner using sample content.
- [ ] Verify opening real local images and PDFs from a clean install on both architectures, including an unreadable item.

## Log

- 2026-12-23T06:17Z Asked Kit and OS which image and PDF capabilities are already present. T103 covers editing scope. Viewing can proceed independently.
- 2026-12-23T06:18Z OS confirmed existing PDF tools and added page rendering to T640. The first window design can use a sample page. The shared decoder interface still needs review.
- 2026-12-23T06:19Z Kit Image can already draw a sample picture from bytes, preserve its aspect ratio and report size and load errors. A real document still needs the shared confined decoder.
  - Use a known sample for the design. Do not assume support for decoding arbitrary PDFs inside the viewer.
- 2026-12-23T06:20Z started: Draft the viewing window with trusted sample content while the shared decoder is under review.
- 2026-12-23T06:22Z Kit Image accepts bytes and reports size or a load failure. Kit can pan in both directions. The OS image has PDF rendering tools, with confinement still under review in T640.
  - The first round uses trusted canvas data only. The new Preview package installed offline using Kit’s existing workspace packages.
- 2026-12-23T06:22Z checked: Identify what Kit and OS can already display and what is missing for safe image and PDF viewing.
- 2026-12-23T06:25Z The window now has page navigation, zoom steps, actual size and fit. The focused document claims its shortcuts before the canvas handles them.
  - The sample PDF will be a three-page print proof. Both entries use the same Kit Image viewer.
- 2026-12-23T06:26Z The app type check passed. Both sample windows rendered in light and dark. Reviewing the page crops, print numbering and magnification before the first design round.
- 2026-12-23T06:26Z Kit confirmed a shared decoded picture for a whole view or a table row is being designed in T642. Real PDF parsing will stay out of the app process. T640 covers how to supply those pixels.
- 2026-12-23T06:28Z Adjusted the artwork crop and folio on each page. Zoom now keeps a panned area in view, with new PDF pages starting at the top.
  - The app type check and both offscreen appearances passed again. Sent the image and document renders to the Apps coordinator for review.
- 2026-12-23T06:28Z blocked: Waiting for the Apps coordinator to review the first two designs before registration.
- 2026-12-23T06:28Z unblocked: The Apps coordinator reviewed both designs, including page two at actual size and page three at fit.
- 2026-12-23T06:28Z preview: canvas kit/t643-preview-window: View an image; Read a PDF
- 2026-12-23T06:29Z Reviewed the light image window, the dark PDF window, page two at actual size and the final page fitted to the window. Both entries are in the first design round.
  - These samples use artwork supplied by the app. T640 and T642 still cover opening real documents.
- 2026-12-23T06:32Z T650 in Files and Kit T102 take priority over further viewer work. Keep the sample windows available for feedback and share useful artwork and page samples for Quick Look.
- 2026-12-23T06:34Z Shared the original canvas image and three pages with the Files actions agent for T650. Keep the standalone designs available and hold expansion while Quick Look takes priority.
- 2026-12-23T07:01Z The owner, 2026-12-23 UTC
  - “Looking good. But we might need 1 or 2 more pixels between title and subtitle in the standard window layout. Let's test changing the base control.
  - Also, I think the default should be that the window opens at the exact size of the image, except for content under the window min size (in which case we see space around).”
- 2026-12-23T07:03Z Kit T667 covers the shared ToolbarTitle spacing trial. T668 covers initial sizing for an opened document and how that relates to T565 for restored windows. The focused canvas can show the two sample image sizes independently.
- 2026-12-23T07:03Z The 864 × 540 sample now fills the image area at actual size. The 320 × 200 sample stays centered at actual size inside the 500 × 320 minimum window. The PDF keeps its page margins.
  - Type check and light and dark offscreen draws passed. These are 1× canvas examples. T667 covers the shared title spacing and T668 covers native window sizing.
- 2026-12-23T07:05Z preview: canvas kit/t643-preview-window: View an image; View a small image; Read a PDF; Compare title spacing
- 2026-12-23T07:07Z Kit T672 identified an image replacement problem while working on Quick Look. Each sample page now has its own image identity in both zoom and fit, as Kit advised.
  - The type check and four light and dark offscreen entries passed. These draws show the opening frames. They do not establish whether live page changes work.
- 2026-12-23T07:07Z Reviewed both image sizes at 1× and the three spacing examples. The 864 × 540 image fills its content area and the 320 × 200 image is centered with space at the minimum size. T667 owns the shared change. T668 covers the installed app.
- 2026-12-23T07:09Z A single open offscreen sample now drew Dawn, Noon, Dusk and Dawn again in order. Each picture matched the page indicator, both in Fit and at 100%.
  - A timed change of page in a disposable copy drove the design. The app’s controls and keyboard were not exercised. No new native build was needed.
- 2026-12-23T07:18Z T103 settles the first release as viewing only. Keep editing out of this design. The owner’s sizing and toolbar feedback remains in this thread.
- 2026-12-23T07:45Z Prepare an unreadable image and a locked PDF in the separate sample using the proposed OS errors (T675). A failed open should never show an earlier picture under a new name. Keep an existing document available if the request was to open another window.
  - Kit T681 covers the shared call. Its availability to Preview inside a Flatpak still needs OS and Kit agreement.
- 2026-12-23T07:47Z Preparing a separate design for unreadable items. Switch between the print proof, a damaged image and a locked PDF. Use generated content and T675’s two error codes. Keep the existing owner entries in place.
- 2026-12-23T07:49Z The separate Switch documents proposal shows the proof first. Harbor.jpg and Print order.pdf replace the picture and its controls with an explanation. The sample never asks for a password or shows a decoder message. Reopening the proof has a short delay and a canceled completion is ignored.
  - The focused type check passed. All three states drew in light and dark using the existing native module. Staged separately in the worktree’s ignored build folder for Apps review to leave the active four entries unchanged.
- 2026-12-23T07:49Z Reviewed the three Switch documents images and the sample controller. The unreadable image and locked PDF replace the page, navigation and zoom controls. The window keeps the requested title. A delayed sample response is discarded after switching.
  - Add this entry to the design round. The selector is for the sample only. Password entry and the real decoder are outside this trial.
- 2026-12-23T07:50Z preview: canvas kit/t643-preview-window: View an image; View a small image; Read a PDF; Compare title spacing; Switch documents
- 2026-12-23T07:50Z Apps reviewed the three sample states. Added Switch documents after the first four entries. The focused type check passed and all five entries drew in both appearances on the existing host. No change to opening real documents or password support.
- 2026-12-23T07:57Z OS and Kit plan to use T681 both in the image and in an app’s sandbox. A PDF in a Flatpak will return unsupported until the helper extension carries the PDF tools. Keep that separate from a locked or damaged file. The current proof is generated.
  - T685 asks how 100% should relate image pixels to screen pixels, how to open a second document, and what size to use for a PDF. The design samples use a 1× display.
- 2026-12-23T08:03Z Preparing a separate 2× comparison of the two meanings of 100% in T685. Use the same 864 × 540 pixel image, showing window dimensions and picture dimensions in points. Keep the five current entries intact.
- 2026-12-23T08:04Z Staged Compare 100% at 2× for Apps review. One toggle keeps the 864 × 540 picture and both choices at the same canvas scale. The frame stays centered between choices.
  - In screen pixels the picture is 432 × 270 pt with 26 pt either side in a 500 × 322 pt window. In points it fills the inside of an 880 × 592 pt window. The focused type check and light and dark draws used the existing host only. T685 remains open.
- 2026-12-23T08:04Z preview: canvas kit/t643-preview-window: View an image; View a small image; Read a PDF; Compare title spacing; Switch documents; Compare 100% at 2×
- 2026-12-23T08:04Z Apps reviewed both 2× examples. All six entries drew in both appearances and the focused type check passed. Added the comparison last. No change to app defaults.
- 2026-12-23T11:31Z Applied only the four canvas stage sources from T674 to fix panning while zoomed. The design entries, local samples and owner windows were left intact. Checking the exact patch in each active worktree.
- 2026-12-23T11:32Z The exact T674 canvas patch passed typecheck and was signed locally at b2cfac5a1. No change to the six design entries or open windows. Actual pinch and wheel behavior remains an owner check.
- 2026-12-23T14:00Z Owner, 2026-12-23 14:00 UTC, on the title and the scale comparison
  - “- Title: let's do 2px more.
  - My first choice would be 1 pixel image = 1 point. But check what macOS does. Rest looks good.”
  - Relayed to Apps and Kit. The scale choice still requires the requested comparison.
- 2026-12-23T14:03Z The design now uses the original +2 px example on the shared title. One image pixel per point comes first in the scale comparison. All six entries drew in both appearances on the existing offscreen host and the focused type check passed.
  - Apple’s Preview settings describe the image scale in screen points. Its sizing guide documents this default separately from matching print dimensions. Actual Size says nothing about the fit on first opening.
  - The test VM has a single 1× display. The 2× picture remains a simulation. Kit has the shared title change in preparation.
- 2026-12-23T14:03Z checked: Review a focused design with the owner using sample content.
- 2026-12-23T14:03Z Reviewed both appearances, the point-first scale comparison, the small picture at minimum size and the PDF controls. All six entries resolve in Open Preview. The shared title adjustment is with Kit under T667.
  - The owner’s preferred scale agrees with the documented default. The separate viewer and clean-install checks remain outstanding.
- 2026-12-23T19:45Z T997 found a comparisonGap used by the spacing sample. Keep the example separate, use the settled T667 title gap in the product, and preserve the 500 × 320 minimum in its manifest on T910 integration.
- 2026-12-23T23:53Z Owner, 2026-12-23, on iteration 5
  - Ok. We're good here then!
- 2026-12-23T23:54Z Owner, 2026-12-23, after approving the layout
  - Just one thing: let's animate the zoom in/out. And make sure we properly support 2 finger zoom and 2 finger pans in the zoomed image. These should be kit primitives.
- 2026-12-23T23:56Z Kit T1118 covers a shared control for animated commands and two-finger zoom and pan. Apps T1120 will use it in this design round. T910 is reviewing the first window separately.
- 2026-12-23T23:59Z Preserved the approved layout on kit/t643-preview-window at the signed local revision a14a7b9cf. The six Apps/Preview entries and original local canvas helpers remain available.
  - View an image shows 864 × 540 points in an 880 × 592 window. View a small image centers the postcard in a 500 × 320 window. Read a PDF shows a sample in 920 × 620. T685 still owns the default PDF size.
  - The chosen title spacing is 2 px wider than the original. At 100% each image pixel occupies one point. The comparison control stays in the local sample. T1120 uses the shared title from T667.
- 2026-12-24T00:22Z T1120 has a sample for the approved sizes, a large image starting in Fit and a multipage document. The shared Kit control now accounts for interrupted zoom commands that return to the original position.
  - Keep the approved preview in place until the matching Kit module can draw the new motion. No trackpad trial yet.
- 2026-12-24T00:22Z blocked: The layout is approved. The motion iteration needs the shared T1118 control and T1120 design drawing.
- 2026-12-24T00:34Z T1118 reports a synthetic pinch from Fit across both display scales within 0.032 pixel of its anchor. A command animated back to Fit, and diagonal pans reached all four corners. Kit is rechecking the focused canvas and correcting failed trial expectations before Apps uses the matching build. Physical gestures remain unverified.
- 2026-12-24T01:10Z unblocked: The four motion examples use the shared T1118 Kit control. The original layout remains approved.
- 2026-12-24T01:10Z Reviewed the four generated examples at d796f537a on Kit d434b46a3 using the stamped hosted module. The larger images were blank in the initial 2× light captures and visible on redraw. Kit saw the same snapshot issue with a plain image.
  - The shared control passed 56 simulated checks on arm64 Linux and 13 on macOS. These do not cover a physical pinch in Preview.
- 2026-12-24T01:10Z preview: canvas kit/t1120-preview-motion: View a large image in Fit; View an image; View a small image; Read a PDF
- 2026-12-26T12:02Z The owner on 26 December, “Let's make sure we have menu items (and corresponding keyboard shortcuts) for zoom in/out/actually size/zoom to fit.”
  - The motion pass still has defects. T1118 has the two zoom cases and scrollbar issue. T1120 traces the View menu and keyboard path.
- 2026-12-26T12:45Z Preparing the four View menu items with the same commands as the toolbar and keyboard. Kit T1118 reproduced the centering and scrollbar issues. Both changes stay separate until review.
- 2026-12-26T12:53Z View now sits beside the existing zoom controls on a separate local draft. It uses the same commands as the toolbar. Zoom to Fit keeps ⌘0 even though its checkmark replaces the shortcut label per T337.
  - The registered sample is unchanged. The new shared motion build is still pending for the next review.
- 2026-12-26T12:56Z Reviewed the compact light and wide dark View menus on 18b400313. Kit reproduced a 557 point shift when Fit reset a moving image and reported that the new module corrects it on Linux. A capture with the earlier build cannot confirm the Mac fix.
- 2026-12-26T13:28Z The corrected edge return passed Kit’s trials. Combined that revision and the View menu in ce63b82ac. The old sample remains registered until the matching Mac drawing module arrives.
- 2026-12-26T13:31Z preview: canvas kit/t643-view-menu: Apps/Preview/View a large image in Fit; Apps/Preview/View an image; Apps/Preview/View a small image; Apps/Preview/Read a PDF
- 2026-12-26T13:31Z Checked the corrected module against the local candidate and drew the four examples at both scales. The View menu has four zoom actions, using the same commands as the toolbar. The checkmark on Zoom to Fit takes the shortcut column. Command-0 is still registered. Physical input awaits the owner.
- 2026-12-26T13:31Z blocked: Waiting for the owner to try the updated zoom and View commands in iteration 7.
- 2026-12-27T04:07Z unblocked: The owner reproduced a problem on the trackpad.
- 2026-12-27T04:07Z Owner, 2026-12-27 UTC in T643
  - “- Still bugs when zooming out quickly where the image ends up out of screen. It resets to the center after a while.
  - Let's have some snapping around 100% zoom so that it's easy to find it when zooming on trackpad, and a little harder to exit it.”
- 2026-12-27T04:07Z blocked: Kit T1118 needs to address fast zooming out and the 100% stop before the next comparison.
- 2026-12-27T05:28Z unblocked: Kit provided the matching motion module for 67cd5bdde. I will check it in the four existing Preview examples, including the View menu.
- 2026-12-27T05:30Z Checked the four Preview examples and the separate zoom comparison on local bfa10d3b1. The large image starts in Fit, the postcard stays centered and the PDF opens at the top. Kit corrected three ways a rapid gesture could move the picture off screen. A physical pinch remains to be tried.
- 2026-12-27T05:30Z preview: canvas kit/t643-stop: Apps/Preview/View a large image in Fit; Apps/Preview/View an image; Apps/Preview/View a small image; Apps/Preview/Read a PDF; Components/Zoom view/Zoom view: a large picture
- 2026-12-27T05:30Z blocked: Waiting for the owner’s trackpad comparison in iteration 8.
- 2026-12-28T09:00Z Kit plans to keep scroll bars clear of rounded corners automatically in T2336. Preview still supplies a 4.5 pt inset. Check the shared behavior before removing the inset from the image and PDF layouts. Keep iteration 8 unchanged while the trackpad comparison is open.
- 2026-12-28T11:04Z priority: high
- 2026-12-28T12:03Z priority: cleared
- 2026-12-28T12:15Z Owner, 2026-12-28, on iteration 8
  - “Still some glitches with the image jumping partly out of screen. We clearly don’t have good tests on this.”
  - “Forget about the stop at 100%. It doesn’t feel good. We’ll revisit later.”
  - Kit is taking this up in T1118, including the intermediate frames.
- 2026-12-28T12:15Z blocked: Waiting for T1118 to remove the stop and check every frame of a fast pinch before another Preview iteration.
- 2026-12-28T13:31Z Read Kit’s new frame checks in 63a7e98ac. A continued pan after a pinch could move the image up to 650 pt in one frame, even within bounds. The check now compares movement against the fingers and covers resizing during a pinch.
  - Kit reports 15,235 frames in bounds in the first patched trial and eight named failures without the patch. Further seeds and macOS checks are running. No new owner review yet.
- 2026-12-28T13:57Z The next T1118 trial drew 68,000 frames over three seeds without leaving the view. Kit found another jump while panning at the edge during a pinch. One fault escaped the test because no example flung the image far enough. Kit added the case and is repeating the tests on both platforms.
  - T2336 is on main. Remove the old inset when the next Preview branch picks up the zoom repair.
- 2026-12-28T14:35Z Kit removed the stop in 2685b08bf. Its latest test branch 38d3e247b predates the automatic scrollbar insets. Kit confirmed it will combine the zoom repair and the inset change on the Kit 62 base and check the result before supplying the Mac module. Then Preview can drop its manual inset and the extra stop comparison.
- 2026-12-28T14:37Z unblocked
- 2026-12-28T14:37Z blocked: Kit removed the 100% stop on its trial branch. Waiting for T1118 to finish checking every frame on the combined Kit 62 build and supply the matching Mac module. The jump on a physical trackpad is still unverified.
- 2026-12-28T16:16Z unblocked: Kit supplied the tested ddc09b941 and a matching module for its own branch. Preparing the four image and PDF entries on this revision, without a 100% stop or a manual scrollbar inset. The real trackpad test is still needed.
- 2026-12-28T16:17Z The four Preview entries from iteration 8 now run from efbef34e1 on kit/t643-pan with Kit ddc09b941. Removed the manual 4.5 pt inset from both layouts. No 100% stop or strength comparison. Preview types passed. The Mac module is building in 52335006824.
- 2026-12-28T16:23Z The hosted Mac build 52335006824 was still running after five minutes. No matching module was available for the first offscreen check. Rechecking the run before posting the four entries.
- 2026-12-28T16:28Z Module 52335006824 passed at efbef34e1. Reviewed the three image sizes, PDF and View menu offscreen. All four examples rendered in light and dark at 1× and 2×. The only layout difference was a half-point rounding in Fit.
  - Kit checked 67,522 simulated frames on ddc09b941. The jump from pinch to scroll on a real trackpad still needs a trial.
- 2026-12-28T16:28Z preview: canvas kit/t643-pan: Apps/Preview/View a large image in Fit; Apps/Preview/View an image; Apps/Preview/View a small image; Apps/Preview/Read a PDF
- 2026-12-28T16:28Z blocked: Iteration 9 is in Open Preview. Waiting for a physical trackpad trial of the change from pinch to scroll, and Kit’s final T1118 revision.
- 2026-12-30T00:54Z priority: high
- 2026-12-30T03:28Z The owner, December 29, 2026, on iteration 9
  - “Yes. Still the same problem when zooming out. ALso, when zooming in, it moves it too (it doesn't zoom to the pointer).”
- 2026-12-30T03:28Z unblocked: The owner reproduced the zoom-out problem and reported losing the point under the pointer during zoom-in.
- 2026-12-30T03:28Z started: Checking the physical trial on efbef34e1c and the coordinate spaces the focused canvas uses. Kit has the report for T1118.
- 2026-12-30T03:30Z J saved the owner’s 15-second trial. I found 562 frames, nine pinches, eight scroll sequences and two zoom commands. I gave Kit the local recording for T1118. No raw recording goes on the board.
  - The three zoom-ins follow the point reported by Kit within 0.01 pt in the recorded rectangle. This leaves two unchecked things, the pointer’s actual position and the picture drawn inside that rectangle.
  - On the eighth pinch, zooming out from 300% to 65.5% kept the left edge at zero and moved the detail under the pointer by 384 pt. All 243 frames narrower than the window centered to within half a point. The visible problem is still open.
- 2026-12-30T03:32Z The recorded entry at efbef34e1c uses one 1440 × 900 Headland.svg byte array from motion/preview.canvas.tsx. The sun is centered at (590, 350), radius 109, and the sea starts at y = 509. Those give pixel landmarks for Kit.
  - The only child is Picture, a Kit Image filling the content box in both axes, with default Contain and center. The box has the same aspect ratio and no image inset. The page key and source stay fixed. The settled callback updates the zoom label and command limits. Preview requests no replacement bitmap on a pinch.
  - Kit keeps the same byte handle. If a changed layout needs a new decode, Kit’s image code normally waits 200 ms for resizing to settle, then takes the replacement when ready to draw. The recording has no bitmap IDs or pixels, so it cannot confirm a swap. The installed viewer has a separate decoder.
- 2026-12-30T03:32Z blocked: Waiting for Kit T1118 to compare the actual pointer and painted pixels with the recording from iteration 9. No further owner trial until there is evidence of a repair.
- 2026-12-30T03:40Z Kit reproduced a visible jump on the Mac test machine with iteration 9 at efbef34e1c. The picture tracks correctly during the pinch. About 50 ms after lifting, it moves sideways by 64 points and stays there. The rectangle still reports the expected position. Kit is tracing the cause in T1118.
- 2026-12-30T03:50Z Kit T1118 matched the jump on all 24 test gestures. With a fractional scroll offset after a pinch, the renderer used the unscaled width of the picture. At 91% the picture shifted 64 points to the right, at 72% it shifted 200. The next pinch started from the shifted picture.
  - Kit owns the ZoomView repair and the pixel check. Keep Preview unchanged until the same sample has been tried with the repair.
- 2026-12-30T04:00Z Kit compared the same picture and gestures on the test Mac with Apple’s Preview. Our viewer also centers or pins the image too early. The comparison kept the point under the pointer even when the image was smaller than the view. It settled into place only after the fingers lifted.
  - Keep iteration 9 available. Kit will provide a candidate with both the painting and gesture changes for the next trial.
- 2026-12-30T04:47Z Kit reports that all 24 gestures on the Mac test machine placed the picture within one pixel after the painting repair. The candidate also keeps the point under the pointer during a pinch and uses the final change in scale when the fingers lift.
  - The last change to the settling motion at f578cc776e was still untested at the T1118 handoff. The current preview remains on efbef34e1c.
- 2026-12-30T04:47Z blocked: Waiting for Kit T1118 to verify the final motion and provide the combined preview. Check the same image and gestures before inviting another owner trial.
- 2026-12-30T07:29Z Kit measured the new zoom at 9051bece7e. A separate issue on main blanks the picture after closing a menu and moving the pointer over it. Kit reproduced that three times out of three with a real pointer in T2749.
- 2026-12-30T07:29Z blocked: Keep iteration 9 until Kit resolves the blank image after menu use in T2749. Then check the T1118 gestures and the same image before inviting another owner trial.
- 2026-12-30T15:47Z assigned: apps-coordinator
- 2026-12-30T15:47Z unblocked: Desktop 81 landed with T2749 and the fourth T1118 gesture change. Repeat the original large-image case on the test Mac before replacing iteration 9.
- 2026-12-30T15:47Z The four motion entry files on c0b80c9d85 match efbef34e1c exactly. The shared zoom code matches Kit’s fourth trial except for a redundant numeric cast. Main’s renderer from 52781694171 passed input matching. Test the same scene and check painted pixels after release and after a menu and idle interval.
- 2026-12-30T15:48Z Created kit/t643-zoom81 at c0b80c9d85. The source of the four Preview scenes matches iteration 9 and the canvas matches main. The macOS module matches the checkout. Type checking and all four light and dark renders passed. Still need the actual pointer and painted frames.
- 2026-12-30T15:48Z assigned: apps-t643-motion
- 2026-12-30T15:50Z started: Checking the original Headland scene on desktop 81 in the macOS test VM. I’ll compare the displayed pixels to the pointer through a pinch and after release, then check idle redraw after a menu.
- 2026-12-30T15:52Z The macOS test machine rendered the original Headland scene with the verified desktop 81 module. A trial pinch reached 108% and I read the sun and lighthouse in the displayed window. Measuring the first frames after lift.
- 2026-12-30T15:55Z Six posted pinches on the macOS test machine, using the original Headland image and desktop 81. I measured the sun in 347 captures of the displayed window.
  - During the pinch the sun stayed within 0.56 px per axis of the position predicted from the pointer in 76 samples. The zoom moved continuously through 100%.
  - At 91.19% and 71.89%, the captures 53 and 49 ms after lift showed no sideways jump. At each scale the sun moved less than 0.6 px per axis from the first capture at that scale to rest.
  - Fit took over 78 ms after release. The picture returned to its original size and position.
  - After closing View, three pointer moves each following 2.6 s of idle left all 904 × 565 image pixels unchanged. Physical trackpad feel and unsampled frames remain unverified.
- 2026-12-30T15:57Z assigned: apps-coordinator
- 2026-12-30T15:57Z I checked the original Fit scene in light and dark, pictures from 49 and 53 ms after release, the final position and the return to Fit. The title updates when zoom settles. The picture stayed aligned during the interval when it previously jumped. The gesture input was generated on the test Mac.
- 2026-12-30T15:57Z preview: canvas kit/t643-zoom81: Apps/Preview/View a large image in Fit; Apps/Preview/View an image; Apps/Preview/View a small image; Apps/Preview/Read a PDF
- 2026-12-30T15:57Z blocked: Waiting for feedback on zooming in and out over the lighthouse in iteration 10. The clean installation still needs a real image, PDF and unreadable file on both architectures.
- 2026-12-30T22:18Z unblocked: The owner approved zoom and requested a page-sized PDF window.
- 2026-12-30T22:18Z started: Check which zoom fixes are already on main and prepare the PDF window at the size of its first page.
- 2026-12-30T22:18Z The owner, 2026-12-30, on iteration 10
  - “Yes, that works. Ship it!”
  - “Like for our Peek feature, we should start the window at the PDF page size.”
- 2026-12-30T22:22Z On kit/t643-zoom81 at 6615c03882, the portrait sample opens at 576 × 820 pt and the landscape one at 784 × 612 pt. The trial uses a 728 pt long edge to give the portrait page the same 520 pt width as Peek, plus Preview’s 20 pt margins. Type checking passed. I inspected both orientations in both appearances and rendered them at 1× and 2×.
  - The real viewer sends a first-page size hint. A late decode can miss the window’s initial size deadline. A clean install, work area limits and live page turns remain to be checked. T1120 covers bringing the approved zoom control to the document reader.
- 2026-12-30T22:22Z preview: canvas kit/t643-zoom81: Apps/Preview/Read a PDF; Apps/Preview/Read a landscape PDF; Apps/Preview/View a large image in Fit; Apps/Preview/View an image; Apps/Preview/View a small image
- 2026-12-30T22:23Z blocked: Waiting for review of the portrait and landscape opening sizes in iteration 11. T1120 continues with the approved zoom behavior. Installed image, PDF and unreadable-file checks remain.
