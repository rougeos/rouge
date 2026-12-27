---
id: T1116
title: Compositor: windows enter and leave with the standard window animation
status: in-progress
owner: t622-window-edge
area: kit
created: 2026-12-23
updated: 2026-12-26T12:58Z
waiting: the owner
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

## Done when

- [x] Measured with real apps (Electron with a hidden window, GTK, Qt, a browser, an app under XWayland): what the compositor sees when a window goes from hidden to shown, the first time and later, and that each of them can play the animation
- [x] A page in desktop/compositor/docs/proposals: when a window enters and leaves (opened, shown again, closed by its app, its app gone), what is drawn for a window that is already gone, what the keyboard and the pointer do meanwhile, Reduce Motion, what it costs a frame, and that it never makes a window wait
- [ ] A round with the owner on the look and the values, in the canvas, from the page of T146 and the motion standards of D229
- [ ] Built in the compositor and checked, with each check seen to fail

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
