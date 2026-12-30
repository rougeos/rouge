---
id: T2774
title: Web view: the first picture an app is told of is one of the page, not a blank one
status: in-progress
owner: apps-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T13:54Z
blocked: Waiting for Kit to review and land kit/t2774-webview-first-frame at ae99123bdf. Kit 52753690082 passed on the same commit after the arm64 repeat.
---

## Goal

Found while looking for a lost press (T2686): the engine's first picture of a page can be blank, white or black, some milliseconds before the page has painted anything. The view tells the app of it as the first frame (onFirstFrame), and shows it.

To find out first: whether a person sees a white or black flash as a page opens, above all in the dark appearance. The start times measured with this event may also be a little too good.

## Done when

- [x] It is known, from pictures frame by frame, what a view shows before the page's first paint, light and dark, on Linux and macOS
- [x] A page that opens shows no flash of another color; until it has painted, the app's own background stays
- [x] onFirstFrame tells of the page's own first picture, with a check that is red without it

## Log

- 2026-12-30T12:24Z started: The lead coordinator delegated this temporarily to Apps. Measure the pictures before the page paints on kit/t2774-webview-first-frame, including both appearances. Kit reviews and lands.
- 2026-12-30T12:26Z Traced the first-frame event to receipt of any picture, including a popup, before the view has opened or presented the buffer. The engine currently forwards every paint. Testing a local page held before its first paint and recording each picture at the app’s surface.
- 2026-12-30T12:28Z Started baseline trials on dc3be0119f with the real engine and a local page whose stylesheet takes 350 ms. Linux arm64 gh-52749906708 and macOS arm64 gh-52749938361 save each surface picture. The page can be teal, white or black.
- 2026-12-30T12:29Z Added an x86_64 trial gh-52750049588 that records Chromium’s own main-frame paint events beside the surface pictures, to compare them with earlier loading events.
- 2026-12-30T12:30Z The hosted Linux image lacks the openssl command. The first arm64 trial stopped before running the check. Resubmitted with Python’s built-in decoder on arm64 gh-52750254291 and x86_64 gh-52750264955.
- 2026-12-30T12:32Z The light and dark application-window trial is running on Linux arm64 in gh-52750412548. A separate deterministic test sends a popup before the main picture and checks that the view gets that picture before the event. Comparing old and new event order in gh-52750620851.
- 2026-12-30T12:34Z macOS arm64 gh-52749938361 on the old engine gave one picture each for four openings. All 16,000 pixels matched each requested page color. No earlier blank reached this surface. The cold page took 3,460 ms, the warm teal page 417 ms. The light and dark window check is gh-52750936856. Linux arm64 gh-52750912140 tries waiting for Chromium’s main document paint.
- 2026-12-30T12:35Z The hosted window script named a Yarn install in the macOS section, which skipped the Linux dependency setup. Repeating with that step on both systems in gh-52751100849.
- 2026-12-30T12:35Z Confirmed wrong event order and the correction in Linux arm64 gh-52750620851. The old code wakes the app before presenting the popup. The new code presents the main picture before waking it once. All 96 active library checks passed, 9 ignored.
- 2026-12-30T12:36Z Baseline reproduced on both Linux processors. Of four openings per processor all eight first events came too soon. Arm64 sent an entirely white 160 × 100 picture at 444 ms and teal at 745 ms. On x86_64 the same pair came at 419 and 724 ms. A real black page also started with white. Chromium had already reported the document and title before the white picture.
- 2026-12-30T12:37Z The x86_64 trace shows Chromium sometimes starts reporting a visit after its navigation and through first load without a firstPaint message. Comparing two consecutive animation callbacks in a private script context on the main document in gh-52751451537.
- 2026-12-30T12:39Z Expanded the real-engine fixture in gh-52751710365 to cover about:blank, an empty page, a transparent page, a stalled image, a refused first address, hiding then showing, strokes and a page changing its own animation functions.
- 2026-12-30T12:41Z Confirmed a visible flash in Linux arm64 window captures gh-52751100849. With the stylesheet still withheld, dark frame 30 was #121212. Frames 32 through 42 sampled at each present showed a white 384 × 320 area on that background. Frame 44 showed the teal page after release. White matched the app in light appearance, masking the same early notification.
- 2026-12-30T12:42Z I checked the composited Linux pictures in gh-52751100849. Frame 30 still shows the dark app while the first-frame time is already visible. By frame 32 a white rectangle covers the web view. Frame 44 shows the page color. In the light appearance the same white matches the window.
- 2026-12-30T12:42Z The lifecycle-only trial gh-52750912140 withheld every picture. On x86_64 gh-52751451537, using two animation callbacks in an isolated context and requesting a fresh picture after them fixed all four cases. The first surface pictures were teal, white, black and teal. Each event followed its picture.
- 2026-12-30T12:44Z Trying a separate range of requests for first paint, leaving free strokes alone. A missing response has a recovery tied to this document after loading ends. Hosted x86_64 trial gh-52752491812 includes these changes.
- 2026-12-30T12:46Z macOS arm64 gh-52750936856 showed no early picture. Dark frames 7–56 stayed #121212 and 58 showed the page. Light frames 7–140 stayed white with the first callback pending. Extending the next cold recording through the first picture. Linux arm64 gh-52751710365 also passed the nine extra openings, including a page that painted in 52 ms while its image was still loading.
- 2026-12-30T12:47Z Testing the final regression on the same Linux arm64 runner, unchanged engine then corrected engine, then with the main document callback and the final reply deliberately omitted in turn, gh-52753020824. I moved recovery into the handling of the Loading event to keep the failed-visit task’s change to the load observer independent.
- 2026-12-30T12:47Z Reproduced in the full Cosmos window on arm64 as well, gh-52751756798. With the test page waiting for a style sheet, the dark pane turned white in frame 18 and remained white in every sample through frame 28. The tab and toolbar stayed dark. Both appearances reached the intended color.
- 2026-12-30T12:48Z The macOS candidate trial gh-52753223486 runs the real-engine color checks and records both windows until the page appears, with up to seven extra seconds for a cold launch.
- 2026-12-30T12:48Z The negative request ids worked with Chromium on x86_64, gh-52752491812. First pictures came after the stylesheet by 4, 16 and 15 ms. All nine extra cases passed, with the stalled image’s page at 47 ms before load completed, a failed first address at 87 ms and a hidden page at 717 ms after showing it at 700 ms.
- 2026-12-30T12:50Z The patch applies with one line of context to each of the current T2732 and T2777 trees in a dry run. Loading schedules recovery before taking the state lock. A document reported unusually late, after its load ended, renews its own recovery.
- 2026-12-30T12:50Z Signed ae99123bdf on kit/t2774-webview-first-frame. The engine asks for a new picture after the main page has had a chance to draw. The callback follows delivery to the main surface. Includes a popup ordering check in the regular suite, a real-engine regression and a note for app authors.
- 2026-12-30T12:51Z Pushed ae99123bdf to kit/t2774-webview-first-frame for full Kit checks on arm64 and x86_64, with macOS. No desktop sources changed.
- 2026-12-30T12:51Z Kit run 52753690082 is under way on ae99123bdf, with both engine checks, both Linux builds and macOS running. Checking the whole result with a 31 minute limit.
- 2026-12-30T12:51Z On the pushed head, Linux arm64 window captures and the first-picture test are gh-52753736826. The pinned engine’s first-picture, profile and stroke checks are gh-52753790434 on arm64 and gh-52753763440 on x86_64.
- 2026-12-30T12:54Z Real-engine regression confirmed red then green on one arm64 runner, gh-52753020824. Old code sent white and notified at 492 ms, 280 ms before CSS. The new first pictures were teal, white and black, 15, 18 and 13 ms after CSS. With the document callback then the final paint reply deliberately dropped in turn, both static pages recovered after 1,004 ms with the correct color. Clippy passed.
- 2026-12-30T12:54Z checked: onFirstFrame tells of the page's own first picture, with a check that is red without it
- 2026-12-30T12:57Z Checked every pixel of the 384 × 320 page area and the callback display in all 59 old Linux and 102 old macOS window captures. In Linux light the callback appeared at frame 34, nine samples before the page. In dark it appeared at 27 with six fully white samples from 32 to 42. The old Mac stayed on its app background in all 67 light and first 25 dark captures.
- 2026-12-30T12:57Z checked: It is known, from pictures frame by frame, what a view shows before the page's first paint, light and dark, on Linux and macOS
- 2026-12-30T12:59Z On ae99123bdf, Linux arm64 gh-52753736826 showed the correct background then teal, with the callback, across all 58 captures. Light changed at frame 57, dark at 46. macOS candidate gh-52753223486 reached teal in light frame 111 and dark 44. The cold light callback appeared four samples before teal, after releasing CSS. Separating surface receipt from window presentation next. Final macOS regression, profile and stroke checks are gh-52754889400.
- 2026-12-30T13:00Z Kit 52753690082 passed both web-engine checks, both Linux builds and both compositor builds. macOS and the Linux test jobs are running. The next macOS window trial will inspect the pixels entering the surface and the app’s window separately.
- 2026-12-30T13:02Z Both full Cosmos windows passed with ae99123bdf, T2777 at 44f6048bc1 and T503 at e3db9e0f52. Linux arm64 gh-52753745976 and x86_64 gh-52753773435 showed no intermediate white sample in dark mode. Both kept the failed address through a profile switch and recovered after correction.
- 2026-12-30T13:02Z The real arm64 engine passed first_picture, all seven profile tests and strokes in gh-52753790434 at ae99123bdf. The 88 measured stroke answers took a median 0.7 ms and at most 2.7 ms.
- 2026-12-30T13:03Z Matching real-engine checks passed on Linux x86_64 in gh-52753763440. All seven profile tests and the stroke suite passed, with 88 answers in at most 3.8 ms. The first picture was the requested color at each opening.
- 2026-12-30T13:09Z macOS gh-52754889400 on ae99123bdf passed first_picture and all six profile checks. One stroke timing exceeded its 200 ms allowance at 220 ms on the deliberately busy page. The next two took 25 and 18 microseconds and all other stroke cases passed. Repeating the full stroke suite and inspecting four windows starting dark in gh-52756639266.
- 2026-12-30T13:14Z The Kit workflow has 29 successful jobs so far, including macOS and both picture suites. The remaining Linux jobs are under the original 31 minute limit. The hosted macOS stroke repeat and window capture are still under way.
- 2026-12-30T13:16Z Kit 52753690082 has a red arm64 behaviour-2 check, launch-token.bare. A separate system-focus fixture expected an attention flag after another window kept focus. The x86_64 copy passed. Checking this failure and the policy for repeating the failed jobs.
- 2026-12-30T13:19Z Run 52753690082 attempt 1 completed with judged green and both architectures green except arm64 behaviour-2 and its collector. T2694 recorded the same launch-token.bare failure in run 52682617923. Started one rerun of failed jobs on unchanged head ae99123bdf, limited to 29 minutes.
- 2026-12-30T13:20Z Read the jobs of attempt 1. Both unit-rust jobs ran and passed the new popup order regression and the existing load-and-input check. Both shard 6 jobs report 65 web passes. The judged job 163291791116 lists 12 unjudged checks for disks, drag and drop, and launch isolation. None are web checks. The real-engine test is explicit and ran separately.
- 2026-12-30T13:23Z macOS gh-52756639266 passed the whole unchanged stroke suite. The busy-page wait was 183 ms. In four app openings starting dark, all seven surfaces sampled teal before presentation. The cold app’s callback said 2,337 ms after a teal surface at 2,332 ms, while the window kept its dark background through frame 113 and composited teal at 115. Window composition can follow the surface callback.
- 2026-12-30T13:23Z All 168 macOS window captures in the final trial contained exactly the app background or the page color throughout the view. The four transitions came at frames 115, 47, 65 and 48. All three completion items are verified. Only Kit’s repeat of the unrelated launch test is outstanding.
- 2026-12-30T13:23Z checked: A page that opens shows no flash of another color; until it has painted, the app's own background stays
- 2026-12-30T13:32Z GitHub’s shared API budget ran out during the Kit failed-job rerun. The last answer at 13:29 UTC was still running. No further query before the 13:38:34 UTC reset. The existing bounded wait continues.
- 2026-12-30T13:39Z Kit 52753690082 passed on unchanged ae99123bdf. Rerun 163292433706 passed launch-token.bare with attention true. The collector and judged 163302581552 passed, with the same 12 unrelated checks unjudged. Both Linux architectures and macOS are green. Branch ready for Kit review and landing.
- 2026-12-30T13:39Z Handed the branch and evidence to Apps for Kit review. The callback measures the first page picture received by the app. A newly started window may composite it later. Tested with software rendering on Linux and off-screen surfaces on macOS. Releasing the temporary listeners and mailbox.
- 2026-12-30T13:39Z I checked the final 42 successful jobs, the attention result on the repeat, the unchanged list of 12 unjudged cases outside the web checks, and the Mac pictures on both sides of the transition. The branch merges cleanly in separate trials with joint-81 at 61bede27ca and T2777 at 44f6048bc1. Sent to Kit for review and landing.
- 2026-12-30T13:39Z blocked: Waiting for Kit to review and land kit/t2774-webview-first-frame at ae99123bdf. Kit 52753690082 passed on the same commit after the arm64 repeat.
- 2026-12-30T13:54Z Read by the Kit coordinator and joined to Build 81 (kit/joint-81 at 2584f44128). It lands with that build's full runs.
