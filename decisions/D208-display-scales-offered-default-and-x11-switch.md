---
id: D208
title: The display scales offered, the default from the screen's density, and a per-app switch for X11 apps; exact drawing and drawing at 2 and shrinking are both kept to compare
status: decided
date: 2026-12-21
decided_by: owner on the orchestrator's proposal
supersedes: []
superseded_by: []
refined_by: [D285]
refines: [D205]
specs:
  - specs/02-desktop-environment.md
  - specs/kit-plan.md
  - desktop/compositor/docs/proposals/display-scale.md
---

# D208: The display scales offered, the default, and X11 apps; both ways kept to compare

The desktop offers display scales in steps of 25 percent, each nudged so that the screen divides
into whole points, and picks the default from the screen's density. An X11 app gets a switch of its
own in the system's menu that has the compositor scale it by 2 instead of letting it scale itself.
Whether the screen is reached by drawing at the exact scale (D205) or by drawing everything at 2
and shrinking it, as macOS does, is not decided: the compositor offers both, with a switch, so
that the owner can compare them.

**Status:** refined on 2027-01-01 by [D285](D285-display-sizes-are-real-resolutions-drawn-at-twice-and-shrunk.md) (the sizes offered are real resolutions, drawn larger and shrunk, for now). Decided on 2026-12-21 by the owner, on the desktop coordinator's proposal. It refines
[D205](D205-display-scale-exact-drawing-and-whole-pixel-lines.md): D205's first trial (exact
drawing) stands as a trial, now explicitly beside the other way. Nothing of it is built.

## Context

The display scale proposal (`desktop/compositor/docs/proposals/display-scale.md`, task T268) put
four questions to the owner. The answers to questions 1 and 4 are D205: apps that can draw at any
scale draw at the exact scale, and a 1 pt line is the nearest whole number of device pixels, both
as trials. Questions 2 and 3 were asked back on T268 with a proposal from the desktop's
coordinator, and the owner answered them there. The examples of task T289 (our interface drawn at
1.25, 1.5 and 1.75 exactly, beside the same drawn at 2 and shrunk, and a 1 pt line drawn three
ways) reached the canvas in the same hour; whether the owner had looked at them before answering
is not known.

What was proposed for question 2, the scales offered:

- steps of 25 percent, from 100 up to 200 (up to 300 on a screen dense enough for it), each nudged
  to the nearest scale that divides that screen into whole points, so that a maximized window fills
  it exactly;
- shown in Settings as macOS does, four or five steps from larger text to more space, each with the
  size it looks like and no number to type. For example, on a 2560x1664 laptop panel: 2040x1326
  (125), 1700x1105 (150), 1460x949 (175), 1280x832 (200); on a 27-inch 4K screen: 3072x1728 (125),
  2560x1440 (150), 2192x1233 (175), 1920x1080 (200);
- the default picked from the screen's physical size: the step nearest to about 125 points per inch
  on a laptop's own panel and about 110 on a desktop screen. That gives 175 on the 2560x1664 panel
  above (as macOS does there), 150 on a 13.5-inch 2256x1504 panel and on a 27-inch 4K screen, and
  200 on a 27-inch 5K screen. The two targets were the coordinator's proposal, not measured on
  people;
- one point left to try on each panel: apps are told the scale in 120ths, so a scale nudged to fill
  the screen is not always one an app can match to the last pixel.

What was said and proposed for question 3, X11 apps (when the compositor runs them through
Xwayland):

- X11 has no standard way to pass a scale, and no notion of a window's scale. There are
  conventions that current toolkits read: the `Xft.dpi` resource (96 times the scale), the
  XSETTINGS values GTK reads, and environment variables per toolkit (`GDK_SCALE`,
  `QT_SCALE_FACTOR`);
- the proposal: give X11 apps the screen's real pixels with every one of these hints set, so that
  they scale themselves (one scale for all X11 apps), as KDE and COSMIC do by default; and, only if a
  real app needs it, a switch per app that has the compositor scale it instead.

## The decision, in the owner's words

Owner, 2026-12-21, answering task T268:

> 2. Yes. But we'll also do a test with a full 2x scale that we scale down. I haven't fully
> decided. Avoiding this kind of pixels is also why there are benefits to that approach.
>
> 3. Yeah, I like the idea to have a per-app switch in the system menu (only for X11 apps) to
> scale x2 instead of letting the app do it. For the default: yeah that sounds like a good rule.

## What is decided

- **The scales offered:** as proposed above, steps of 25 percent nudged so that the screen divides
  into whole points, shown as the size each looks like.
- **The default:** picked from the screen's density, the step nearest to about 125 points per inch
  on a laptop's own panel and about 110 on a desktop screen.
- **X11 apps:** they scale themselves by default, from the hints the desktop sets. For X11 apps
  only, a switch per app in the system's menu has the compositor scale that app by 2 instead of
  letting the app do it.

## What is not decided

