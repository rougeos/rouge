---
id: T3006
title: Web view: match Rouge cursors 100% across all web cursor types
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-02T02:57Z
---

## Goal

Every cursor shown over a web view must match Rouge's own cursor set 100%, with zero fallback to Chromium, Blink, or generic X11/Adwaita bitmaps.

Owner (2026-12-31): "Webkit feedback: we need to make sure the cursor matches the ROuge cursor 100%."

This applies to our current web view and is a hard requirement for the from-source Chromium web engine (Step 5, T3001):

- Map every standard CSS/Blink cursor type (default, pointer, text, vertical-text, move, grab, grabbing, all resize directions, not-allowed, no-drop, crosshair, cell, copy, alias, context-menu, help, wait, progress, zoom-in, zoom-out, col-resize, row-resize) directly to Rouge's own cursor shapes (coordinating with T160 for any remaining un-drawn Rouge cursor kinds).
- Preserve correct HiDPI scaling and hotspots for both Rouge system cursors and CSS custom `url(...)` cursors.
- Ensure cursor updates cross the web view / compositor boundary without flicker or stale shapes when moving between web content and native chrome.

## Done when

- [x] Every standard CSS cursor type over a web view resolves to Rouge's own cursor shape (no Chromium/Blink/Adwaita default cursor bitmaps), with any missing Rouge cursor kinds tracked or completed via T160
- [ ] HiDPI scaling, hotspots, and CSS custom url(...) cursors render accurately and hand off cleanly between web content and native UI
- [ ] Verified in both the current web view and carried forward as a required acceptance check in the from-source Chromium web engine (Step 5)

## Log

- 2027-01-01T07:14Z Read in the code, not tried: today's web view already turns each standard cursor of a page into one of ours by its kind, and never takes the engine's picture (web-cef, view.rs). What is missing:
  - A page's own picture, url(…), is not taken over: our plain arrow shows in its place. Its picture, its point and its scale must reach the compositor, with a bound on the size.
  - no-drop shows as not-allowed. Whether it has a shape of its own belongs to T160.
  - A check that walks every kind over a real page, and the change from page to window and back, is not there.
- 2027-01-01T07:57Z started: Piece 1: a check that walks every standard CSS cursor over a real page under our compositor, then the repairs it asks for
- 2027-01-01T08:01Z Piece 1: the check is on kit/t3006-web-cursors (packages/web/test/web_cursors.py, 83859e3c4d); first runs, of today's code, on arm64 and x86_64 are under way (53110183544, 53110191205). A design page for a page's own picture is written, nothing of it built.
- 2027-01-01T08:31Z Every standard CSS cursor already showed as ours on today's code (all 36 values, scales 1 and 2, both processors; 53110183544, 53110191205). Two faults were in the crossings instead: an old page shape showed for a moment on the way back from our own elements, and a drag from the page lost its shape beside it. Both repaired on the branch; zoom-in taken out is seen red (53112429831), and the checks without the first repair too (53112434233).
- 2027-01-01T09:11Z Piece 1 is ready for review on kit/t3006-web-cursors at 51f606e791.
  - Hosted: the whole check 122 of 122 on arm64 (53114251028) and x86_64 (53114264264). Red with zoom-in's mapping out (53114255470, 53114268805) and with the forgetting of the old shape out (53114259667, 53114273382).
  - Kit run 53113457978: only behaviour-7's password-call fault of the base, on both processors, red.
  - Not done: a page's own picture (design only), macOS behaviour, the Chromium engine.
- 2027-01-01T09:11Z checked: Every standard CSS cursor type over a web view resolves to Rouge's own cursor shape (no Chromium/Blink/Adwaita default cursor bitmaps), with any missing Rouge cursor kinds tracked or completed via T160
- 2027-01-01T09:11Z Read by the coordinator: 51f606e791 on kit/t3006-web-cursors is good and joins build 91. Every standard cursor over a page was ours already; two faults at the page's edge are repaired (an old shape on the way back, and a drag that lost its shape beside the page).
  - What is left is a page's own picture. Its design is accepted, and the work on it begins now.
- 2027-01-01T09:12Z t3006-page-picture started: a page's own cursor picture, on kit/t3006-page-picture. First the three measurements of the design (pixel format, size in pixels or points, Blink's limit), in hosted jobs.
- 2027-01-01T09:39Z t3006-page-picture measured on our pinned engine (arm64, gh-53119506731), and the design holds:
  - pixels are BGRA with colour already multiplied by alpha (half red came as 0,0,128,128);
  - size and hot spot are in the picture's pixels, with the image-set factor beside them (2x: '5 7' came as 10,14), the same on a 1x and a 2x screen;
  - the engine takes up to 128 points a side (128 px at 1x, 256 px at 2x) and gives the page's next cursor past that (129, 200, 256 and 258 at 2x).
