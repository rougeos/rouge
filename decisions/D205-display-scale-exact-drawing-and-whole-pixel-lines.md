---
id: D205
title: Between 1x and 2x, apps that can draw at any scale draw at the exact scale, and a 1 pt line is the nearest whole number of device pixels (both as trials)
status: decided
date: 2026-12-21
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D208]
specs:
  - specs/02-desktop-environment.md
  - specs/kit-plan.md
  - desktop/compositor/docs/proposals/display-scale.md
---

# D205: Display scale: exact drawing, and whole-pixel lines

On a screen between 1x and 2x (a scale of 1.25, 1.5 or 1.75), an app that can draw at any scale,
ours among them, draws at the exact scale, and the compositor shows its pixels one for one. A line
of 1 pt is drawn as the nearest whole number of device pixels: one at 1.25 and at 1.5, two at
1.75.

**Status:** decided on 2026-12-21 by the owner, both points as trials: they hold until they have
been felt on a real screen, and may be changed then. Nothing of it is built.

Refined by [D208](D208-display-scales-offered-default-and-x11-switch.md) (2026-12-21): the first
trial (exact drawing) stands as a trial, now explicitly beside the other way, drawing at 2 and
shrinking, which the compositor offers too so that the two can be compared.

## Context

The owner asked for full support of high-density displays, and for the ways of doing it to be
laid out to choose from: "I know some DEs do fractional scaling, whereas others do the macOS
approach of 2x scaling and then scale down of the resulting image." Panels between 1x and 2x are
the normal case on the first machines we target: a 13-inch laptop panel of 2256x1504 wants about
1.5, one of 2880x1920 about 1.75, a 27-inch 4K screen about 1.5.

A scale between 1 and 2 can be reached two ways. The app draws at the exact scale (1.5 pixels to
the point at 1.5), and the compositor shows its pixels as they are. Or the app draws at 2 and the
result is shrunk to the screen, by the compositor for each window or once for the whole screen, as
macOS does. Every major Linux desktop now does the first for apps that can and the second for the
rest. The analysis, with measurements of our own renderer, is in the proposal
`desktop/compositor/docs/proposals/display-scale.md` (task T268), which put four questions to the
owner. This record holds the answers to two of them.

A second, smaller question follows from the first: drawn at the exact scale, how wide is a line
of 1 pt? Our renderer today floors every line width to whole device pixels, as Chromium does with
CSS borders, so a 1 pt line is one device pixel at every scale below 2: crisp, but thinner relative
to the rest of the interface (0.57 pt at 1.75). Drawn at 2 and shrunk, the same line keeps its
weight and loses its edge.

## Options considered

The proposal's question 1, for apps that can draw at any scale, ours among them:

- (a) each draws at the exact scale and is shown one for one (recommended; GNOME 50, KDE, COSMIC);
- (b) the macOS way for every app: drawn at 2 and shrunk, uniformly soft, about 1.8 times the
  drawing and memory at 1.5;
- (c) the exact scale for our own apps only, the macOS way for every other app.

The proposal's question 4, a 1 pt line at fractional scales:

- (a) always one crisp device pixel below 2, as today: crisp, but thinner relative to the rest at
  1.5 and 1.75;
- (b) rounded to the nearest whole number of pixels: one at 1.25 and 1.5, two at 1.75; crisp,
  closer to the design's weight;
- (c) the exact width, soft (1.5 pixels at 1.5), as the macOS way gives.

## The decision, in the owner's words

Owner, 2026-12-21, answering task T268:

> 1. Let's go with a for now. We'll see how it feels.
>
> 4. Let's try b.

## Why

The owner gave no reason beyond trying it. The reasons below are the proposal's, the
coordinator's recommendation for question 1, not the owner's statement:

- **Sharper, in our own pictures.** Drawn at exactly 1.5, our interface is sharper than the same
  drawn at 2 and shrunk with the filter a compositor uses (one bilinear sample per pixel): the
  shrunk text keeps about 80% of the exact picture's edge contrast at 1.5 and about 75% at 1.75,
  and a 1 pt border becomes two soft rows instead of one crisp one.
- **Less drawing and memory.** Drawing at 2 for a screen at 1.5 draws 1.78 times the pixels (2.56
  times at 1.25) and needs that much more memory for every window's buffers; on our CPU painter a
  full redraw cost 1.5 to 1.6 times as much at 2 as at 1.5, before the compositor's shrinking.

For question 4 the proposal made no recommendation; (b) is the owner's pick, to try.

## Costs and consequences accepted

- **Rounding is ours to get right.** Window positions and sizes travel between apps and the
  compositor in whole points, which land on half pixels at 1.5: the compositor must round
  consistently, or one-pixel gaps and a pixel of blur appear (the proposal, sections 3 and 6).
- **Corners need the compositor's shader clip.** Our own apps draw through a viewport at every
  fractional scale, and a window drawn that way keeps square corners until the compositor's GPU
  path clips them in a shader; that becomes necessary before fractional scales are offered.
- **Apps that cannot draw at any scale** (GTK 3, Qt 5) are still drawn at 2 and shrunk: soft, as
  on every other Linux desktop. Not decided here; the proposal's recommendation for them is the
  next whole scale and the compositor's shrinking, never stretching from 1.
- **The line rule changes our renderer.** Today it floors a line's width; the trial rounds it
  instead, with a half rounded down (so 1.5 pixels is one). That is a change on our fork of the
  renderer, where line widths are snapped, not in the framework's interface. A 1 pt line then
  has a different number of pixels at 1.5 (one) and at 1.75 (two).
- **A trial can be undone.** If drawing at the exact scale does not feel right on a real screen,
  the macOS way for every app is a small change in the compositor (tell every client the next
  whole scale), not a redesign.

## What stays open

Questions 2 and 3 below were answered on 2026-12-21, and the choice between exact drawing and
drawing at 2 and shrinking was left open beside them: see
[D208](D208-display-scales-offered-default-and-x11-switch.md). The list as it stood when this was
decided:

- **Which scales are offered, and how the default is picked** (the proposal's question 2). Asked
  back on T268 with a proposal: steps of 25 percent nudged to divide the screen into whole points,
  the default from the screen's density. The owner will answer after seeing the examples.
- **X11 apps** (the proposal's question 3), when Xwayland comes: asked back on T268 with an
  answer to the owner's question about how X11 passes a scale.
- **Whether both trials hold** once they have been felt. The examples the owner asked for are task
  T289: the canvas's group "Lab/Display scale" shows our interface drawn at the exact scale beside
  the same drawn at 2 and shrunk, and a 1 pt line drawn three ways, one picture pixel on one screen
  pixel when the canvas is on a screen that runs at exactly 2.

## Links

- `desktop/compositor/docs/proposals/display-scale.md`: the options, the measurements and the
  recommendation (sections 5, 8 and 10; questions in section 11).
- [specs/02-desktop-environment.md](../specs/02-desktop-environment.md), section 10.8;
  [specs/kit-plan.md](../specs/kit-plan.md); tasks T268 and T289.
