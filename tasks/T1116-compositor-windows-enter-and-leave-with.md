---
id: T1116
title: Compositor: windows enter and leave with the standard window animation
status: done
owner: t622-window-edge
area: kit
created: 2026-12-23
updated: 2026-12-27T10:41Z
preview: canvas kit/t1116-window-motion: Prototypes/Windows/Windows: opening and closing (try)
---

## Goal

A window comes and goes with the standard window animation on our desktop: any app's window, ours or not.

The owner, 2026-12-18, on the page to try such animations (T146): "I want to try something inspired by iOS 27 where we have a subtle 3D effect where the top of the window arrives first."

The owner, 2026-12-23, answering T620: "Just one thing to check: that 3rd party apps that hide their window until the content is ready can still play the standard window entry animation (that we're working on elsewhere) when going from hidden to shown."

The page to try it is in the canvas since T146 and T183, but nothing of it is in the compositor yet, and no task said so. This is that task.

First a design on a page, with the check of T620 in it. The look and its values are settled with the owner in a round before anything is verified.

## Thread

- 2026-12-23T23:50Z agent, iteration 1: This is the page as you left it: a window opening and closing, with the animations to compare.
  - Its desktop and windows are out of date. I am bringing them to today's look now, and they come as iteration 2.
  - You can already tell me about the motion itself: which animation is closest to what you want, and what bothers you in it?
- 2026-12-24T00:10Z agent, iteration 2: The desktop is today's now: the real menu bar, the real Files, the wallpapers with their tint, and the dock with its icons. Press Files in the dock to open its window, and the window's own close button to close it.
  - New among the animations: Standard, which is what our menus and panels do.
  - Which look do you want, and with which values? Turn on Hold a point and drag to stop anywhere in the motion. The line at the bottom of the page keeps the values, so you need not write them down.
  - My lean: Top first (tilt) out of the dock icon for a window opened from the dock, and Standard for every other window, as those have no icon to come from. Each closes the same way back. Is that split what you want?
  - One thing to know: a window that fades in from nothing is about 7% visible in its first picture and half visible after 66 ms. A look that starts more opaque shows its content sooner (Start opacity, under the desktop).
- 2026-12-26T12:32Z owner: The animation still looks very slow when blur is activated. Is this using the new blur optimizations that were worked on on main?
- 2026-12-26T12:32Z agent, state: seen
- 2026-12-26T12:32Z agent, state: checking which renderer the page runs with, and what its blur costs
- 2026-12-26T12:33Z agent: No. That work is in the desktop itself, and this page runs in the app framework on your Mac, which has a blur of its own. Here the whole desktop behind the window is blurred again in every frame.
  - On the desktop, the plan is to blur it once as the motion starts, and then move the window as one finished picture.
  - I am changing the page to do the same, so that you can judge the motion. It comes as iteration 3.
- 2026-12-26T12:58Z agent, iteration 3: The blur behind the two windows is now made once and then only moved along with them. Before, it was made again in every frame.
  - On your Mac, measured off screen, a picture of the motion with blur took 32 to 37 ms and now takes 16 to 24, about the same as with Opaque. I have not seen it move on a screen, so please tell me if it still stutters.
  - Two things differ. The translucent parts of the windows are a little less red over warm wallpapers. The first time you pick a wallpaper, give it about a second before you press Open: the blur is still being made.
  - The desktop itself is to do the same, but opening a window with blur is not built there yet, so I cannot promise its speed from this page.
  - Your turn, with Translucent on: which animation do you want? My lean is still Top first (tilt) from the dock icon, and Standard for every other window.
- 2026-12-27T03:37Z owner: Let's go with the standard animation. We will need work on the minimize animation though. Not sure if another agent is already working on this.
- 2026-12-27T03:37Z agent, state: seen
- 2026-12-27T03:39Z agent: Standard it is, for every window, including one opened from the dock. It is now being built into the desktop.
  - Nobody is working on the minimize animation yet. The dock's task has minimizing itself, but not how it moves. I have asked the coordinator to give it a task of its own.

