---
id: T910
title: Preview — Open a single image at its own size in a real window
status: done
owner: t643-preview-window
area: apps
created: 2026-12-23
updated: 2026-12-24T05:06Z
parent: T643
---

## Goal

Connect the T849 viewer to the T668 window contract for one image. Use a supplied local test document in a private session. The owner chose one point per image pixel. Keep the reviewed T643 preview intact.

Use the first available dimensions, respect screen limits and the minimum, and keep a shown window stable if decoding takes longer than the Kit budget. Check what viewport dimensions and document details are available from Kit. Route gaps to their owners.

Keep document registration out until D239 is enforced. T685 covers a second document and PDF opening. T844 covers the real grant.

## Done when

- [x] Exercise opening a small, ordinary and oversized image at both display scales. Record the first frame size, the content size and the behavior if dimensions arrive late.
- [x] Check the first-document path, resizing and closing against the reviewed viewer. Record any missing public Kit support, the remaining installed checks and the two Linux results before landing.

## Log

- 2026-12-23T16:20Z started: Reviewing the published T668 sizing contract against T849 for one image. Keep PDF, second-document behavior, registration and the existing sample separate.
- 2026-12-23T16:21Z Filed Kit T912. Preview receives original dimensions with decoded pixels, which can take longer than T668’s 150 ms limit. Continue with a fast result and verify that a late result leaves a shown window alone. T865 tracks the measured viewport.
- 2026-12-23T16:21Z Confirmed T668 on 46d500b7d. Window accepts the original image size in points and isProportional. Kit owns the frame, minimum, room and 150 ms limit. T865 useViewSize is on the separate fcc9e3bc7 candidate.
  - The public picture reader supplies upright dimensions only with the decoded picture. Reported the need for an earlier read-only facts call to Apps, as T668 section 6 anticipated. Trying a private generated first-result path with the real viewer.
- 2026-12-23T16:24Z Typechecked a private T849 viewer trial with the T668 window and T865 view-size candidate. In a generated host, the real Kit reconciler sent the same proportional 320 × 200, 864 × 540 and 6000 × 4000 point requests at scales 1 and 2.
  - A simulated layout at 155 ms interrupted an outstanding decode and started another. Holding that initial request through layout corrected the duplicate. Four resize notices produced one settled request. A close during decoding released the delayed picture and file.
  - The actual first frame, screen bounds and the image helper were not measured. T668 ignores a late size. A public facts-only read remains needed for early dimensions. No live launch or registration.
- 2026-12-23T16:25Z blocked: Waiting for Kit T912 early upright dimensions, T865 viewport support with T668, and Apps review of the generated trial. The two platform checks and installed handoff remain open.
- 2026-12-23T16:25Z Reviewed the scratch change against T849. The simulated host confirms the first size request and keeps an outstanding read alive on a late layout. The native frame sizes are still predictions. Keep this as a one-image trial until T912 can supply early dimensions and T865 supplies the measured viewport.
- 2026-12-23T16:25Z blocked: Waiting on T912 for early image dimensions and the combined T865 and T668 build. Real first-frame checks on both architectures and the installed read-only handoff T844 remain open.
- 2026-12-23T16:32Z Kit assigned T912. First investigate an early size from the same read. If that path is unavailable, measure a separate facts request against the first-window budget.
- 2026-12-23T16:33Z unblocked
- 2026-12-23T16:33Z Kit proposes an optional onFacts callback before the same picture request finishes. Try that in the single-image trial. Keep the first decode alive across the first layout and ignore stale facts.
- 2026-12-23T16:33Z Read T912’s optional onFacts proposal. T668 records a new content size while loading and keeps the original 150 ms timer. A later size cannot change an already sized window.
  - Trying the same generated host with cached and delayed callbacks. Keep the first decode alive through facts and layout and treat those dimensions as a sizing hint only.
- 2026-12-23T16:36Z The isolated T912 callback declaration and generated host passed the scoped typecheck and one-read trial at both scales. Facts while loading, synchronous cache hits and a fallback before facts did not restart the reader. Superseded and closed requests discarded late data.
  - At 2× a generated 6000 × 4000 image supplied 1620 × 1080 for a simulated 2304 × 1536 drawing area. A hypothetical correct opening hint used one read at target detail. Comparing a settled refinement before recommending either.
