---
id: D238
title: Every window has a double line at its edge, and its chrome takes a tint of the wallpaper
status: decided
date: 2026-12-23
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D226]
specs:
  - specs/13-app-framework.md
---

# D238: The window's edge is a double line, and its chrome is tinted by the wallpaper

A window has two thin lines at its edge, a dark one outside and a light one inside, in light and in dark. The window's chrome (its sidebar and header, not its content) takes a share of the wallpaper's average color.

**Status:** decided on 2026-12-23 by the owner, in the design rounds of tasks T612 and T622. Built the same day: both are on `main`, in the compositor and the framework.

## Context

Two remarks of the owner, a day apart, about the same gray.

On the material: "have an agent explore the same "tint windows with wallpaper" option that macOS has. That would help make our window background material look less grey all the time".

On a laptop, about two app windows that overlap: "the two windows almost blend with one another at the top." An app's window that draws its own header had no line at all at its edge, and the shadow falls downward, so nothing stood between two light grays.

## The edge

| | Outside, 1 pt | Inside, half a point |
| --- | --- | --- |
| Light | black at 22% | white at 90% |
| Dark | black at 90% (85% on a window without focus) | white at 20% |

The owner had seen both lines in dark and asked for the same in light: "I like that effect. Can we try having the same effect in light mode?"

**What else was tried for light's outside line:** a dark gray, less see-through (#666666 at 60%). It is firmer over a light window. Over a dark wallpaper, where the black line vanishes, it shows as a thin gray outline. The coordinator and the design agent both leaned to the gray. The owner asked what macOS does in light, was told that its line adds about 16% to its shadow, and answered: "Let's go for the 22% option we already had."

**Why light and dark differ so much:** the outside line only has to be darker than what is around it. In light, 22% already is. In dark, everything around is almost black, and 22% would disappear between two windows.

## The tint

The owner's answer to the round's four questions: "Whole picture. Strong. Chrome. Material."

- **Whole picture:** the average color of the whole wallpaper. The other candidate was the part under each window, as macOS does. It would have made every moving window paint itself again in every frame, and its color would have trailed behind.
- **Strong:** 30% of that color's hue and strength of color. The other steps were 10% and 20%.
- **Chrome:** the window's own surfaces. The content stays neutral.
- **Material:** the see-through material of D226, tinted. Where the blur is not offered, the opaque form takes the same tint.

The surface keeps its lightness, so text keeps its contrast: measured over the most colorful of six wallpapers, the worst case in light goes from 4.8 to 4.7 for secondary text. macOS blends with the color itself, which also moves the lightness; this departs from it on purpose. Over a gray wallpaper the chrome stays gray.

The owner gave the go for both on the same day: "Time to go ahead and ship the tinted and double line."

## How it is built

This part is the coordinator's design, not the owner's words.

- The compositor draws the wallpaper (D236), so it has the picture and takes its average once, when the picture changes.
- An app tells the compositor which fill its chrome has, and leaves it unpainted. The compositor paints it, tinted, under the app's picture.
- **No app learns the wallpaper's color.** An earlier plan sent the color to each window. Any app could then have read it, and two apps could have guessed from it that they run for the same person.
- The line outside is drawn by the compositor with the window's shadow; the line inside by the framework, or by the compositor's own title bar.

## What it costs

- An app that is not built with our framework keeps its own colors, as on macOS. The title bar the desktop draws for it stays an untinted gray for now.
- An app's own picture of its window no longer holds the chrome's fill. A check that judges the chrome reads the compositor's picture.
- A window has to tell the compositor whether it is light or dark, so that it gets the right outside line (T812). One that says nothing gets light's.

## Open

- Whether the person can turn the tint off, as on macOS.
- Whether menus, the menu bar and the dock, which use the same material, take the tint too. The owner's answer was about windows.
