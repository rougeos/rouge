# Windows opening and closing: research for a trial page

**State: a study** (T146, 2026-12-18), with a canvas page to try it on. No window has an animation
from it.

This is the research behind T146, a canvas page on which window open and close animations can be
tried and tuned. The owner asked for "something inspired by iOS 27 where we have a subtle 3D effect
where the top of the window arrives first", and for the design to be understood before anything
was built; asked which transition they meant, they named the phone's app opening and closing from
the home screen, and gave a forum thread that shows it. It is written for a reader who has not seen the conversations behind it. It decides
nothing: the page is a trial, and the rule that components have no entrance animation by default
(D62) is unchanged.

How claims are marked. **(D)** documented: the vendor's own documentation, session or source
code, linked. **(O)** observed: someone's recording, write-up or test of the shipped behaviour,
linked, or our own study of a public recording (section 2.2). **(I)** inferred: our own reading,
or a third party's reconstruction. Sources were read on 2026-12-18.

## 1. In short

- **The reference is the phone's app opening and closing from the home screen**, as introduced in
  the sixth developer beta of iOS 26 and kept since. The owner named it, with a forum thread
  showing it (section 2.2). It came from the iPad, where it had been since that release's first
  beta.
- **What is established.** Press descriptions: much faster than before (about 150 ms shorter
  overall), front-loaded, with "a very slight bounce" and "a minor warp effect" likened to the
  Mac's genie. Our own study of one public recording: the app's card grows out of the icon, and
  its **top edge reaches its place one to two frames (33 to 67 ms) before the bottom edge does**;
  about 90% there in about 165 ms, settled by about 300 ms with a slight overshoot. Closing back
  into the icon takes about 130 ms to the icon.
- **What is not established.** Whether the bottom edge lags through a true perspective tilt (the
  bottom narrower) or a vertical stretch or warp (the bottom simply behind). The recording is
  30 frames a second, filmed off a hand-held phone, with motion blur: it shows the top edge
  leading, not which of the two it is. We also have no vendor numbers (no session or
  documentation describes it), and no angle.
- **Prior art.** The closest documented thing to a tilt is KDE's Glide effect (section 3.1): a
  rotation about the horizontal axis pivoted on the window's top edge, with perspective, 3
  degrees, 160 ms.
- **What we built** (section 5): "Top first (tilt)" and "Top first (stretch)", both opening out of
  the dock icon with the top edge leading, at the same timings, so that the owner can say which
  is the thing they saw; beside them none, a plain fade and scale, Glide with KDE's numbers, and a
  plain zoom from the dock. Every number is a control on the page.
- **Our renderer draws a true perspective tilt and a one-axis scale today** (section 6); the
  framework only lacked a way to ask for them, which this work adds as style properties
  (`rotateX`, `rotateY`, `perspective`, `transformOrigin`, `scaleX`, `scaleY`).

## 2. iOS and iPadOS

### 2.1 What is known of the current release (iOS 27)

All **(O)**, from beta coverage; none of it describes the app launch.