- 2027-01-01T11:20Z t3006-page-picture: kit run 53123723616 (2ffcaa2470) is red only in behaviour-7 arm64, password-call.ends, a known fault of main and not ours.
  - The pointer picture's own check is a hosted job: on arm64 (gh-53125984642) the unit bounds are each seen red, but 7 of its screen cases fail at 1x and at 2x with the code as it is; reading them now.
  - Left: fix those, see each screen rule red on arm64 and x86_64, a last kit run, report.
- 2027-01-01T11:21Z t3006-page-picture: every screen rule was seen red on arm64 (gh-53125984642). The failures with the code as it is were the check's own (a box unreachable while the page is clipped, edge pictures larger than the engine keeps there); fixed in f6ac7661af.
  - Waiting on the screen runs gh-53131235087 (arm64) and gh-53131248086 (x86_64), about 45 min; then a last kit run and the report.
- 2027-01-01T12:07Z t3006-page-picture: second screen run (arm64, gh-53131235087): each screen rule red with it taken out; with the code as it is 12 cases were still red, on the check's side (the engine refuses a picture over the view's edge itself; the arrow read over two grounds) and one still to be read (after the page goes).
  - Check corrected; waiting on gh-53136168859 (arm64) and gh-53136180254 (x86_64), about 40 min. A third red of this check with the code as it is: I stop and report.
- 2027-01-01T12:41Z t3006-page-picture: third screen run on arm64 (gh-53136168859): every screen rule red with it taken out; one case red with the code as it is, a real one: after the page goes to another under a still pointer, its picture stays.
  - The fix is on the branch (5b41af34d5, not compiled, not run). Stopping there as told; waiting only for the x86_64 half of the same run (gh-53136180254), then the report.
- 2027-01-01T13:03Z t3006-page-picture stopped at 5b41af34d5 and reported to the coordinator. The x86_64 screen run (gh-53136180254) matches arm64 as far as it got before its 45-minute limit.
  - Left: one more run of the screen check for the fix on both processors, and reading kit run 53141733173 (web engine and debug check jobs green so far).
