---
id: T268
title: Display scale: full support of high-density displays, the options for the owner to choose from
status: in-progress
owner: display scale agent
area: kit
created: 2026-12-21
updated: 2026-12-21T02:07Z
blocked: waiting for the owner's answer
waiting: the owner
---

## Goal

Owner, 2026-12-21: 'One thing to write down for DE work: we need full support of hidpi displays. Let's make sure you explore different options so that I can pick based on pros and cons. I know some DEs do fractional scaling, whereas others do the macOS approach of 2x scaling and then scale down of the resulting image.' The desktop environment must be right on high-density displays of every kind (a 2x laptop panel, a panel between 1x and 2x, a 4K desktop screen, two screens of different densities). The ways to do it are laid out for the owner to choose from, with what each costs, measured on our own renderer and compositor where it can be.

## Choice

How should the desktop handle screens between 1x and 2x (a 13.5-inch 2256x1504 laptop panel, a 27-inch 4K screen)?
The proposal is desktop/compositor/docs/proposals/display-scale.md on main; the pictures are the contact sheets under build/t268/ in the main checkout (s1.25, s1.5, s1.75), each showing our interface drawn at the exact scale beside the same drawn at 2 and shrunk, magnified.
Four choices, each with a recommendation.

(1) Apps that can draw at any scale, ours included: (a) each draws at the exact scale and is shown pixel for pixel, apps that cannot are drawn at 2 and shrunk per window (recommended: sharper in our pictures, and about 1.8 times less drawing and memory at 1.5); (b) the macOS way for every app, drawn at 2 and the whole screen shrunk: uniformly a little soft; (c) exact for our apps only, the macOS way for the rest.

(2) Scales offered: (a) only those that divide the screen into whole points, shown as 'looks like' sizes (recommended); (b) any step; (c) 1 and 2 only, plus an interface size.

(3) X11 apps: (a) given real pixels, they scale themselves: sharp, an old one may be small (recommended); (b) stretched by us: right size, blurry; (c) a switch in Settings.

(4) A 1 pt line between 1x and 2x: (a) always one device pixel, as today; (b) the nearest whole pixels, one at 1.25 and 1.5, two at 1.75 (recommended: crisp and closer to the drawn weight); (c) its exact width, soft.
Not measured yet: power, and how each looks on a real panel of that density (the pictures are magnified crops).

1. All as recommended: 1a, 2a, 3a, 4b
2. The macOS way for every app (1b); the rest as recommended
3. Exact for our apps, the macOS way for other apps (1c); the rest as recommended
4. Show me both on a real panel between 1x and 2x before I choose

## Done when

- [x] The options laid out with pros and cons for each kind of app (ours, Wayland apps that render at a fractional scale, those that cannot, X11 apps, games), from what other systems do and from measurements of ours
- [x] Pictures the owner can judge: our own interface drawn at a fractional scale, beside the same drawn at 2x and scaled down
- [x] The choice put to the owner, with a recommendation
- [ ] The choice recorded as a decision and placed in the plan as the work it implies

## Log