## Done when

- [x] Measured with real apps (Electron with a hidden window, GTK, Qt, a browser, an app under XWayland): what the compositor sees when a window goes from hidden to shown, the first time and later, and that each of them can play the animation
- [x] A page in desktop/compositor/docs/proposals: when a window enters and leaves (opened, shown again, closed by its app, its app gone), what is drawn for a window that is already gone, what the keyboard and the pointer do meanwhile, Reduce Motion, what it costs a frame, and that it never makes a window wait
- [x] A round with the owner on the look and the values, in the canvas, from the page of T146 and the motion standards of D229
- [x] Built in the compositor and checked, with each check seen to fail

## Log

- 2026-12-23T23:49Z assigned: t622-window-edge
- 2026-12-23T23:49Z The owner, in chat, 2026-12-23T23:48Z: "I want to work again on window entrance animation. I don't see a blocked task for that. Can we make sure there's one in my inbox? Also, let's update that canvas with the latest changes we've made to the desktop/windows so that it looks up to date."
  - The round comes first: t622-window-edge puts the page in the owner's inbox as it is, then brings its desktop and windows up to date.
  - The compositor's half is t674-canvas-zoom's: every window appears in one place in the compositor, with its first picture already there, also when an app hid its window until it was ready or shows it again (T620's check).
- 2026-12-23T23:50Z preview: canvas kit/t1116-window-motion: Prototypes/Windows/Windows: opening and closing (try)
- 2026-12-23T23:50Z The compositor's half (t674-canvas-zoom): a page, desktop/compositor/docs/proposals/window-motion.md, on kit/t1116-compositor. Nothing is built past what its figures need.
  - A hosted job measures first: what the compositor sees as real apps hide, show, close and die, and what a tilt costs on both painters.
- 2026-12-24T00:01Z The page's desktop is today's now, on kit/t1116-window-motion (60bea9918), and waits for the coordinator's look at the pictures before iteration 2.
  - It is made of the desktop's own parts: the real menu bar, the real Files as the window that opens, Messages behind it, the settled wallpapers and tint, and the dock of T780's round with its icons.
  - The dock's files are a copy of kit/t780-dock in a commit of their own (28d6cf0ab): that copy never lands.
  - Another choice among the animations: Standard, the motion standard's Appear (D229), 250 ms in and 200 ms out with a 4% scale. The others and every control are kept; the controls are now above and under the desktop.
  - A finding: the renderer lost T182's change when it moved to its new version on 2026-12-21 (parked in T042, never taken up again). A window that fades or tilts has no blur since then, on main too.
  - The page draws the blur under the window instead, so it stays alive there with today's renderer.
  - Two plain tests fail on the branch and are left for the verification: one compares with numbers taken on the old small desktop, the other lists the motion in the dock's copy.
- 2026-12-24T00:04Z The compositor's page is written: desktop/compositor/docs/proposals/window-motion.md on kit/t1116-compositor (4fd96aa45). Nothing is built.
  - Measured on a hosted arm64 run: GTK 4, GTK 3, Qt, Electron waiting for ready-to-show, and two X11 apps. A window hidden by its app is destroyed for the compositor, and shown again it is a new one with its first picture there. So each can play the entrance, first time and later.
  - Its last picture can still be taken as it closes. The exception is an app that is killed: in software drawing nothing is left, and its window goes at once.
  - The tilt with a fade, software drawing, a window of 1200 by 800: 1.6 to 2.2 ms a frame at scale 1, 6.6 to 8.6 ms at scale 2. Three at once at scale 2 take 20 to 26 ms, over a frame, so there is a bound. With a graphics card it is not measured.
  - Out of the dock's icon: the compositor knows which press a window came from, but not where the icon is. The dock has to say it, through a small protocol.
  - Not done: Firefox was not tried, and nothing has played the animation yet, as it does not exist in the compositor.
- 2026-12-24T00:05Z checked: Measured with real apps (Electron with a hidden window, GTK, Qt, a browser, an app under XWayland): what the compositor sees when a window goes from hidden to shown, the first time and later, and that each of them can play the animation
- 2026-12-24T00:05Z checked: A page in desktop/compositor/docs/proposals: when a window enters and leaves (opened, shown again, closed by its app, its app gone), what is drawn for a window that is already gone, what the keyboard and the pointer do meanwhile, Reduce Motion, what it costs a frame, and that it never makes a window wait
- 2026-12-24T00:05Z The coordinator accepted the page. Its step 1 begins on kit/t1116-leaving, from kit/joint-f0: a window that goes leaves a last picture, with the standard fade our menus have (D229). It needs no choice of the look.
- 2026-12-24T00:05Z The coordinator read the compositor's page (4fd96aa45) and accepted it.
  - Decided there: full screen opens and closes at once in the first version; the perspective is a multiple of the window's height, so that one angle looks the same on every window; at most 4 million moving pixels in software drawing.
  - Being built now, on kit/t1116-leaving: a window that closes leaves as a last picture. It lands only after the owner's word on the look.
- 2026-12-24T00:10Z Iteration 2 is with the owner (kit/t1116-window-motion, 5cecdfdc6), after the coordinator's look at its pictures.
  - Since those pictures, two changes so that the owner judges what the compositor can build: the window moves as one picture with the blur of its place at rest, and the perspective is a multiple of the window's height, 3 times to begin with.
  - Checked off screen: the opening and the closing held at several points, light and dark; Loop, Close midway, Reduce motion and every kind but two (Fade and scale, From the dock) played live for several turns, with no uncaught error. Types are clean.
  - Not seen: the motion on a screen, and its smoothness there.
- 2026-12-24T00:11Z The two kinds left out of the live run, Fade and scale and From the dock, and an opening from the center of the screen on another wallpaper, played live off screen for 11 to 14 turns each: no uncaught error. Every kind has now been played.
  - Waiting for the owner's word on the look, in the thread.
- 2026-12-24T00:13Z kit/t1116-leaving a7031454f, first form of step 1: a window that goes, whatever its app, leaves a last picture with the standard fade (D229). It does not land before the owner's word on the look.
  - The picture is taken as the toplevel is destroyed, or just before the commit that takes the window's picture away. It holds the whole window: frame, corners, shadow, material and popups.
  - At once: a full-screen window, one the last frame did not show, one whose app was killed, and what is past the bounds (4 pictures and one screen's pixels in a quarter of a second).
  - In software drawing a large picture is first scaled, then faded.
  - A new check, window_exit, on both painters. The first hosted run is gh-51470815450: build, clippy, unit tests, the exits, then every other step, to find the checks that a fading window disturbs.
- 2026-12-24T01:01Z First hosted run of the window's fade, gh-51470815450 (arm64): clippy and the unit tests ran, and the pictures are right on both painters.
  - The check's four failures were its own: it asked the plain window to differ more from the background than the color I had chosen does. The pictures themselves were 0 apart.
  - Every other step that ran before the job's limit of 45 minutes passed unchanged, 155 of them. The rest of them are for the workflow's run.
  - A cost too high in software drawing: 7.4 ms a frame for 700 by 500. Likely the pictures' byte order, which pixman has no fast scaling for. Changed in 76bde3810.
  - Now running, gh-51478388519: the corrected check, the cost again, and 16 faults put in one at a time.
- 2026-12-24T01:29Z Second hosted run of the window's fade, gh-51478388519 (arm64): clippy, 301 unit tests and the exits all pass on both painters.
  - Software drawing, a window of 700 by 500 partway: 1.5 ms a frame more than without it, from 7.4 ms before the change of byte order; 1.2 ms where the target has the screen's order. The picture itself takes 0.2 ms to make.
  - Of 16 faults put in, 14 were caught. The two missed were holes in the check: its popup asked for no exit of its own, and passes that draw nothing were not counted. Closed in bff9cc193; gh-51482761919 puts those two in again.
  - Then the whole desktop workflow, so that a green run is ready for the owner's word on the look.
- 2026-12-24T01:43Z The window's fade, kit/t1116-leaving 4c0cb1dbc: the exits pass on both painters, and all 16 faults put in are caught (gh-51478388519, gh-51482761919, gh-51483858322).
  - The last one needed the probe to destroy a window and its popup in one batch.
  - The whole desktop workflow now runs on that head, arm64 and x86_64.
- 2026-12-24T01:58Z The desktop workflow is green on kit/t1116-leaving 4c0cb1dbc: run 51484912042, all four parts on arm64 and on x86_64, the portal and the touchpad.
  - The fade of a window that leaves is ready, with its pictures. It waits for the owner's word on the look.
  - The page has three small changes since it was accepted (kit/t1116-compositor 4951bfd6a). It has to land before this branch or with it, as the README links to it.
- 2026-12-24T05:05Z The page on the compositor's motion is on main in 8321c5d02. No code of it lands before the owner's word.
- 2026-12-24T09:51Z No word from the owner yet on iteration 2, ten hours after it was posted. The wait on the thread is running again.
  - The preview is ready to open: the native module it needs is kept, so a press builds nothing. The workflow keeps it until 2026-12-26T23:09Z.
- 2026-12-26T09:52Z For the compositor's half: with T828 the title bar's ground is drawn by the compositor itself, as our own windows' material is, and no longer by the painter's pieces. A window that leaves has to take it along. To agree between the two agents once the look is chosen.
- 2026-12-26T12:58Z Iteration 3, 634463527 on kit/t1116-window-motion: the page makes the blur behind its windows once.
  - The owner in the thread, 2026-12-26: "The animation still looks very slow when blur is activated. Is this using the new blur optimizations that were worked on on main?"
  - It is not: that work is the compositor's, and the page is drawn by the framework's renderer.
  - Cause: in every frame of a motion the page drew the whole desktop again under a 30 point blur over 1160 by 780 points, with the windows' own chrome blurs on top.
  - Now what is behind each window is a picture made once off screen, light and dark, and moved with the window.
  - Measured off screen on the Mac at scale 2, other work running, one held frame through to its pixels, median of 40, three rounds each: 32 to 37 ms before, 16 to 24 now, 22 to 30 with Opaque.
  - Pictures before and after compared, light and dark, at rest and held: the difference is in the translucent chrome, a little less red over warm wallpapers (14 of 255 on Files' bar in light, up to 46 at a window's edge in dark), as a picture stops at full red.
  - Not checked: how smooth it is on a screen. windows.test.mjs has two failures from the earlier commits of the round, left for the checks after the design is right.
- 2026-12-27T03:38Z The owner has chosen the look, in the thread, 2026-12-27: "Let's go with the standard animation. We will need work on the minimize animation though. Not sure if another agent is already working on this."
  - The compositor's half starts now (t674-canvas-zoom), on kit/t1116-standard, from main at 0ac2504d3. It takes the place of kit/t1116-leaving, which began from a joint tree and no longer merges cleanly.
  - First the fade of a window that leaves, carried over to today's main: several screens, the lock, the front window's own bounds.
  - Then the entrance: 4% smaller and from transparent, 0.25 s, about the window's middle. No tilt, and nothing out of the dock's icon.
  - Minimizing: T780 (the dock) has the minimizing itself. I found no task for its animation.
- 2026-12-27T03:39Z The owner has chosen the look, in the thread, 2026-12-27T03:37Z: "Let's go with the standard animation. We will need work on the minimize animation though. Not sure if another agent is already working on this."
  - Settled: Standard for every window, from the dock too. The tilt and the way out of the dock's icon fall away.
  - Its values, as the page had them when the owner chose: opening from 96% of the size and transparent, 0.25 s; closing to the same, 0.2 s; springs with no bounce, about the window's center, no travel. With reduced motion a fade alone, 0.15 s.
  - They are the durations and the scale of Appear in kit/docs/motion.md (enter-standard and exit-standard, without the blur of the -blur names).
  - The minimize animation is not part of this change. No task on the board has it: T780 has minimizing itself, and calls its animation a separate track in the owner's words of 2026-12-26. Passed to the coordinator to place.
  - The compositor's half is t674-canvas-zoom's, begun on kit/t1116-standard.
- 2026-12-27T03:39Z checked: A round with the owner on the look and the values, in the canvas, from the page of T146 and the motion standards of D229
- 2026-12-27T03:47Z The entrance is written, on kit/t1116-standard: a window's parts are drawn into one picture, its blur made once for its place at rest, and the picture fades and grows. Not compiled yet.
  - The fade of a window that leaves is carried over to today's main (74b28f27a): with two screens it leaves on the one that shows most of it, and a lock ends it. A hosted job (gh-52052117296) compiles that and runs both exits' checks now.
  - Next: the same for the entrance with its new check, window_enter, faults put in one at a time, then the desktop workflow. The lab only on the coordinator's word.
- 2026-12-27T03:59Z Third commit on kit/t1116-standard (817eaa3c7), a hosted job on it is running (gh-52053853204).
  - The job before (gh-52052862449) compiled the whole branch: 468 unit tests pass, 8 checks failed and one lint.
  - The 8 were faults of the checks themselves (a window that was never dragged to the second screen, a material given to a window not shown); both are changed, and the job says whether that was all.
  - Pictures of a window coming and going, at twice the size, on both painters: corners, shadow, blur and fill move as one.
- 2026-12-27T04:08Z All checks of the leaving and the entrance pass on both painters, 468 unit tests and the lint too (gh-52053853204, 817eaa3c7, hosted arm64).
  - On its own a window enters in 19 frames and about 0.36 s until the last trace, then no frame at all; its material is blurred once.
  - Running now: 16 faults put in on purpose, in two jobs (gh-52054718331, gh-52054725271), and the desktop's whole workflow on 4ea1cb897.
  - Not measured yet: a graphics card, a real screen.
- 2026-12-27T04:22Z Faults put in on purpose: 15 of 16 caught (gh-52054718331, gh-52054725271). The one missed, "the last pass's frame", was a hole in the check, not the test client's end: that end ("Bad pool size") is one the check makes on purpose, and it is in the green runs too.
  - The check held the fade after it had set up the order of the screens' passes, and the hold draws every screen again.
  - 33ed0cddc holds first, and asks that the last pass is the other screen's. Main is merged in locally (7dd901c45), with no conflict.
  - Next: that fault again on both painters, then the whole desktop workflow on both processor types.
- 2026-12-27T04:33Z The desktop's whole workflow on 4ea1cb897 (run 52054739228): 11 of 12 jobs green, one check red on x86_64.
  - The red one is the blur's own: two materials of different sizes, "the same picture to the byte" (T1587), OpenGL ES only.
  - Not judged yet whether this branch causes it. The same check is being repeated 75 times on this branch (gh-52057281054) and 75 times on the same compositor without it (gh-52057303855).
  - Also pushed: the speed trial's pack has a scene of a window that comes and goes (--motion), for the two real machines; it is being built and tried in gh-52057161456.
- 2026-12-27T05:04Z The missed fault is caught now, on both painters (gh-52057155126): 16 of 16.
  - The blur's red check did not come back: none of 274 comparisons with this branch, none of 288 without it, in the same order of steps (gh-52058017222, gh-52058023445, x86_64). Its cause is not known, and this branch is not cleared by it. The check now says where two pictures differ, for the next time.
  - The trial for the real machines measured the wrong thing in half its turns: the window that came back unasked came behind another. It now comes with a press's token, and the trial says so if it is not in front. That is being tried (gh-52060044203).
- 2026-12-27T05:10Z Correction of the entry on the blur's red check: "none of 274" was wrong.
  - My repeats' own code crashed at a difference and did not count it. 14 comparisons of 288 are missing on this branch and none without it, which fits 7 runs of 144 with a difference.
  - So this branch most likely causes it, and does not land before that is understood. The repeats run again with code that says what differs.
- 2026-12-27T05:34Z The blur's red check, repeated with code that counts every end: 0 differences in 264 comparisons on this branch, 0 in 288 without it (gh-52061001442, gh-52061007072).
  - The 14 comparisons missing from the earlier job are not explained by that. Eight more jobs run on other runners, each saying its processor.
  - The whole desktop workflow runs on 3cf90a173, which has main as of 7dd901c45.
- 2026-12-27T05:58Z The blur's red check is explained: it was this branch, by the fade and not by a fault in what is drawn.
  - A test window closes properly just before that check, and windows now fade for 0.2 s. On a fast runner the first picture still had the fade's last trace, one color step.
  - The code without this branch: no difference in 816 comparisons on four more runners. With it: 1 of 184 and 30 of 216 on two runners, none on two others. The workflow on 3cf90a173 (52063522656) was red for the same reason, all its other jobs green.
  - The check now waits for what is leaving (c066ab2f2). To find other checks that take a closed window for gone at once, the whole check runs once with a fade 2.5 times as long.
  - Main is merged as of 0cb542095; render.rs had a conflict (T629), taken over by hand.
- 2026-12-27T06:29Z Both checks that lost to the fade are repaired and shown to be: with a fade of 0.5 s the blur's check differs in 4 of 4 runs without its wait and in none of 4 with it (gh-52068032369).
  - The whole check with that long fade found one more: the dialog over a full-screen window (T664) was looked at before its first frame. It is drawn one picture later in all of 16 cases, so nothing is lost on the screen; that check waits now.
  - Running: the desktop's whole workflow on both processor types, and the pack for the two real machines, each on the branch's head.
- 2026-12-27T06:45Z The coordinator has read the compositor's part whole: the design is right. Three points before it lands, all where it meets the virtual desktops (T629): a window that opens out of sight comes at once, the pictures of closed windows end when the desktop changes, and a check line for each.
- 2026-12-27T06:52Z The desktop's whole workflow is green on both processor types: run 52069060209 on 4f665ef5f, all 12 jobs.
  - After it, 47fdc3d0b, from the coordinator's reading (#13091): no window of a desktop out of sight enters, and the drawing of a coming window into its own picture is a step of the card's time (window).
  - The motion trial also lost the card's time by turning the timer off before reading it; repaired. The packs of 4f665ef5f are not to be used. New ones are being built (gh-52071405009 x86_64, gh-52071410215 arm64), and the change is being checked (gh-52071398545).
  - Still to do: the end of a leaving picture at a change of desktop, and check lines for it and for the windows out of sight, once T629's third piece is on main; the two real machines.
- 2026-12-27T07:05Z Ready to be measured on the two real machines, not yet to land: 47fdc3d0b, the packs gh-52071405009 (x86_64) and gh-52071410215 (arm64), sent to the coordinator with the commands.
  - On 47fdc3d0b: 472 unit tests, the lint and the steps it touches pass on arm64 (gh-52071398545). The whole workflow was green on the commit before it and has not run on this one.
  - Waiting for: the two machines, through the coordinator, and T629's third piece on main.
- 2026-12-27T07:22Z Main with several desktops (T629, 0a4ee3a16) is merged: 4958b75a7.
  - The coordinator's three points are in, on both painters, each check line seen red with its fault (gh-52073214598, 475 unit tests, lint):
  - a window that opens on a desktop out of sight comes at once and takes no place among those entering;
  - one that goes out of sight on its way in is whole when it is seen again;
  - a window that is leaving ends as another desktop is shown.
  - The desktop's whole workflow runs on this head now.
- 2026-12-27T07:23Z Both real machines have answered (coordinator, #13144): a window that comes or goes leaves no refresh without its picture, at 2560x1600 and at 5120x2880, on both.
  - Before landing: the branch meets the desktops that move (T629, pieces 4 to 8, kit/joint-39). The rule for the two together is the coordinator's: while a screen's row moves, no window of that screen enters or leaves, and what is on its way ends at once.
- 2026-12-27T07:28Z The desktops that move (kit/joint-39, 086dde632) are merged, locally until the running workflow on 4958b75a7 ends (a push would cancel it).
  - While a screen's row moves none of its windows enters or leaves: what is on its way ends as the row begins, and one that opens or closes meanwhile does so at once, with the reason told.
  - A new check step, row_windows, does the same in two compositors, with and without the animation, in both orders, and compares their pictures. It has not run yet, and the merge has not been compiled: seven faults are ready to be put in with it.
- 2026-12-27T07:45Z The desktop's whole workflow on 4958b75a7 is green on both processor types, 12 of 12 jobs (run 52074584605).
  - Pushed 8ad6416a0: the desktops that move, the row under the fingers and what the pointer takes along (kit/joint-39-2, 3f88c8730) are merged, with the rule for the two together and its check, row_windows. A hosted job builds it now and runs the checks near it, the unit tests, the lint and seven faults.
- 2026-12-27T07:49Z The merge with the moving desktops is read by the coordinator: right. While a screen's desktops move, no window of it enters or leaves, and the check covers both orders, the keys, the fingers, a window taken along and a second screen. Its first job did not compile (one name defined twice after the merge); its author repairs it. It lands first in the fortieth version.
- 2026-12-27T07:49Z The coordinator has read 8ad6416a0: the rule with the moving row is right, nothing to change.
  - 8ad6416a0 did not compile (a function's name was there twice after the merge); repaired in e244f1b7d. The hosted job with row_windows and its seven faults runs on that one.
  - 91f5543d0 (the row's corrected first-picture rule) is merged locally and is pushed when that job has ended. Then the whole workflow, on both processor types.
- 2026-12-27T08:08Z The first run of row_windows (gh-52077245001) said nothing yet: the build, 486 unit tests and the lint pass, but the check itself was wrong in two places, and none of the seven faults was judged.
  - It took a new window to open on the screen beside, which it does not; the windows are dragged there now.
  - And window_enter's dialogs out of sight were opened as if the person had asked for them. Since the desktops' new pieces such a dialog brings its window's desktop back, as it should; the check opens them unasked now.
  - Both repaired and running again, with 91f5543d0 merged.
- 2026-12-27T08:15Z The thirty-ninth version of the desktop is on main (ae8d13980). This piece is planned for the fortieth.
- 2026-12-27T08:34Z row_windows passes on both painters on f8230e0ba (gh-52079313522): once the row moves the pictures are the same to the byte as without the animation, in every case. The checks near it, 486 unit tests and the lint pass.
  - Six of the seven faults are caught by a red line. With the seventh (what the row's desktops said of their windows taken as the pass's own) the compositor itself ended, so the step ends in an error, which is red as well.
  - Main (1b52ac40f) is merged: deefde9d8, the desktop's code unchanged by it. The desktop's whole workflow runs on that head, on both processor types.
- 2026-12-27T08:58Z The desktop's whole workflow is green on deefde9d8, 12 of 12 jobs on both processor types (run 52082128627). The branch's head is 3edfa9e6d: on top of that only the measured time of the new step in the check's table (row_windows, 23 and 25 s).
  - Handed to the coordinator for the fortieth.
  - Not seen on a real screen: windows that come and go together with desktops that move. The two real machines measured the animation before that merge.
- 2026-12-27T08:59Z The whole desktop workflow is green on both processor types (run 52082128627), read job by job: no check of the reference is gone, 139 are new. Joined into the fortieth joint branch; it lands with the others.
- 2026-12-27T10:39Z Nobody is stuck here: the page's part is finished, and the open item is built and green (run 52082128627). It waits only to land with the fortieth joint branch, which is the coordinator's step.
- 2026-12-27T10:41Z checked: Built in the compositor and checked, with each check seen to fail
- 2026-12-27T10:41Z done

## Result

Every app's window opens and closes with the standard animation, drawn by the compositor; the owner chose the look (D254). On main in 0f3579fca with the fortieth version, the whole runs green on both processor types and on macOS (kit 52090782158, desktop 52090795296).
On both real machines no picture was lost while windows opened and closed. Left to others: the title bar of other makers' windows in the moving picture (T828), the animation to the dock (T1941).