- 2026-12-23T16:39Z Repeated with T912 f90a98a79 and Kit’s own stand-in. One app request started one dimensions helper and one picture helper. A width of 60 arrived while loading. An intentionally different final width of 80 took precedence in the outgoing batch as clarified in 5498b114d. Closed requests kept no file or pixels.
  - Compared one sufficient generated opening hint with a separate later refinement. At 2× the first 1620 × 1080 raster has 49.4% of the pixels for a 2304 × 1536 area. Keeping it while replacing cost 20.17 MiB raw combined versus 13.5 MiB with the correct opening target. Full rasters, sufficient detail and shrinking needed no additional request.
  - Both private typechecks and generated probes passed. The 150 ms behavior comes from Kit source. Real frames, installs, memory pressure and both architecture checks remain open.
- 2026-12-23T16:39Z blocked: Awaiting Apps review and the combined Kit T865, T668 and T912 build for real first-frame and scale checks on both architectures. Installed read-only handoff and decoder remain separate.
- 2026-12-23T16:42Z Asked Kit about getting the fitted content size before starting the decoder. One full-size read in the generated 2× example needs 13.5 MiB of raw pixels. Keeping the first image during a second read would raise that to 20.17 MiB.
- 2026-12-23T16:43Z unblocked
- 2026-12-23T16:43Z Kit confirmed that the second T865 change can deliver a measured viewport during loading when the view first mounts alongside the initial content size. Checking the request order with the current pictures interface, including failures or late dimensions.
- 2026-12-23T16:44Z T912 at 5498b114d exports no facts-only request. Its callback does not distinguish the second helper from an already decoded picture. T865’s fitted view must mount with the size for the first time, after facts.
  - Rehearsing cancellation with two independent signals so the old read must settle before a new one starts. Keeping the existing one-read trials separate.
- 2026-12-23T16:46Z Prepared the direct probe requested by OS for generated 4:3 JPEGs with a known 1600 × 1200 target. Each file has one first pair and twelve alternating pairs, including second-request start, checked pixels, failed cancellations and successful first picture exits before facts. Sent to Apps and Kit for review.
- 2026-12-23T16:46Z Reviewed the timing probe and compared its reader with Kit 5498b114d. Sent both to OS for the generated images on the lab PC. Compare a known fit with canceling at the dimensions and requesting the measured fit. No Flatpak or frame timing in this check.
- 2026-12-23T16:47Z Verified the direct x86_64 results on the lab image fef56bfad. Each generated JPEG had 12 alternating pairs at 1600 × 1200 after a separate first pair. All 48 initial cancellations succeeded before the first picture completed.
  - The second request began in 6.4 to 9.9 ms at the median. Canceling first added 4.7 to 9.1 ms by paired medians. Checked pixels arrived at 68.1 and 125.5 ms for ordinary and progressive 12 MP images, and 134.2 and 350.8 ms at 48 MP.
  - No layout, presentation, Flatpak startup or arm64 measurement. The 48 MP progressive file needs a stable loading state beyond the 150 ms budget.
- 2026-12-23T16:48Z Generated host on 5498b114d published the first measurement target and initialContentSize in the same batch. The fitted request waited for both the earlier cancellation and the measured viewport in either order. Simulated 2× peak was 13.5 MiB registered RGBA. Full small and immediate full pictures kept one request.
  - Kit’s stand-in also reproduced a redundant read. When the facts helper returns no data and the first completed picture supplies the hint, an abort in that callback discards its pixels. An identical measured box then repeats the same decode. The callback cannot tell which helper answered. No matching case was seen on the lab machine.
- 2026-12-23T16:50Z Conservative comparison passed in scratch. Keep the opening request until a measured box needs more pixels. The same failed facts fixture now decodes once. A smaller box, a full cached result, or no measurement also keeps one read. Missing facts with no picture ends in an error.
  - For a larger target, the first request retires before the fitted one starts. The 2× case held 13.5 MiB of registered pixels. A completed smaller picture is released during an upgrade, so loading may reappear. The direct lab timing excludes the additional layout wait.
  - Reusing one viewer across opens could apply an old 1152 × 768 box instead of a fresh 800 × 600 box. T849’s fresh viewer per open discarded stale layout, close and replacement results in the generated host.
- 2026-12-23T16:50Z blocked: Awaiting the combined T865 fitted first layout, T668 and T912 for actual frame and cancellation timing at both scales and on both Linux targets. Installed launch still depends on the grant, decoder and read-only declaration.
- 2026-12-23T16:50Z Reviewed the second sequence. In the failed dimensions case it kept the already finished picture and avoided repeating the same decode. A hidden or unmeasured window also completed. Fresh views per open prevent using a previous document’s size.
  - The real window still needs checks for the wait before layout and a possible return to the loading state when replacing a smaller picture.
