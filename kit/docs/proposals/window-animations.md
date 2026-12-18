# Windows opening and closing: research for a trial page

This is the research behind T146, a canvas page on which window open and close animations can be
tried and tuned. The owner asked for "something inspired by iOS 27 where we have a subtle 3D effect
where the top of the window arrives first", and for the design to be understood before anything
was built. It is written for a reader who has not seen the conversations behind it. It decides
nothing: the page is a trial, and the rule that components have no entrance animation by default
(D62) is unchanged.

How claims are marked. **(D)** documented: the vendor's own documentation, session or source
code, linked. **(O)** observed: someone's recording, write-up or test of the shipped behaviour,
linked. **(I)** inferred: our own reading, or a third party's reconstruction. Sources were read on
2026-12-18. Nothing here was measured frame by frame from a recording: we had no way to step
through the vendor's videos within the project's rules, so no timing below comes from our own
frame study.

## 1. In short

- **The reference effect is not established.** We found no vendor documentation, session or
  write-up that describes a 3D tilt, a perspective, or "the top edge arriving first" in the
  current iOS release for windows, sheets or app launches. What is documented and observed is
  listed in section 2. The nearest real thing is the app launch reworked in an iOS 26 beta, which
  observers describe as a quick zoom with "a minor warp effect" reminiscent of the Mac's genie;
  a third party's reconstruction of it is a mesh warp whose rows settle one after another, not a
  rotation (section 2.2).
- **The closest documented prior art is KDE's Glide effect** (section 3.1): a rotation about the
  horizontal axis pivoted on the window's top edge, with perspective, pushed back a little in
  depth and faded in; 3 degrees, 160 ms by default. On opening the top edge stays in place while
  the rest swings into the screen's plane: the top is there first.
- **What we built from this** (section 5): "Top first", a tilt about the top edge with
  perspective (the bottom edge starts tipped away from the viewer) plus a small rise and a fade,
  in which the tilt settles more slowly than the rise, so the top edge is home before the
  bottom edge is. Beside it: none, a plain fade and scale, a Glide-like tilt with KDE's numbers,
  and a zoom from the dock icon. Every number is a control on the page.
- **Our renderer can draw a true perspective tilt today** (section 6); the framework only lacked
  a way to ask for it, which this work adds as three style properties (`rotx`, `persp`,
  `origin`).

## 2. iOS and iPadOS

### 2.1 What is known of the current release (iOS 27)

All **(O)**, from beta coverage; none of it describes a tilt.