- **Exact drawing against drawing at 2 and shrinking.** The owner will also test everything drawn
  at 2 and shrunk to the screen ("a full 2x scale that we scale down") and has not chosen between
  that and D205's exact drawing: "I haven't fully decided." The owner's stated reason for the other
  way: "Avoiding this kind of pixels is also why there are benefits to that approach." Which pixels
  are meant was not said. The coordinator sees two readings and has not asked which: the pixels
  left over when a screen does not divide into whole points at a scale, which is what the nudged
  steps of question 2 work around and which drawing at 2 and shrinking never has (any size in
  whole points can be shrunk to the screen); or the uneven line widths of exact drawing, a 1 pt
  line one device pixel wide at 1.25 and 1.5 and two at 1.75, where the shrunk picture keeps every
  line's weight and is soft.
- So the compositor must offer both ways of reaching a scale between 1 and 2, with a switch between
  them, to compare on a real screen (task T292). D205's line rule (4b) applies to the exact way.
- The 120ths point above, which has to be tried on each panel.

## Why

The owner gave no reasons beyond the words above: the scales and the default were accepted as
proposed ("Yes", "that sounds like a good rule"), the switch for X11 apps because the owner likes
it, and the other way is kept for the reason quoted under "What is not decided".

The proposal's reasons, the coordinator's and not the owner's:

- **Scales that divide the screen into whole points** remove most of fractional scaling's known
  faults (one-pixel gaps beside a maximized window, a pixel of stretch) at no cost, until the newer
  protocol that lets apps and the compositor speak in pixels is in our compositor and the toolkits.
- **Real pixels for X11 apps** make GTK, Qt, Chromium and Electron apps draw sharp at the right
  size; the switch covers an old app that reads none of the hints and comes out small, which then
  comes out the right size and blurry.

## Costs and consequences accepted

- **Two ways to build in the compositor, not one,** until the owner chooses: the exact way of D205
  (each app told its exact scale, its pixels shown one for one) and the macOS way (every app told 2,
  the result shrunk to the screen), switched without a restart. Under the macOS way every app draws
  about 1.8 times the pixels at 1.5, and 2.6 times at 1.25 (the proposal, section 8).
- **One scale for all X11 apps** that scale themselves: on two screens of different density it is
  right on one of them. An app switched to the compositor's scaling is blurry.
- **The default's targets are not measured** on people; they may move once real screens are tried.

## What is built (2026-12-21)

The compositor's first two stages (task T292) are on `main`. This section says what they do
against the decision; it changes nothing of it.

- **Both ways, behind a switch.** A scale between whole numbers is drawn exactly, or composed at
  the next whole number and shrunk to the screen, switched without a restart, so that the owner
  can compare them on a real screen. That comparison has not been made yet.
- **The default is in whole steps for now** (1, 2 or 3), from the same two targets: the Mac
  laptops' own panels get 2 (when the screen reports its physical size; 1 when it does not), a
  27-inch 4K screen 2, 1080p screens 1, and a 15.6-inch 1080p laptop 1. The quarter steps of this
  decision would give about 1.75, 1.5, 1 and 1.25 there. The whole steps are the coordinator's
  interim choice, taken so that no fractional scale is anyone's default before the two ways have
  been compared; they are not a change of the decision.
- **The scales offered in Settings** and **the switch for X11 apps** are not built: there is no
  Settings app, and the compositor does not run X11 apps yet. A scale is given at the session's
  start or over the compositor's development socket.
- **Bounds added by review:** a scale that would make a screen larger than 8192 points a side is
  refused, and the shrunk picture is bounded in size.

## Refined 2026-12-22: exact drawing, for now

The owner compared the two ways on a real screen (an Apple Silicon laptop's own panel, with the
compositor's switch between them) and answered the question left open above, in task T292:

> "option 1: Exact: apps draw at the fractional scale; It's honestly very close. Let's do exact
> for now. I might do more tests with different displays in the future, so maybe keep it fairly
> easy to switch. No need to expose in settings though."

So:

- Between 1 and 2, the exact way is the one Rouge uses. It already was the compositor's default.
- Drawing at 2 and shrinking stays in the compositor, behind the same switch as before (the
  compositor's `--scale-way`, and the session tool's `scale dev <scale> exact|shrink`, without a
  restart), so that the comparison can be made again on other displays. Its checks stay.
- The choice is not shown in Settings.

The reason given is the comparison itself: the two were "very close" on that screen, and exact
drawing was already the default. This is a choice "for now", made on one panel; the owner may
compare again on other displays.

What it costs: the shrinking way's code and checks are kept for a way no person is offered.

## Links

- [D205](D205-display-scale-exact-drawing-and-whole-pixel-lines.md), which this refines.
- `desktop/compositor/docs/proposals/display-scale.md`: the options, the measurements and the
  recommendation (sections 5, 7, 8 and 10).
- [specs/02-desktop-environment.md](../specs/02-desktop-environment.md), section 10.8;
  [specs/kit-plan.md](../specs/kit-plan.md); tasks T268, T289 and T292.