- 2026-12-23T16:58Z Kit T865 reports 14 first-frame checks passing on arm64 Linux with a proposed renderer patch, including display scales 1.5 and 2. Fitted size arrived after about 7 ms instead of 160 ms. The viewer’s facts-first ordering is being checked separately. This patch is outside the current Kit integration.
- 2026-12-23T17:10Z Kit reports a first-frame trial with document dimensions known 40 ms after the first render. The window had a fitted size about 4 ms later. Both 1.5 and 2 scales showed the picture on the first frame in an arm64 test. The picture was simulated at 20 ms. The proposed renderer patch and actual decoder timings are still separate.
- 2026-12-23T17:14Z unblocked: Use the measured four-millisecond layout delay from Kit to check how the viewer handles cancellation with real image reads in isolation. The full window still needs the renderer change.
- 2026-12-23T17:16Z Checking the four-millisecond layout interval against the two scratch viewer strategies. No running development machine has the installed picture helper. Checking whether the existing tools can run it without installing anything.
- 2026-12-23T17:17Z Built the existing JPEG helper offline in an arm64 development machine using cached libc and system libraries. Confirmed a real sandboxed facts result and a 1080 × 810 raster from a generated 4000 × 3000 JPEG. Replaying the viewer with simulated layout and host pixel registration.
- 2026-12-23T17:19Z Ran 96 generated viewer opens with the real sandboxed JPEG decoder on arm64 Linux. Each strategy had six opens per scale, size and facts condition.
  - At 1.5× and 2× all 24 matching layouts kept one read with the conservative strategy. Canceling at dimensions always took two. In 12 matching cases with forced missing facts it discarded a complete decode.
  - Larger layouts took two reads either way. With facts, median checked pixels at 1.5× took 100.0 ms versus 72.5 ms keeping the first read until measured, and 108.5 versus 95.4 ms at 2×. Shared load limits timing comparisons.
  - The 4 ms simulated viewport timer delivered at median 5.0 ms. Real file opens and closes matched at 168 each. All 108 simulated pixel registrations released, peak 12 MiB. No native frame or installed launch checked.
  - Recommend keeping the first read until the viewport needs more detail. A missing facts helper can leave a smaller picture to replace. Check for a loading transition on a real window.
- 2026-12-23T17:20Z I read the paired runs. For all 24 matching-size opens the second approach kept one decoder request instead of two. Keep the opening read until measured dimensions call for more detail. With no early dimensions, a larger image can still cross the first-frame deadline. Real frame timing remains open.
- 2026-12-23T17:20Z blocked: The measured decoder trial is complete. The real Preview window still needs the T865 renderer change with T668 and T912, then frame checks on Linux arm64 and x86_64. Installed opening also needs the read-only grant.
- 2026-12-23T18:04Z The first part of T865 and the T912 picture facts are on main in 171946f81. Kit confirms the first frame at the measured size still waits for a later renderer pin. T920 adds the read-only declaration, with enforcement tracked separately.
- 2026-12-23T19:00Z Kit has assembled the early layout change in 3818613bc. T865 reports a first arm64 hosted check of Kit at 797a9e7a8. Try the single-image window against this combined source with generated input. Keep the second-document and PDF choices, registration and installed launch separate.
- 2026-12-23T19:01Z unblocked: Trying the reviewed single-image viewer on Kit 3818613bc. Preparing the first-frame recording with generated images while a native build is unavailable.
- 2026-12-23T19:02Z The reviewed Preview and useDocument can now consume all three Kit interfaces on one revision. Keep measurement off the placeholder until the first sizing hint, and use settled measurements for enlargement.
  - The hosted runner needs the matching native module and compositor. Its frame trial will use generated pixels. Running the real JPEG helper separately in the existing isolated fixture.
- 2026-12-23T19:04Z Scoped TypeScript and 25 Preview tests passed. Two file-opening tests need native Kit. The prior generated-host cases passed on 3818613bc, including an old result after close.
  - With real sandboxed JPEG reads on arm64 Linux and a simulated 4 ms layout, all 16 generated 12 MP opens at 1× and 2× passed. Each matching size used one read. A larger viewport used two in sequence.
  - All 24 handles closed and all 20 simulated pixel registrations were released. These are decoder checks, not first frames.
- 2026-12-23T19:08Z The viewer kept a failed enlargement as its next Fit target. Retry now uses the settled viewport, and an error stops automatic retries.
  - Generated 6000 × 4000, then 1152 × 768 fit and 684 × 448 retry, passed for noRoom and tooLarge. Both retries required the actual Zoom to Fit command.
  - While a larger read runs, the same open image stays visible. The mock host measured peak registered pixels of 5,288,544 bytes at 1× and 21,154,176 at 2× during overlap. Closing released both the displayed and late pictures.