- A depth effect on the wallpaper: with a depth wallpaper, pulling down Notification Center lets
  the photo's subject float over the apps while the clock drops in. A wallpaper effect, not a
  window transition ([Android Authority](https://www.androidauthority.com/apple-ios-27-developer-beta-3-wallpaper-3d-effect-3684729/),
  [MacRumors](https://macrumors.com/2026/07/06/ios-27-beta-3-features)).
- A "subtle bounce" opening and closing apps in a 27.3 beta, which the same report allows may be
  imagined ([Geeky Gadgets](https://www.geeky-gadgets.com/ios-27-3-beta-3-features/)).
- A changed open and close animation for Spotlight in a beta
  ([forum report](https://forum.betaprofiles.com/t/whats-new-in-ios-27-beta-5/23226)), and
  notifications sliding in from the side ([Mac Observer](https://www.macobserver.com/news/ios-27-to-introduce-new-left-side-notification-animation-for-iphone/)).

The owner may have seen the effect on a device. If so, the fastest way to pin it down is a
slow-motion recording of it (a phone filming the screen at 240 frames per second is enough), from
which the order of the edges, the angle and the timing can be read. Until then the page treats
"the top arrives first" as a design brief, not a copy.

### 2.2 App launch since iOS 26

- **(O)** An iOS 26 beta reworked the launch: about 150 ms faster overall, and front-loaded:
  "the app on iOS 26 expands to 90% of the screen while the app on the iOS 18 phone is only about
  halfway done", with "a minor warp effect that is reminiscent of how Mac windows minimise to the
  dock" ([9to5Mac](https://9to5mac.com/2025/08/14/ios-26-animation-speed-old-iphone-feel-faster/),
  [9to5Mac, beta 6](https://9to5mac.com/2025/08/11/ios-26-beta-6-makes-iphone-apps-launch-so-much-faster/)).
  No source says which edge leads.
- **(I)** An open-source reconstruction of the iOS 26 and 27 launch for jailbroken phones
  ([source](https://github.com/Sini921/ios26-27-anims)) draws it as a 3 by 3 mesh whose rows each
  ride their own critically damped spring: opening on a response of about 0.24 s, closing about
  0.34 s, each row's response scaled by 1 ± 0.25 to 0.5 times the icon's distance from the
  screen's centre. Read this way, the row nearest the icon settles first: from an icon in the lower
  half the bottom leads, from one in the upper half the top does. These constants are the
  author's estimates, not Apple's.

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

Three geometric readings, none confirmed as the reference's **(I)**:

1. **A tilt about the top edge, with perspective.** The top edge is on the axis, so it does not
   move; the rest of the window starts tipped away (its bottom edge narrower and higher than at
   rest) and swings into the screen's plane. This is Glide. The top is there from the first frame.
2. **A rise with a tilt that lags.** The window rises a little into place while also untilting
   about its top edge, the tilt on a slower curve than the rise: the top edge settles first, then
   the bottom edge. The top edge's arrival is a moment one can see, which reading 1 lacks.
3. **Rows that settle one after another** (a mesh warp, as the launch reconstruction draws it),
   the top row's spring the quickest. It bends the window rather than tilting it.

Readings 1 and 2 are a rigid tilt and our renderer draws them exactly (section 6). Reading 3 needs
a mesh deformation that the renderer does not have; it is not on the page.

## 5. The page

"Windows: opening and closing (try)", in the canvas's Prototypes group
(`apps/prototypes/windows/`). A small desktop (the Materials prototype's wallpaper, menu bar and
dock) with one window (`WindowFrame`, in today's chrome material or opaque). The animations:

| Choice | Opening | Closing | Basis |
| --- | --- | --- | --- |
| None | appears whole | gone at once | today, D62 |
| Fade and scale | opacity 0 to 1, scale 0.96 to 1 about the centre | the reverse | the plain baseline (KDE Scale, GNOME's close, our dialog token) |
| Top first | reading 2: a 6° tilt about the top edge (bottom away), a 12 pt rise, opacity 0 to 1 quickly; the tilt settles 1.4 times slower than the rise | the top leaves first: a tilt about the bottom edge (top away), a short drop, a fade | the owner's brief |
| Glide | reading 1 with KDE's numbers: 3°, pushed back 30 (a scale of 0.97 about the top edge, which is exact for a vanishing point there), opacity from 0.4 | about the bottom edge | KDE Glide |
| From the dock | scale from the dock icon's size at its place, with a fade | back into the icon | iOS app launch, macOS dock |

Controls (our components): duration, tilt, perspective distance, rise, start scale, how much
slower the tilt is, the curve (springs: smooth, snappy, bouncy), the same set again for closing,
slow motion (5 and 10 times), reduced motion (a 150 ms fade only), a loop, opaque or translucent
chrome, and a scrubber that holds the opening or the closing at any point from 0 to 1. A close
during an opening turns back from where the window is drawn (the springs keep their velocity,
section 2.4).

Defaults are restrained, as the owner asked ("subtle"): 0.32 s, 6°, a perspective of 1200 pt,
12 pt of rise.

## 6. What our renderer can do

Read in the renderer at the pinned commit (`kit/Cargo.toml`), 2026-12-18:

- It already draws a subtree turned about the horizontal axis with perspective (`rotate_x`,
  with `perspective` and an `origin`), as CSS's `perspective(d) rotateX(a)` with
  `transform-origin`. The subtree is drawn into a layer of its own and composited as a
  perspective-projected quad, with hit testing through the inverse projection; a change springs
  on the element's own curve, and under the system's reduced motion it lands at once. It also has
  `rotate_y`, an arbitrary-axis rotation, a 4 by 4 matrix and non-uniform scale. No renderer
  change is needed for this page.
- What was missing was in the framework: no style property asked for any of it. This work adds
  three, decoded by the core and mapped by the backend (nothing names the renderer):
  `rotx` (degrees, CSS's sign: positive tips the top edge away), `persp` (points, default 1000)
  and `origin` (`[x, y]` in fractions of the element's size, default the centre). They are inline
  style properties for now; Tailwind's `rotate-x-*`, `perspective-*` and `origin-*` classes would
  be added to both style resolvers when the owner wants them in components.
- Cost: a tilted window is drawn into an offscreen layer every frame it moves, then composited.
  How that interacts with the chrome's real-time backdrop blur, and what it costs a frame on the
  GPU and in the software painter, is measured in section 7.

## 7. Measurements

Filled in from the runs on Linux (section left for the results; see T146's log).

## Sources

Linked in place above. The renderer's API was read in its source at the pinned commit; the
desktops' numbers in their source code on their main branches.