- 2027-01-01T13:40Z Second piece, for desktop 93: with the fix for a page that goes, the screen check is green on x86_64 (196 of 196, gh-53142435262), each rule red with it taken out. The arm64 repeat is running (gh-53146181796)
- 2027-01-01T13:50Z Second piece: the screen check is green on both processors with the fix (196 of 196 each; gh-53146449942, gh-53142435262). Left for desktop 93: one more bound in the app, and a reading by someone who did not write it
- 2027-01-01T13:51Z t3006-page-picture: taking up the two additions (a bound on the app's side on how often pictures come; a look again when a frame is drawn, if small). Merging kit/joint-92 first.
- 2027-01-01T13:53Z t3006-page-picture: the app's side now has its own bound on how often pictures come, with its two unit tests; merged with kit/joint-92. Not built as asked: a look on every drawn frame is more than a few lines (web-view.md says what is looked at and when). Unit tests and the screen check on both processors are running as hosted jobs.
- 2027-01-01T14:20Z t3006-page-picture: the first unit and screen jobs of this round did not compile (an error of mine in the new code); fixed. Running now: unit tests gh-53150224031 and the screen check on both processors.
- 2027-01-01T14:43Z t3006-page-picture: unit tests green on 925a0ef1a5, the app's pace and the unfinished picture each seen red without its rule (gh-53150224031); the screen check 196 of 196 on arm64 (gh-53150908216) and x86_64 (gh-53150920737).
  - Now the kit run with both processors: 53153555544.
- 2027-01-01T15:32Z t3006-page-picture: kit run 53153555544 on 4e3e827e62 is green on both processors and macOS, no FAIL. Done with this piece; reported to the coordinator.
- 2027-01-01T15:34Z Second piece read by the coordinator: right, with two comments to put back in their place and one thing to measure (what a large picture costs at each move of the pointer). Its kit run is green on both processors and macOS (53153555544). Two readings by people who did not write it are under way; then it joins desktop 93
- 2027-01-01T15:34Z t3006-page-picture: taking up the coordinator's three points (the cost of one look, two comment and layout slips), then merging kit/joint-93 and the unit tests on both processors.
- 2027-01-01T15:39Z t3006-page-picture: the four findings of the first outside reading are repaired (2ae98163c0), with the coordinator's two layout points; kit/joint-93 merged. Unit tests with the rules taken out run on both processors, and the timing of one look (gh-53159684799).
- 2027-01-01T15:41Z Both outside readings are in. What is real in them is being repaired, each with a check that is red before; then it joins desktop 93
- 2027-01-01T15:55Z t3006-page-picture: the coordinator's further points are in with their checks (c4376c5649 and after); unit tests with each new rule taken out, then the screen check, run next on both processors.
- 2027-01-01T16:34Z t3006-page-picture: unit tests with each new rule taken out (both processors) and the screen check are running as hosted jobs.
- 2027-01-01T17:16Z t3006-page-picture: unit tests pass on both processors with each new rule taken out in turn and failing its check; the screen check is 196 of 196 on both; clippy is clean (also of the engine's program). A last run of the unit tests on the head commit, macOS included, is going.
- 2027-01-01T18:08Z t3006-page-picture: unit tests pass on both processors on the head commit. The macOS job of them ran into its 45 minutes with no output; running the surface tests alone there (dev profile).
- 2027-01-01T18:15Z t3006-page-picture: done with this piece, head 81ccd31f6d; unit tests and the screen check pass on both processors, clippy is clean, the surface tests pass on macOS. Reported to the coordinator.
- 2027-01-01T18:16Z Read by the coordinator and joined into desktop 93 (8bc1c71e8f): a web page's own cursor pictures. Every rule from the two outside readings has a check that is red without it, but for one that no picture can reach. The screen check is right 196 of 196 on both processors; macOS' surface tests pass.
  - Known and left: after back, forward or reload the arrow may stay under a pointer that does not move, until the page says its cursor again.
  - Left: desktop 93 on main, and seen once on an image
- 2027-01-01T18:57Z Desktop 93's whole run: the test of a pointer picture's bounds failed on arm64 and on macOS. It multiplies the largest sizes and overflows in its own sum, before it asks the code anything. The code refuses such sizes first, so the product is right. Repaired in the test (db63b2df28); the lines after that place run for the first time now
- 2027-01-01T19:14Z On main with desktop 93 (7ee7867797). It is looked at once on image 43, then closed
- 2027-01-01T20:56Z Landed with desktop 93. Open until it has been seen on image 43 on the M1 Air
- 2027-01-01T22:36Z On main with desktop 93, and image 43 that carries it was released today. Nothing is being worked on here: it waits to be seen once on image 43. The test PC is paused by the owner, so that look is on the M1 Air, once it has that image
- 2027-01-02T00:16Z No work is going on here: it is on main, and waits to be looked at on the test PC's next image, after the turns of OS and Apps
- 2027-01-02T00:38Z Image 43, x86_64 VM, page typed into Cosmos from the person's own loopback: over a real page 34 CSS cursor values show Rouge's own shapes and none shows nothing (gh-53221474413).
  - The page's own picture (cursor: url) showed the arrow at the one look taken. Being repeated before it is called a fault.
  - Correction: my earlier white view was from a server at the guest's own address, which Cosmos did not reach in 4 of 4 tries. It is not the image: image 40's Cosmos check passes 13 of 13 on 43 (gh-53219723131), and the page painted 12 of 12 from the loopback.
- 2027-01-02T00:54Z Image 43, x86_64 VM: a page's own picture (cursor: url) showed our arrow at every look, 17 of 17, the picture inside the page and as a file of the server (gh-53221474413, gh-53224146376). The desktop commit of the image holds the feature. Cause not known.
- 2027-01-02T01:12Z Image 43, x86_64 VM: Cosmos reaches another machine on a private network (ports 80 and 8000). It does not reach this computer's own address, as the person's network is designed: white and loading for over 150 s, then the error page (gh-53225950226).
- 2027-01-02T01:17Z Image 43, x86_64 VM: why the page's own picture shows our arrow: it does so only while the window is framed (rim drawn), 4 of 4; with the window filling the screen the picture shows, 4 of 4 (gh-53227074519). Task T3177 (kit).
- 2027-01-02T02:57Z assigned: kit-coordinator
- 2027-01-02T02:57Z Nobody is at work on this now. The 35 named pointers are on main; left are the page's own pointer picture in a framed window (T3177) and the look at it on a real computer, when the test PC is Kit's turn