- 2026-12-23T19:11Z Signed 05a258eee locally on kit/t910-preview-window from Kit 3818613bc. Only Preview and useDocument changed. Apps has the local command for both hosted runs.
  - Generated host passed retaining the same image through a canceled refinement and discarding it on changed file facts, failure, supersession or close. The final dimensions replaced a provisional hint.
  - Repeated all 16 arm64 sandboxed JPEG cases with simulated layout after the fixes. Closed 24 handles and released 20 registered images. The scratch first-frame bundle built locally without warnings. No native window or hosted job started.
- 2026-12-23T19:11Z blocked: Awaiting the Apps coordinator’s native first-frame runs on arm64 and x86_64. The installed read-only handoff is separate.
- 2026-12-23T19:12Z unblocked
- 2026-12-23T19:12Z Verified the signature of 05a258eee and matched the hosted trial’s source patch to that commit. Started gh-51415722275 on arm64 and gh-51415757234 on x86_64 from Kit 3818613bc.
  - The private compositor will use generated pixels with controlled timing. Both runs build the native module. Check by 19:30 UTC. The installed app and real file grant are separate.
- 2026-12-23T19:19Z The arm64 trial gh-51415722275 showed a 320 × 200 image centered at its original size on the first frame in a 500 × 320 window. Resize passed. The process was still running five seconds after the compositor sent Close.
  - The trial stopped before the other sizes. Checking window closure and app lifetime independently. The image came from a controlled reader.
- 2026-12-23T19:20Z The private compositor requires its test input flag to accept the Close command. The first fixture omitted it and did not inspect the reply. The standard single-window Kit lifetime expects onClosing with reason closed and process exit. Preparing a scratch correction with per-case diagnostics.
- 2026-12-23T19:20Z Correction to the first diagnosis. The trial requested Close from the compositor and discarded its reply. The compositor rejects that command with test input off. The headless sizing session omitted that setting.
  - The timeout alone tells us nothing about Preview shutdown. Enable the same test mode as Kit’s lifetime check on the isolated runner, and require the compositor to confirm Close before checking exit.
- 2026-12-23T19:21Z The revised scratch command passes shell and Python syntax and built a local bundle without warnings. The original signed source diff is unchanged. It checks the compositor reply, surface disappearance, process exit and both close callbacks. Later cases run even if one fails. Sent to Apps for review.
- 2026-12-23T19:21Z Reviewed the revised headless check. It requires a positive reply to Close, no remaining window, the closed reason and a clean exit. Started gh-51417731424 on arm64, on the same code as before. Check by 19:40 UTC.
- 2026-12-23T19:25Z Original x86_64 run gh-51415757234 reproduced the first frame, resize and unconfirmed Close timeout. It measured 10.33 ms from image facts to the layout callback for the small case. The revised close check is running on arm64.
- 2026-12-23T19:30Z On arm64 gh-51417731424, all eight cases passed with the real private compositor and a controlled picture reader. The dimensions at scales 1 and 2 agreed. A small picture stayed centered at 320 × 200, the ordinary picture had 864 × 540 points and the large picture fit 1152 × 768.
  - Late dimensions left the shown 920 × 620 window unchanged. Each close was accepted and the surface disappeared, with one closed notification and exit 0. Facts to layout took 7.31–7.77 ms for timely images and 4.57–4.68 ms for late images.
  - Started x86_64 gh-51419339790 on 3818613bc. Check by 19:51 UTC.
- 2026-12-23T19:30Z checked: Exercise opening a small, ordinary and oversized image at both display scales. Record the first frame size, the content size and the behavior if dimensions arrive late.
- 2026-12-23T19:41Z Read x86_64 gh-51419339790 on 3818613bc. Eight of eight passed. The same four window sizes held at both scales as on arm64. Each close was accepted, the surface disappeared within 24.1 ms, and the process exited cleanly with one closed event.
  - Facts to layout took 8.73–9.74 ms for timely images and 5.42–5.51 ms for late ones. This used a controlled picture reader. Installed document grants, real decoding and a launch from the image remain open.