- A depth effect on the wallpaper when Notification Center is pulled down
  ([Android Authority](https://www.androidauthority.com/apple-ios-27-developer-beta-3-wallpaper-3d-effect-3684729/),
  [MacRumors](https://macrumors.com/2026/07/06/ios-27-beta-3-features)).
- A "subtle bounce" opening and closing apps in a 27.3 beta, which the same report allows may be
  imagined ([Geeky Gadgets](https://www.geeky-gadgets.com/ios-27-3-beta-3-features/)).
- A changed open and close animation for Spotlight in a beta
  ([forum report](https://forum.betaprofiles.com/t/whats-new-in-ios-27-beta-5/23226)).

### 2.2 The app launch since iOS 26 beta 6: the reference

Sources, in order of weight:

- **The thread the owner gave**: a forum post in the iOS beta community, "iOS 26 dB6 new app
  opening/closing animation" (`reddit.com/r/iOSBeta/comments/1mnjizh/`), with a recording. The
  site refused our automated fetch, and we did not work around it, so neither its video nor its
  comments were read.
- **(O) Press descriptions.** MacRumors: "Apple changed the animation for opening and closing
  apps, and it's much faster than before … The animation has a very slight bounce to it, matching
  the bounce that's been added to the Lock Screen and Control Center"
  ([MacRumors](https://www.macrumors.com/2025/08/11/ios-26-beta-6-features/)). 9to5Mac: about
  150 ms quicker overall, the pacing front-loaded, "the app on iOS 26 expands to 90% of the screen
  while the app on the iOS 18 phone is only about halfway done", "accompanied a minor warp effect"
  ([9to5Mac](https://9to5mac.com/2025/08/14/ios-26-animation-speed-old-iphone-feel-faster/),
  [9to5Mac, beta 6](https://9to5mac.com/2025/08/11/ios-26-beta-6-makes-iphone-apps-launch-so-much-faster/)).
  TechCrunch and AppleInsider report the iPadOS versions brought to the phone, with "a slight
  'magic lamp/genie'-like effect" ([TechCrunch](https://techcrunch.com/2025/08/11/ios-26-beta-6-adds-new-ringtones-snappy-app-launches-and-more/),
  [AppleInsider forum](https://forums.appleinsider.com/discussion/241343)); a widely quoted post
  calls it "perspective".
- **(O) Our frame study of one public recording**: a short clip on a video site ("iOS 26 App
  Opening Animation", `youtube.com/shorts/ckbT7j8zQk0`), 1080 by 1920 at 30 frames a second, a
  phone filmed in the hand. Downloaded and stepped through on a Linux build machine; the frames
  stay in the project's untracked build folder and are not reproduced here. A second recording
  refused the download, and we left it there. One launch from an icon in the lower middle of the
  home screen (about 33 ms a frame):
  - frames 1 to 2: the app's card grows out of the icon, cross-fading with it; the app's content
    shows on the card from the start;
  - frames 3 to 4: the card's top edge reaches its place at the top of the screen while its
    bottom edge is still well above the screen's bottom; the content's ghosting is vertical, the
    upper part moving faster;
  - frames 5 to 6: the bottom edge catches up; about 90% there at about 165 ms (frame 5), settled
    by about 270 to 300 ms, with a slight overshoot;
  - the home screen behind blurs and dims while the app comes up.
  Closing: about four frames (about 130 ms) for the card to reach its icon, while the home screen
  comes back into focus. Not measurable from this footage: corners of the card frame by frame (the
  phone is held at an angle and blurred), so no angle and no perspective distance.
- **(I) A third party's reconstruction** for jailbroken phones
  ([source](https://github.com/Sini921/ios26-27-anims)) draws the launch as a 3 by 3 mesh whose
  rows each ride their own critically damped spring (opening on a response of about 0.24 s,
  closing about 0.34 s), each row's response scaled by up to ±50% by the icon's height on the
  screen. Read in its code, for an icon in the lower half the bottom row is the quicker one on
  opening, which is the opposite of what the recording shows. It is an imitation; we follow the
  recording.

What we take from it: the window grows out of the icon; its top edge leads and its bottom edge
follows on a slower curve; a slight bounce; about 0.3 s. The background's blur and dim belong to
the phone's home screen, not to a window, and are left out (the page has a switch to dim the
wallpaper, off by default).

### 2.3 Sheets and windows

- **(D)** Since iOS 26, sheets, dialogs and menus morph out of the control that presents them
  (SwiftUI: `matchedTransitionSource` with a zoom navigation transition); partial-height sheets
  are inset and float, their corners following the device's
  ([WWDC25 session 323](https://developer.apple.com/videos/play/wwdc2025/323/)). No timings are
  published.
- We found nothing on how iPadOS windows open and close beyond that
  ([WWDC25 session 208](https://developer.apple.com/videos/play/wwdc2025/208)).

### 2.4 Springs, interruption and reduced motion

- **(D)** Apple's motion is springs described by a perceptual duration and a bounce; the default
  is a duration of 0.5 s with no bounce, and the presets are `smooth` (bounce 0), `snappy` (0.15)
  and `bouncy` (0.3). Mass 1, stiffness (2π / duration)², damping ratio 1 − bounce; bounces above
  about 0.4 are discouraged ([WWDC23 session 10158](https://developer.apple.com/videos/play/wwdc2023/10158/),
  [snappy](https://developer.apple.com/documentation/swiftui/animation/snappy(duration:extrabounce:))).
  Our renderer's springs are defined the same way (a duration and a bounce, read in its source),
  so the framework's `spring` prop draws these presets as they are.
- **(D)** Interrupted, "a spring animation uses the velocity it had when it was retargeted as the
  initial velocity towards its new destination": a close during an open turns back from where the
  window is, without a jump or a stop.
- **(D)** With Reduce Motion, the Human Interface Guidelines ask to reduce "zooming, scaling, and
  peripheral motion", to tighten springs, to avoid animating depth, to replace "transitions in x-,
  y-, and z-axes with fades", and to avoid animating into and out of blurs
  ([HIG, Accessibility](https://developer.apple.com/design/human-interface-guidelines/accessibility)).
  Hence the page's reduced-motion case: a short fade, nothing else.

## 3. Other desktops

### 3.1 KDE: Glide (not the default)

**(D)**, read in KWin's source ([glide.cpp](https://invent.kde.org/plasma/kwin/-/blob/master/src/plugins/glide/glide.cpp),
[glide.kcfg](https://invent.kde.org/plasma/kwin/-/blob/master/src/plugins/glide/glide.kcfg)):

| | Opening | Closing |
| --- | --- | --- |
| Pivot | the top edge | the bottom edge |
| Rotation about the horizontal axis | 3° to 0° | 0° to 3° |
| Pushed back in depth | 30 to 0 | 0 to 30 |
| Opacity | 0.4 to 1 | 1 to 0 |
| Curve | Qt's `InCurve` | Qt's `OutCurve` |
| Duration | 160 ms, times the global animation speed | the same |

The window is drawn as a 20 by 20 mesh projected through a frustum with a 60° field of view.
Reading the transform (rotate by minus the angle about X, then translate back by the distance),
the bottom edge starts tipped away from the viewer **(I)**. Older versions defaulted to −90° over
350 ms ([review D11976](https://phabricator.kde.org/D11976)); a request to make Glide the default
was declined in favour of Scale ([bug 446707](https://bugs.kde.org/show_bug.cgi?id=446707)).

### 3.2 KDE: Scale (the default)

**(D)**, read in its source ([main.js](https://invent.kde.org/plasma/kwin/-/blob/master/src/plugins/scale/package/contents/code/main.js)):
200 ms; opening, scale 0.8 to 1 and opacity 0 to 1 on an out-cubic curve; closing, the reverse on
an in-cubic. A close during an opening cancels the opening; no velocity carries over.

### 3.3 GNOME

**(D)**, read in GNOME Shell's `js/ui/windowManager.js` (main branch): a normal window opens in
150 ms on an ease-out-expo curve, pivoted on the middle of its bottom edge, from a scale of 0.01
across and 0.05 down to 1, and opacity 0 to 1; it closes in 150 ms on an ease-out-quad curve,
pivoted on its centre, to a scale of 0.8 and opacity 0. Dialogs take 100 ms. With animations
reduced, the scaling is dropped and the fade stays.

### 3.4 macOS

**(D)** `NSWindow.animationBehavior` names the kinds (default, document window, utility window,
alert panel, none) with no timings or scales
([documentation](https://developer.apple.com/documentation/appkit/nswindow/animationbehavior-swift.enum)).
We found no published measurement of the default open (a short fade and scale) or of the genie
minimise. They can be measured in the project's macOS test machine if wanted.

### 3.5 Windows 11

**(D)** The design system's motion tokens: durations of 83, 167 and 250 ms, entering on
`cubic-bezier(0, 0, 0, 1)` and exiting on `cubic-bezier(1, 0, 1, 1)`
([Microsoft Learn](https://learn.microsoft.com/en-us/windows/apps/design/motion/timing-and-easing)).
The window manager's own open and close is a 2D scale and fade whose values live in the system's
animation data; we found no reliable numbers.

## 4. What "the top arrives first" can be

The recording shows the top edge leading; it does not show how the bottom edge is held back.
Three geometric readings **(I)**:

1. **A tilt about the top edge, with perspective, that settles more slowly than the window's
   growth.** The window grows out of the icon about its top edge, which the travel brings home on
   the quicker spring; the bottom edge, tipped away (narrower and higher), follows on the slower
   one. A tilt of a few degrees holds the bottom edge back by only a few points: on the page's
   390 pt window, at 6°, the bottom edge is drawn at most 4.6 pt higher and 7.6 pt narrower than
   without the tilt (from 0.15 to 0.3 of the opening), and half a point when the top edge gets
   home (12° doubles that). It reads more as depth than as lag.
2. **A stretch: the top edge on the quicker spring, the bottom edge on the slower one**, with no
   perspective: the window's height is whatever lies between them, a vertical scale about the
   top edge worked out each frame. The bottom edge's lag can be as large as the springs make it.
3. **Rows that settle one after another** (a mesh warp, as the reconstruction draws it). It bends
   the window rather than tilting or stretching it. Our renderer has no mesh deformation; it is
   not on the page.

Readings 1 and 2 are both on the page at the same timings ("Top first (tilt)" and "Top first
(stretch)"), for the owner to say which is the one they saw. KDE's Glide is reading 1 without the
growth from an icon: the top edge does not move at all.

One difference from the phone matters more than the choice between the two: where the window
grows from. There the app fills the screen and the icon lies inside it, so the top edge moves up
to its place while the bottom edge moves down to its: both have a long way to go, and the top
edge visibly gets there first. On our desktop the dock is below the window, so from the dock icon
both edges rise, and the bottom edge starts close to its place. The page offers three origins
("Opens from") to show it:

- **Dock icon** (the default): a card the icon's size at the icon.
- **In place**: a card 0.85 of the window's size whose top edge is 8 pt below the window's, so the
  top edge has a short way to go up and the bottom edge a long way down. We chose this geometry
  because it puts the top edge home early (at 0.38 of the opening) while the bottom edge is still
  visibly short; the reverse proportions (the top edge with the long way) would hide the lead as
  the dock does.
- **Center of the screen**: a card the icon's size at the screen's centre, a launcher's result:
  the top edge goes up and the bottom edge down, as on the phone.

What is left of each edge's way at 0.3 of the opening, with the defaults (tilt 6°, the bottom
edge's spring 1.35 times slower), computed from the page's own model and checked against the
renderer's pictures (section 7) **(I)**:

| Opens from | Way to go: top edge, bottom edge | Left at 0.3: top edge | bottom edge, tilt | bottom edge, stretch |
| --- | --- | --- | --- | --- |
| Dock icon | 445 pt up, 80 pt up | 103 pt (23%) | 14 pt (18%) | 33 pt (40%) |
| In place | 8 pt up, 51 pt down (63 with the tilt) | 2 pt (23%) | 17 pt (27%) | 20 pt (40%) |
| Center of the screen | 203 pt up, 162 pt down | 47 pt (23%) | 42 pt (26%) | 65 pt (40%) |

The shares come from the springs and are about the same from every origin; the points are not.
From the dock icon the bottom edge is nearer its place in points for the whole opening, so only
the stretch shows the top edge leading, and then mostly as the window drawn a little taller than
at rest. In place and from the centre the top edge's lead can be seen in both readings, and
plainly with the stretch: in place the top edge is home at 0.38 with the bottom edge still 10 pt
(tilt) or 14 pt (stretch) short; from the centre, at 0.65, 1.4 pt or 7.5 pt short.

## 5. The page

"Windows: opening and closing (try)", in the canvas's group Prototypes/Windows
(`apps/prototypes/windows/`). A small desktop (the Materials prototype's wallpaper, a menu bar
and a dock on today's popup material) with one window (the Files prototype in its
`WindowFrame`, with the translucent chrome material or opaque chrome). The animations:

| Choice | Opening | Closing | Basis |
| --- | --- | --- | --- |
| None | appears whole | gone at once | today, D62 |
| Fade and scale | opacity 0 to 1, scale 0.96 to 1 about the centre | the reverse | the plain baseline (KDE Scale, GNOME's close, our dialog token) |
| Top first (tilt) | out of the dock icon (its size and place), growing about the top edge on a spring of 0.3 s with a slight bounce (0.1); a 6° tilt about the top edge (bottom away) on a spring 1.35 times slower; a quick fade-in (0.09 s) | into the icon, 0.24 s, the top edge leaving first: a 4° tilt about the bottom edge (top away) on a spring 1.35 times quicker | the reference (section 2.2) |
| Top first (stretch) | the same, with the bottom edge on the slower spring by a vertical stretch instead of the tilt | the same, the top edge on the quicker spring | the reference, the other reading |
| Glide | KDE's numbers: 3° about the top edge, pushed back 30 (a scale of 0.976 about the top edge, which is what a push back with the vanishing point there draws), from 40% opacity, 160 ms | 3° about the bottom edge, to 0 | KDE Glide |
| From the dock | a plain zoom out of the icon, with a fade | back into it | the reference without its lag, macOS's dock |

Controls (our components): where the window opens from (the dock icon, in place, or the centre
of the screen; section 4), for the kinds that grow out of something; for each direction, the duration, the tilt (0 to 12°), how much the
bottom edge lags (or the top edge leads, closing), the start scale (0: the icon's size), a rise or
drop, and the curve (springs: smooth, slight, snappy, bouncy); the perspective distance; slow
motion (5 and 10 times slower); reduced motion (a 150 ms fade only, as Apple's guidance replaces
movement with a fade); a loop; translucent or opaque chrome; a picture or a plain wallpaper; dim
what is behind; a switch that closes an opening halfway through, to see an interruption; Open and
Close buttons and the key O; and a scrubber that holds the opening or the
closing at any point from 0 to 1 (0 to 1 spans the longest spring's duration; 0 and 1 are the
ends; let go, an opening held while the window is to be shown plays on from there), with the
window's edges given in numbers under the desktop.

A close during an opening turns back the way it came, from where the window is drawn: the
renderer's springs keep their speed (section 2.4). The stretch is the exception: the renderer sets
a one-axis scale at once rather than on a spring, so the page steps it itself, about every 8 ms
(a turn back keeps its place but not its speed).

Defaults are restrained, as the owner asked ("subtle"): 0.3 s, 6°, a perspective of 1200 pt.

## 6. What our renderer can do

Read in the renderer at the pinned commit (`kit/Cargo.toml`), 2026-12-18:

- It already draws a subtree turned about the horizontal or vertical axis with perspective, as
  CSS's `perspective(d) rotateX(a)` with `transform-origin`: the subtree is drawn into a layer
  of its own and composited as a perspective-projected quad, with hit testing through the inverse
  projection; a change springs on the element's own curve, and under the system's reduced motion
  it lands at once. It also has a one-axis scale (an affine layer, set at once, not sprung), an
  arbitrary-axis rotation and a 4 by 4 matrix. No renderer change is needed.
- What was missing was in the framework: no style property asked for any of it. This work adds
  six, named as CSS names them, decoded by the core and mapped by the backend (only the backend
  crate names the renderer's calls: `rotate_x`, `rotate_y`, `perspective`, `origin`,
  `scale_xy`): `rotateX` and `rotateY` (degrees), `perspective` (points, default 1000),
  `transformOrigin` (CSS keywords and percentages), `scaleX` and `scaleY`. They are inline style
  properties for now (`docs/protocol.md`, "Transforms"); Tailwind's `rotate-x-*`, `perspective-*`,
  `origin-*` and `scale-x-*` classes would be added to both style resolvers when components need
  them.
- Cost: a turned or stretched window is drawn into an offscreen layer each frame it moves, then
  composited; the chrome's backdrop blur is drawn inside that layer. Measured in section 7.

## 7. Measurements

**Frame times** (`tests/bench/window_frames.mjs`), on the remote build machine (18 processors,
in the workflow's container: no GPU, so the renderer draws with its software painter, as it would
on a machine without one), 2026-12-18, at the commit before the window was widened (600 by 380 pt).
The page loops its opening and closing for 4 s on the picture wallpaper; only frames drawn are
counted. Milliseconds, median and 95th percentile; "update" is the view, layout and paint lists,
"encode" the painter's drawing.

| Scale, chrome | Animation | Update | Encode | Frames a second |
| --- | --- | --- | --- | --- |
| 1, translucent | Top first (tilt) | 1.7 / 4.5 | 21.8 / 54.9 | 23 |
| 1, translucent | Top first (stretch) | 3.7 / 4.8 | 25.2 / 53.8 | 17 |
| 1, translucent | Fade and scale | 1.7 / 4.4 | 46.6 / 51.0 | 13 |
| 1, opaque | Top first (tilt) | 1.5 / 3.8 | 14.8 / 18.6 | 38 |
| 1, opaque | Top first (stretch) | 2.9 / 4.2 | 13.4 / 16.7 | 37 |
| 1, opaque | Fade and scale | 1.2 / 3.1 | 12.6 / 15.0 | 28 |
| 2, translucent | Top first (tilt) | 1.2 / 3.7 | 42.2 / 99.2 | 12 |
| 2, translucent | Top first (stretch) | 2.8 / 3.5 | 44.3 / 103.4 | 11 |
| 2, translucent | Fade and scale | 1.2 / 4.3 | 93.9 / 98.7 | 9 |
| 2, opaque | Top first (tilt) | 1.0 / 3.3 | 38.2 / 42.7 | 17 |
| 2, opaque | Top first (stretch) | 2.7 / 3.8 | 38.6 / 44.3 | 16 |
| 2, opaque | Fade and scale | 1.2 / 3.9 | 42.0 / 46.2 | 14 |

What they say, with one reservation that outweighs the rest: **on these machines the renderer does
not draw the turn at all** (below), so the rows for the two "Top first" readings measure the zoom,
the travel and the fade, not a tilted or stretched window.

- With opaque chrome the openings cost what the fade costs (14.8 ms median at scale 1 against
  12.6, 38.2 against 42.0 at scale 2). Every frame repaints the whole desktop, which is most of
  the cost: the frames drawn while the window was still ("None") encode in 12 to 16 ms at scale 1
  and about 38 ms at scale 2.
- The translucent chrome is what costs: its backdrop blur is drawn again each frame the window
  moves, 47 ms median for the fade at scale 1 and 94 ms at scale 2. The opening from the icon is
  cheaper than the fade because the window is small for much of it.
- The stretch's update is 1 to 2 ms more, from the page stepping the scale itself every 8 ms.
- The software painter does not keep up with 60 frames a second here, at either scale, even
  opaque. The GPU painter was not measured (no GPU on the build machines).

**What is not drawn on Linux without a GPU** (found 2026-12-18, build machine and remote, the
renderer at the pinned commit; task T156). The core decodes `rotateX` and the others, and the
renderer takes them into an element's bounds (a 720 by 390 window under `rotate-12` reports a 785
by 531 box), but the software painter's picture is not transformed: neither `rotateX` and
`rotateY`, nor the existing `rot` (the `rotate-*` classes), nor `scaleX` and `scaleY`, on any
element. Uniform `scale`, `off` and `opacity` are drawn. **So the workflow's pictures and checks
show the zoom, the travel and the opacity only**; its `tilt-drawn` and `stretch-drawn` checks
print GAP (T156) there instead of failing.

**On the GPU painter the tilt and the stretch are drawn**, proved by hand on 2026-12-18 in the
macOS test VM (Metal), from this branch, with off-screen pictures of the held poses drawn whole
(opacity 1). Edges in points (the window's at rest: top 64, bottom 454, 720 wide); widths are
measured 12 pt in from each edge, inside the rounded corners, so the measured ratio sits a little
nearer 1 than the model's ratio at the edges:

| Held pose | Drawn: top, bottom | Model: top, bottom | Drawn bottom/top width | Model |
| --- | --- | --- | --- | --- |
| Glide, 12°, at 0 | 64.0, 421.5 | 64.0, 421.3 | 0.941 | 0.937 |
| Top first (tilt), 6°, at 0.2 | 270.0, 486.5 | 269.9, 486.4 | 0.980 | 0.979 |
| Top first (tilt), 6°, at 0.5 | 81.0, 455.0 | 80.7, 455.3 | 0.996 | 0.996 |
| Top first (stretch), at 0.3 | 167.5, 486.5 | 167.4, 486.6 | 1.000 | 1.000 |
| Top first (stretch), at 0.5 | 81.0, 464.5 | 80.7, 464.7 | 1.000 | 1.000 |
| A 400 by 200 box, `rotateX: -40`, perspective 1000, about its top | 100.0, 236.0 | 100.0, 235.8 | 0.907 | 0.886 at the edge |
| A 400 by 200 box, `scaleY: 0.5` about its top | 100.0, 200.0 | 100.0, 200.0 | 1.000 | 1.000 |

At the start of an opening ("Top first" at 0, the icon's size) the card is too small to measure
a width ratio; its edges are where the model puts them (509 and 534, against 509 and 534). The
existing `rot` was drawn too (`rotate-12`).

**Geometry**: the behaviour check (`apps/prototypes/test/window-motion.mjs`, the part `windows`)
finds the window's top and bottom edges in the renderer's picture at held points and compares them
with the page's model: "Top first (tilt)" within about 1 pt at 0.5 and 1 (2.5 pt allowed; at
these points the tilt is under 2° and changes an edge by under 2 pt), and the plain zoom from the
centre of the screen at 0.3. Its `tilt-drawn` check holds Glide at 12° and expects the bottom edge
narrower by what the model says; it fails while the turn is not drawn.

**The material while it moves** (T182): a backdrop blur inside a layer used to read only what
that layer had drawn, so while the window faded or turned (both draw it as a layer) its chrome
showed its tint over the sharp wallpaper, and was blurred again once it rested. The GPU renderer
now lets a blur read the window behind layers that only fade or move, through their transforms,
at every frame (the fork's patch noted in `kit/patches/rune/README.md`, in the pin since
2026-12-18). The `blurred-*` checks of the same part hold the top kind's opening at 0.3 and closing at
0.15, and the fade's at 0.5 and 0.1, light and dark, and measure how much of the sharp
wallpaper's detail shows through the sidebar: at most what the window's opacity lets through,
plus 0.03. The software painter is unchanged: it draws no turn (T156), and a blur inside a
fading layer there still reads that layer alone, so all of them are gaps on it, and CI's
pictures show the fade's material unblurred while it moves.

## Sources

Linked in place above. The renderer's API was read in its source at the pinned commit; the
desktops' numbers in their source code on their main branches.
