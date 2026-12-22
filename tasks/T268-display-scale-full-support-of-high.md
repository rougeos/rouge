---
id: T268
title: Display scale: full support of high-density displays, the options for the owner to choose from
status: done
owner: display scale agent
area: kit
created: 2026-12-21
updated: 2026-12-22T00:15Z
---

## Goal

Owner, 2026-12-21: 'One thing to write down for DE work: we need full support of hidpi displays. Let's make sure you explore different options so that I can pick based on pros and cons.

I know some DEs do fractional scaling, whereas others do the macOS approach of 2x scaling and then scale down of the resulting image.'

The desktop environment must be right on high-density displays of every kind (a 2x laptop panel, a panel between 1x and 2x, a 4K desktop screen, two screens of different densities).

The ways to do it are laid out for the owner to choose from, with what each costs, measured on our own renderer and compositor where it can be.

## Choice

Your two questions on display scale, answered, and what is left to choose.
Recorded already: (1) a, apps that can draw at the exact scale do, for now; (4) b, a 1 pt line is the nearest whole number of device pixels, as a trial.

(2) Which scales I propose to offer.
Steps of 25 percent, from 100 up to 200 (up to 300 on a screen dense enough for it), each nudged to the nearest scale that divides that screen into whole points, so a maximized window fills it exactly.
Settings shows them as macOS does: four or five steps from larger text to more space, with the size each looks like, and no number to type.
On your own screens that gives:
MacBook Air, 2560x1664: 2040x1326 (125), 1700x1105 (150), 1460x949 (175; macOS's own default there is 1470x956), 1280x832 (200).
The 5K screen, 5120x2880: 3408x1917 (150), 2928x1647 (175), 2560x1440 (200, as you run it today), 2272x1278 (225), 2048x1152 (250).
A 27-inch 4K, 3840x2160: 3072x1728 (125), 2560x1440 (150), 2192x1233 (175), 1920x1080 (200).
A Framework 13, 2256x1504: 1806x1204 (125), 1500x1000 (150), 1290x860 (175), 1128x752 (200).
The default is picked from the screen's physical size: the step nearest to about 125 points per inch on a laptop's own panel and about 110 on a desktop screen.
That gives 175 on the MacBook Air (as macOS), 150 on the Framework and on a 27-inch 4K, 200 on a 27-inch 5K. The two targets are my proposal, not measured on people.
One technical point not settled: apps are told the scale in 120ths, so a scale nudged to fill the screen is not always one an app can match to the last pixel;
which side loses a pixel has to be tried on each panel.

(3) Does X11 have a way to pass a scale so apps scale themselves?
Not one standard, and not per window or per screen: X11 has no notion of a window's scale.
There are conventions, and current toolkits read them: a resource named Xft.dpi (96 times the scale), read by GTK, Qt, Chromium and Electron apps; the XSETTINGS values GTK reads;
and environment variables per toolkit (GDK_SCALE, QT_SCALE_FACTOR).
A desktop sets all of them and gives X11 apps the screen's real pixels; those apps then draw sharp at the right size. KDE and COSMIC do this by default.
The limits: one scale for all X11 apps (on two screens of different density it is right on one), GTK 3 takes only whole scales for its controls (text follows the fraction), and an old app that reads none of them comes out small.
This is from the proposal's reading and my own knowledge; nothing is tried, since our compositor has no X11 support yet.
So I still propose: real pixels with every hint set, and, only if a real app needs it, a per-app switch that stretches it instead (right size, blurry).

Examples are coming (T289): our interface drawn at the exact scale beside the same drawn at 2 and shrunk, pixel for pixel, in the canvas.
They are true only on your 5K screen, which runs at exactly 2 (one picture pixel on one screen pixel);
the MacBook's own screen runs scaled, so macOS smooths everything there, which is itself the macOS way at 1.74 on the panel of one of our first machines.

1. As proposed: 25 percent steps nudged to fill the screen, default from the screen's density; X11 apps get real pixels with the hints set
2. I'll answer after seeing the examples
3. Something else (I'll write it)

Lean: 1

## Answer

- 2026-12-21T04:10Z wrote: 2. Yes. But we'll also do a test with a full 2x scale that we scale down. I haven't fully decided. Avoiding this kind of pixels is also why there are benefits to that approach. 3. Yeah, I like the idea to have a per-app switch in the system menu (only for X11 apps) to scale x2 instead of letting the app do it. For the default: yeah that sounds like a good rule.

## Done when

- [x] The options laid out with pros and cons for each kind of app (ours, Wayland apps that render at a fractional scale, those that cannot, X11 apps, games), from what other systems do and from measurements of ours
- [x] Pictures the owner can judge: our own interface drawn at a fractional scale, beside the same drawn at 2x and scaled down
- [x] The choice put to the owner, with a recommendation
- [ ] The choice recorded as a decision and placed in the plan as the work it implies

## Log

- 2026-12-21T01:18Z started
- 2026-12-21T01:19Z Started: snapshots of five canvas entries (Tasks window, button sizes, window corners, icons, text) at scales 1, 1.25, 1.5, 1.75, 2 with the Mac's off-screen snapshot;
  - web research on what other systems and toolkits do runs in parallel.
- 2026-12-21T01:24Z Pictures made: five canvas entries rendered at scales 1, 1.25, 1.5, 1.75, 2 and 3 with the Mac's off-screen snapshot;
  - for 1.25, 1.5 and 1.75, native against 2x scaled down (GPU bilinear and Lanczos-3), with magnified crops and a contact sheet per scale.
  - First reading: at 1.5 a 1 pt border is drawn natively as one crisp device pixel, and as two soft rows when 2x is scaled down;
  - 13 pt text keeps 80% of native edge energy with bilinear, 94% with Lanczos-3. Frame times on the CPU painter (list scrolling, 800x600 and 1400x900 pt, scales 1 to 2) started on the remote machine.
- 2026-12-21T01:33Z Research on other systems done (protocols, macOS, GNOME 50 making fractional scaling default, KDE, wlroots, COSMIC, niri, Smithay, toolkits, Xwayland, text, cursors).
  - No one has published a controlled power or frame-time measurement of native fractional against 2x scaled down.
  - Measured on ours: at 1.25, 1.5 and 1.75 the renderer draws a 1 pt border as one whole device pixel (floored; 2 px at scale 2) and puts text baselines on whole device pixels at every scale from 1 to 3.
- 2026-12-21T01:39Z Frame cost on the CPU painter (remote machine, list scrolling, 800x600 and 1400x900 pt at scales 1 to 2, 3 repeats): results bimodal within the same scale (the main thread's time halves in some runs), so no clean ratio yet;
  - a second run alternating 1.5 and 2 at 1200x800 started to settle it. Proposal drafted in desktop/compositor/docs/proposals/display-scale.md.
- 2026-12-21T01:46Z Second frame run, alternating 1.5 and 2 at 1200x800 pt, 8 runs each, steady: a full redraw (wheel steps) costs 4.3 ms of frame work at 1.5 and 6.4 ms at 2 (1.48x), the painter's threads 1.63x;
  - during a fling 1.0 to 1.2x;
  - memory +6 MB. Proposal committed on kit/t268 (6f1fb1b0, signed): options (a) to (e), Xwayland, our code, measurements, recommendation (d) with even scales and our interface fitted at quarter scales, four questions for the owner.
  - Pictures under build/t268/ in the main checkout.
- 2026-12-21T01:46Z checked: The options laid out with pros and cons for each kind of app (ours, Wayland apps that render at a fractional scale, those that cannot, X11 apps, games), from what other systems do and from measurements of ours
- 2026-12-21T01:46Z checked: Pictures the owner can judge: our own interface drawn at a fractional scale, beside the same drawn at 2x and scaled down
- 2026-12-21T01:46Z Done on my side: proposal and pictures ready for the coordinator to read; putting the choice to the owner and recording it are the coordinator's.
- 2026-12-21T01:47Z The proposal is on main (desktop/compositor/docs/proposals/display-scale.md), read by the coordinator with the contact sheet at 1.5.
  - Measured on our renderer: drawn at 2 and shrunk with the filter a compositor uses, text and borders keep 73 to 83 percent of the edge contrast of the same drawn at the exact scale;
  - drawing at 2 for a 1.5 screen is 1.78 times the pixels and cost 1.5 to 1.6 times the frame work of a full redraw on the CPU painter.
  - Found on the way: a 1 pt line is one device pixel at every scale below 2, and label baselines land on whole pixels at every scale, only their centring is tuned for 1 and 2 alone.
  - Not measured: the compositor's shrinking pass, power, GPU frame times. The claims about other systems are the agent's research, not checked by the coordinator.
- 2026-12-21T01:47Z asked: How should the desktop handle screens between 1x and 2x (a 13.5-inch 2256x1504 laptop panel, a 27-inch 4K screen)? The proposal is desktop/compositor/docs/proposals/display-scale.md on main;
  - the pictures are the contact sheets under build/t268/ in the main checkout (s1.25, s1.5, s1.75), each showing our interface drawn at the exact scale beside the same drawn at 2 and shrunk, magnified.
  - Four choices, each with a recommendation.
  - 1. Apps that can draw at any scale, ours included: (a) each draws at the exact scale and is shown pixel for pixel, apps that cannot are drawn at 2 and shrunk per window (recommended: sharper in our pictures, and about 1.8 times less drawing and memory at 1.5);
  - (b) the macOS way for every app, drawn at 2 and the whole screen shrunk: uniformly a little soft;
  - (c) exact for our apps only, the macOS way for the rest.
  - 2. Scales offered: (a) only those that divide the screen into whole points, shown as 'looks like' sizes (recommended); (b) any step; (c) 1 and 2 only, plus an interface size.
  - 3. X11 apps: (a) given real pixels, they scale themselves: sharp, an old one may be small (recommended); (b) stretched by us: right size, blurry; (c) a switch in Settings.
  - 4. A 1 pt line between 1x and 2x: (a) always one device pixel, as today;
  - (b) the nearest whole pixels, one at 1.25 and 1.5, two at 1.75 (recommended: crisp and closer to the drawn weight);
  - (c) its exact width, soft. Not measured yet: power, and how each looks on a real panel of that density (the pictures are magnified crops).
  - (1: All as recommended: 1a, 2a, 3a, 4b; 2: The macOS way for every app (1b); the rest as recommended; 3: Exact for our apps, the macOS way for other apps (1c); the rest as recommended; 4: Show me both on a real panel between 1x and 2x before I choose)
- 2026-12-21T01:47Z checked: The choice put to the owner, with a recommendation
- 2026-12-21T02:07Z reworded: How should the desktop handle screens between 1x and 2x (a 13.5-inch 2256x1504 laptop panel, a 27-inch 4K screen)? The proposal is desktop/compositor/docs/proposals/display-scale.md on main;
  - the pictures are the contact sheets under build/t268/ in the main checkout (s1.25, s1.5, s1.75), each showing our interface drawn at the exact scale beside the same drawn at 2 and shrunk, magnified.
  - Four choices, each with a recommendation.
  - (1) Apps that can draw at any scale, ours included: (a) each draws at the exact scale and is shown pixel for pixel, apps that cannot are drawn at 2 and shrunk per window (recommended: sharper in our pictures, and about 1.8 times less drawing and memory at 1.5);
  - (b) the macOS way for every app, drawn at 2 and the whole screen shrunk: uniformly a little soft;
  - (c) exact for our apps only, the macOS way for the rest.
  - (2) Scales offered: (a) only those that divide the screen into whole points, shown as 'looks like' sizes (recommended); (b) any step; (c) 1 and 2 only, plus an interface size.
  - (3) X11 apps: (a) given real pixels, they scale themselves: sharp, an old one may be small (recommended); (b) stretched by us: right size, blurry; (c) a switch in Settings.
  - (4) A 1 pt line between 1x and 2x: (a) always one device pixel, as today;
  - (b) the nearest whole pixels, one at 1.25 and 1.5, two at 1.75 (recommended: crisp and closer to the drawn weight);
  - (c) its exact width, soft. Not measured yet: power, and how each looks on a real panel of that density (the pictures are magnified crops).
  - (1: All as recommended: 1a, 2a, 3a, 4b; 2: The macOS way for every app (1b); the rest as recommended; 3: Exact for our apps, the macOS way for other apps (1c); the rest as recommended; 4: Show me both on a real panel between 1x and 2x before I choose)
- 2026-12-21T03:34Z answered: 1. Let's go with a for now. We'll see how it feels. 2. What scales do you propose to offer? 3. Does X11 have ways to pass a display scale so that apps can scale themselves? 4. Let's try b.
- 2026-12-21T03:37Z Owner, 2026-12-21: (1) a 'for now. We'll see how it feels'; (4) 'Let's try b'; (2) and (3) asked back as questions; and, typed to the coordinator: 'you can also show me examples.
  - The Macbook native screen is scaled, so that can be one way to test.' Examples are T289; the record of (1) and (4) is drafted there.
- 2026-12-21T03:37Z asked: Your two questions on display scale, answered, and what is left to choose.
  - Recorded already: (1) a, apps that can draw at the exact scale do, for now; (4) b, a 1 pt line is the nearest whole number of device pixels, as a trial.
  - (2) Which scales I propose to offer.
  - Steps of 25 percent, from 100 up to 200 (up to 300 on a screen dense enough for it), each nudged to the nearest scale that divides that screen into whole points, so a maximized window fills it exactly.
  - Settings shows them as macOS does: four or five steps from larger text to more space, with the size each looks like, and no number to type.
  - On your own screens that gives: MacBook Air, 2560x1664: 2040x1326 (125), 1700x1105 (150), 1460x949 (175; macOS's own default there is 1470x956), 1280x832 (200).
  - The 5K screen, 5120x2880: 3408x1917 (150), 2928x1647 (175), 2560x1440 (200, as you run it today), 2272x1278 (225), 2048x1152 (250).
  - A 27-inch 4K, 3840x2160: 3072x1728 (125), 2560x1440 (150), 2192x1233 (175), 1920x1080 (200). A Framework 13, 2256x1504: 1806x1204 (125), 1500x1000 (150), 1290x860 (175), 1128x752 (200).
  - The default is picked from the screen's physical size: the step nearest to about 125 points per inch on a laptop's own panel and about 110 on a desktop screen.
  - That gives 175 on the MacBook Air (as macOS), 150 on the Framework and on a 27-inch 4K, 200 on a 27-inch 5K. The two targets are my proposal, not measured on people.
  - One technical point not settled: apps are told the scale in 120ths, so a scale nudged to fill the screen is not always one an app can match to the last pixel;
  - which side loses a pixel has to be tried on each panel.
  - (3) Does X11 have a way to pass a scale so apps scale themselves? Not one standard, and not per window or per screen: X11 has no notion of a window's scale.
  - There are conventions, and current toolkits read them: a resource named Xft.dpi (96 times the scale), read by GTK, Qt, Chromium and Electron apps; the XSETTINGS values GTK reads;
  - and environment variables per toolkit (GDK_SCALE, QT_SCALE_FACTOR). A desktop sets all of them and gives X11 apps the screen's real pixels; those apps then draw sharp at the right size.
  - KDE and COSMIC do this by default.
  - The limits: one scale for all X11 apps (on two screens of different density it is right on one), GTK 3 takes only whole scales for its controls (text follows the fraction), and an old app that reads none of them comes out small.
  - This is from the proposal's reading and my own knowledge; nothing is tried, since our compositor has no X11 support yet.
  - So I still propose: real pixels with every hint set, and, only if a real app needs it, a per-app switch that stretches it instead (right size, blurry).
  - Examples are coming (T289): our interface drawn at the exact scale beside the same drawn at 2 and shrunk, pixel for pixel, in the canvas.
  - They are true only on your 5K screen, which runs at exactly 2 (one picture pixel on one screen pixel);
  - the MacBook's own screen runs scaled, so macOS smooths everything there, which is itself the macOS way at 1.74 on the panel of one of our first machines.
  - (1: As proposed: 25 percent steps nudged to fill the screen, default from the screen's density; X11 apps get real pixels with the hints set; 2: I'll answer after seeing the examples; 3: Something else (I'll write it))
- 2026-12-21T04:10Z answered: 2. Yes. But we'll also do a test with a full 2x scale that we scale down. I haven't fully decided. Avoiding this kind of pixels is also why there are benefits to that approach. 3.
  - Yeah, I like the idea to have a per-app switch in the system menu (only for X11 apps) to scale x2 instead of letting the app do it. For the default: yeah that sounds like a good rule.
- 2026-12-21T04:11Z Owner, 2026-12-21, on the scales, X11 and the default:
  - '2. Yes. But we'll also do a test with a full 2x scale that we scale down. I haven't fully decided. Avoiding this kind of pixels is also why there are benefits to that approach. 3. Yeah,
  - I like the idea to have a per-app switch in the system menu (only for X11 apps) to scale x2 instead of letting the app do it. For the default:
  - yeah that sounds like a good rule.'
  - The coordinator's reading: the proposed scales (steps of 25 percent nudged to whole points) and the default from the screen's density are accepted.
  - The choice between exact drawing and drawing at 2 and shrinking is NOT settled: both are to be tried on a real screen, so the compositor needs a switch between the two.
  - X11 apps: a switch per app in the system's menu to have the compositor scale it by 2 instead of letting the app scale itself.
  - Recorded as D208 (draft with the display scale agent); the compositor's two modes become a task after fullscreen.
- 2026-12-21T04:13Z D208 landed on main (signed): the scales, the default and the X11 switch decided; exact against drawn-at-2-and-shrunk left open, with T292 for the compositor's switch.
  - The coordinator corrected two sentences of the draft before landing: it is not known whether the owner had seen the examples before answering, and which pixels 'this kind of pixels' means was not said (two readings given).
- 2026-12-22T00:15Z done

## Result

Closed after the board review of 2026-12-22: each item checked against main.
The options, the pictures and the owner's answers are on main. The decisions are D205 and D208.
Exact drawing against drawing at 2x and shrinking is still open. The owner compares both on the image, which T292 built.