- 2026-12-23T19:43Z T912 picture facts are on main. The remaining end-to-end check uses an actual granted document. T920 and T844 cover declaration and grants. The T643 manifest must keep the 500 × 320 minimum.
- 2026-12-23T19:43Z checked: Check the first-document path, resizing and closing against the reviewed viewer. Record any missing public Kit support, the remaining installed checks and the two Linux results before landing.
- 2026-12-23T19:43Z blocked: The controlled trial passed. Review against the settled T643 design and current Kit before joining the viewer. Installed opening depends on T844. No document registration here.
- 2026-12-23T23:56Z started: Reviewing the signed window trial against current Kit and T849 after layout approval. Keeping zoom interaction work with T1120 and T1118.
- 2026-12-23T23:58Z The signed trial changes only preview.tsx and useDocument.ts. Current main carries the same T849 source as its parent. T643 and T1014 both use a 500 × 320 minimum and a 920 × 620 fallback. Main has no launch declaration yet.
  - Kit added Window.title for desktop and assistive clients after the trial. Preparing a small title follow-up in scratch. Host idle was 0% across two checks.
- 2026-12-23T23:58Z unblocked: Reviewed layout approved by owner on T643. Checking the separate trial against current main without changing the registered sample.
- 2026-12-24T00:01Z Verified the signature and reapplied just 05a258eee to an isolated copy of main 5f5a9aa19. Both source hashes match. Its parent, T849 and the current Preview app share the same source tree. The older trial branch has unrelated history.
  - Added a one-line proposal in build/t910/review to pass the drawn title to Kit Window for the desktop and screen readers. The T1014 launcher example also predates byte paths from T663. The viewer already accepts bytes.
  - Three samples showed 0% host idle. The bounded Linux slot check timed out. No new type, structure, app or visual tests ran. Installed first open remains with T844, T1016 and T1017.
- 2026-12-24T00:01Z blocked: Awaiting Apps review of the window-title proposal and checks with the current Kit tree. The product manifest and installed grant remain separate.
- 2026-12-24T00:02Z Host samples showed no idle time and the local check could not get a slot. Running scoped types, structure and the existing Preview tests on hosted arm64 gh-51469123308. The trial tree differs in Kit documentation only before applying the two Preview files and the title change. Check by 00:16 UTC if pending.
- 2026-12-24T00:05Z unblocked: Apps approved integration after the arm64 hosted check validated the two source hashes, types, structure and 26 existing checks. Signing just the viewer change and title update on the reviewed main revision.
- 2026-12-24T00:05Z Reviewed both changed sources with Window.title on hosted arm64 gh-51469123308. Source hashes matched. Scoped types, five structure checks and 26 existing tests passed. The no-decoder test skipped because the Linux helper was available. No gesture or installed launch result.
- 2026-12-24T00:06Z Signed c5cc982f3a3ae80c939d869f5adf429776dc0f91 locally on kit/t910-integration with parent 5f5a9aa19ba0f2cc495ee5c9a193e91bfeb624c1. Git verified the signature and the worktree is clean.
  - Only preview.tsx and useDocument.ts changed. Both hashes match the hosted arm64 candidate. No push, workflow or launch.
- 2026-12-24T00:06Z blocked: Waiting for joint Kit verification on both Linux targets and coordinator landing. T1120 covers the zoom interaction separately.
- 2026-12-24T00:06Z Apps verified the signed two-file change, compared the two sources with the hosted run and sent c5cc982f3 to Kit. Keep this first-image window separate from the motion design in T1120.
- 2026-12-24T00:12Z Kit included the approved opening change as 1e84cfb22 in its seventh integration tree. The Mac passed types and 25 plain tests with two skips. Both Linux results are pending.
- 2026-12-24T02:50Z Verified that 1e84cfb22 in kit/joint-g0 carries the reviewed c5cc982f3 change. Applying the eleven Apps changes to main reproduced every Apps file at 5064ce351. The shared Linux checks are still pending.
- 2026-12-24T04:11Z In shared Kit run 51506102329 at 02425fd8d. Applied the 17 Apps changes to main separately and matched the complete Apps source tree. Arm64 was still running at 04:08 UTC. The x86_64 jobs follow it. T1212 tracks the joint follow-up.
- 2026-12-24T05:06Z unblocked
- 2026-12-24T05:06Z Landed as d8c3c17a4 on main. Compared all of apps and kit at 3687a4105 with the tested 02425fd8d8. Both match. Read the arm64 and x86_64 results of 51506102329. Each passed 630 app tests and 65 Files window checks. Two tests for an absent decoder skipped on each.
- 2026-12-24T05:06Z done

## Result

Preview sizes the first window from the image dimensions and shares its title with the desktop. One image pixel maps to one point at Actual Size. A late answer leaves an already visible window alone.

The development image launch, window choices and gesture review remain separate in T844, T685 and T1120.