- 2026-12-21T01:18Z started
- 2026-12-21T01:19Z Started: snapshots of five canvas entries (Tasks window, button sizes, window corners, icons, text) at scales 1, 1.25, 1.5, 1.75, 2 with the Mac's off-screen snapshot; web research on what other systems and toolkits do runs in parallel.
- 2026-12-21T01:24Z Pictures made: five canvas entries rendered at scales 1, 1.25, 1.5, 1.75, 2 and 3 with the Mac's off-screen snapshot; for 1.25, 1.5 and 1.75, native against 2x scaled down (GPU bilinear and Lanczos-3), with magnified crops and a contact sheet per scale. First reading: at 1.5 a 1 pt border is drawn natively as one crisp device pixel, and as two soft rows when 2x is scaled down; 13 pt text keeps 80% of native edge energy with bilinear, 94% with Lanczos-3. Frame times on the CPU painter (list scrolling, 800x600 and 1400x900 pt, scales 1 to 2) started on the remote machine.
- 2026-12-21T01:33Z Research on other systems done (protocols, macOS, GNOME 50 making fractional scaling default, KDE, wlroots, COSMIC, niri, Smithay, toolkits, Xwayland, text, cursors). No one has published a controlled power or frame-time measurement of native fractional against 2x scaled down. Measured on ours: at 1.25, 1.5 and 1.75 the renderer draws a 1 pt border as one whole device pixel (floored; 2 px at scale 2) and puts text baselines on whole device pixels at every scale from 1 to 3.
- 2026-12-21T01:39Z Frame cost on the CPU painter (remote machine, list scrolling, 800x600 and 1400x900 pt at scales 1 to 2, 3 repeats): results bimodal within the same scale (the main thread's time halves in some runs), so no clean ratio yet; a second run alternating 1.5 and 2 at 1200x800 started to settle it. Proposal drafted in desktop/compositor/docs/proposals/display-scale.md.
- 2026-12-21T01:46Z Second frame run, alternating 1.5 and 2 at 1200x800 pt, 8 runs each, steady: a full redraw (wheel steps) costs 4.3 ms of frame work at 1.5 and 6.4 ms at 2 (1.48x), the painter's threads 1.63x; during a fling 1.0 to 1.2x; memory +6 MB. Proposal committed on kit/t268 (6f1fb1b0, signed): options (a) to (e), Xwayland, our code, measurements, recommendation (d) with even scales and our interface fitted at quarter scales, four questions for the owner. Pictures under build/t268/ in the main checkout.
- 2026-12-21T01:46Z checked: The options laid out with pros and cons for each kind of app (ours, Wayland apps that render at a fractional scale, those that cannot, X11 apps, games), from what other systems do and from measurements of ours
- 2026-12-21T01:46Z checked: Pictures the owner can judge: our own interface drawn at a fractional scale, beside the same drawn at 2x and scaled down
- 2026-12-21T01:46Z Done on my side: proposal and pictures ready for the coordinator to read; putting the choice to the owner and recording it are the coordinator's.
- 2026-12-21T01:47Z The proposal is on main (desktop/compositor/docs/proposals/display-scale.md), read by the coordinator with the contact sheet at 1.5. Measured on our renderer: drawn at 2 and shrunk with the filter a compositor uses, text and borders keep 73 to 83 percent of the edge contrast of the same drawn at the exact scale; drawing at 2 for a 1.5 screen is 1.78 times the pixels and cost 1.5 to 1.6 times the frame work of a full redraw on the CPU painter. Found on the way: a 1 pt line is one device pixel at every scale below 2, and label baselines land on whole pixels at every scale, only their centring is tuned for 1 and 2 alone. Not measured: the compositor's shrinking pass, power, GPU frame times. The claims about other systems are the agent's research, not checked by the coordinator.
- 2026-12-21T01:47Z asked: How should the desktop handle screens between 1x and 2x (a 13.5-inch 2256x1504 laptop panel, a 27-inch 4K screen)? The proposal is desktop/compositor/docs/proposals/display-scale.md on main; the pictures are the contact sheets under build/t268/ in the main checkout (s1.25, s1.5, s1.75), each showing our interface drawn at the exact scale beside the same drawn at 2 and shrunk, magnified. Four choices, each with a recommendation. 1. Apps that can draw at any scale, ours included: (a) each draws at the exact scale and is shown pixel for pixel, apps that cannot are drawn at 2 and shrunk per window (recommended: sharper in our pictures, and about 1.8 times less drawing and memory at 1.5); (b) the macOS way for every app, drawn at 2 and the whole screen shrunk: uniformly a little soft; (c) exact for our apps only, the macOS way for the rest. 2. Scales offered: (a) only those that divide the screen into whole points, shown as 'looks like' sizes (recommended); (b) any step; (c) 1 and 2 only, plus an interface size. 3. X11 apps: (a) given real pixels, they scale themselves: sharp, an old one may be small (recommended); (b) stretched by us: right size, blurry; (c) a switch in Settings. 4. A 1 pt line between 1x and 2x: (a) always one device pixel, as today; (b) the nearest whole pixels, one at 1.25 and 1.5, two at 1.75 (recommended: crisp and closer to the drawn weight); (c) its exact width, soft. Not measured yet: power, and how each looks on a real panel of that density (the pictures are magnified crops). (1: All as recommended: 1a, 2a, 3a, 4b; 2: The macOS way for every app (1b); the rest as recommended; 3: Exact for our apps, the macOS way for other apps (1c); the rest as recommended; 4: Show me both on a real panel between 1x and 2x before I choose)
- 2026-12-21T01:47Z checked: The choice put to the owner, with a recommendation
- 2026-12-21T02:07Z reworded: How should the desktop handle screens between 1x and 2x (a 13.5-inch 2256x1504 laptop panel, a 27-inch 4K screen)? The proposal is desktop/compositor/docs/proposals/display-scale.md on main; the pictures are the contact sheets under build/t268/ in the main checkout (s1.25, s1.5, s1.75), each showing our interface drawn at the exact scale beside the same drawn at 2 and shrunk, magnified. Four choices, each with a recommendation. (1) Apps that can draw at any scale, ours included: (a) each draws at the exact scale and is shown pixel for pixel, apps that cannot are drawn at 2 and shrunk per window (recommended: sharper in our pictures, and about 1.8 times less drawing and memory at 1.5); (b) the macOS way for every app, drawn at 2 and the whole screen shrunk: uniformly a little soft; (c) exact for our apps only, the macOS way for the rest. (2) Scales offered: (a) only those that divide the screen into whole points, shown as 'looks like' sizes (recommended); (b) any step; (c) 1 and 2 only, plus an interface size. (3) X11 apps: (a) given real pixels, they scale themselves: sharp, an old one may be small (recommended); (b) stretched by us: right size, blurry; (c) a switch in Settings. (4) A 1 pt line between 1x and 2x: (a) always one device pixel, as today; (b) the nearest whole pixels, one at 1.25 and 1.5, two at 1.75 (recommended: crisp and closer to the drawn weight); (c) its exact width, soft. Not measured yet: power, and how each looks on a real panel of that density (the pictures are magnified crops). (1: All as recommended: 1a, 2a, 3a, 4b; 2: The macOS way for every app (1b); the rest as recommended; 3: Exact for our apps, the macOS way for other apps (1c); the rest as recommended; 4: Show me both on a real panel between 1x and 2x before I choose)
