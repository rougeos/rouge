---
id: D226
title: One translucent material for menus, bars, sidebars, window chrome, the menu bar and the dock; the window's content area in dark gets a darker color of its own
status: decided
date: 2026-12-22
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D238]
refines: []
specs:
  - kit/design/theme.css
  - kit/design/tokens.md
  - specs/kit-plan.md
---

# D226: One translucent material

Menus and popups, toolbars, sidebars, a window's chrome, the menu bar and the dock all draw one material: a light gray wash in light (#f2f2f2 at 84%) and a dark one in dark (#1b1b1b at 85%), over a 30 pt blur of what is behind, with that backdrop's saturation raised 2.4 times. In dark, a window's content area is #040404, a color of its own; in light it stays white.

**Status:** decided on 2026-12-22 by the owner, in the design round of task T061.

## Context

The owner asked for blur early (2026-12-16: "we will need some realtime blurring."). The component library had two "frost" colors, a tint at 80% over a blur with no change of saturation. Laid over colorful content they read as gray: 20% of the backdrop came through, unsaturated.

Task T061 measured what blur costs and put candidates in front of the owner, first as a question with three candidates, then, at the owner's request ("Show me the options in a preview."), as a design round: a canvas entry with a switch between looks, on single surfaces and on a desktop of windows ("This is not enough to decide. I need the windows example too.").

## Options considered

Nine looks, each with its tint, blur and saturation adjustable in the round:

- Today's frost.
- A: a gray tint at 81%, 24 pt blur, saturation 1.8.
- B: today's white tint with A's blur and saturation.
- C: more see-through, a 60% tint, 30 pt blur, saturation 1.8.
- D: lighter.
- E: the backdrop's own color.
- F: a tint of the accent.
- G: a white wash with a vivid backdrop (80% tint, 30 pt blur, saturation 2.4).
- H: lighter and opaque, with no blur.

For dark, where G's tint (#161616) sat close to the content area's gray (#121212): lighten the tint, darken the content area, or both.

For the darker content area: a color of its own for the window's content area, or a darker base surface color for every surface that uses it (cards, panels, the solid forms of popups).

## Decision and reasons

The owner chose G: "G is probably best, but in dark mode the base color is just a little too dark and can blend with the content background."

On dark, the owner first asked for a lighter tint, then: "What color is the content panel background? Could we actually keep the previous G tint but darken the content panel?", and after trying both in the round settled on a little of each: "Ok. For dark let's go with: G, #1e1e1e for dark tone, and #040404 for content."

The header of a conversation in Messages, drawn to match the content color, follows it: "And yes, message header should follow."

Asked whether light stays G as shown, whether menus, the toolbar, the sidebar, the menu bar and the dock all take G too, and whether the header follows: "Yes to everything."

The reasons are the owner's eye on the running preview; no other reason was given. The choice of one material for every such surface, instead of one per kind of surface, was put as a question by the round and answered yes.

The darker content area is a color of its own, used by the window's content area only. That is the coordinator's reading of what the round showed and the owner approved: the preview darkened the content area and nothing else, and the round said so before the owner answered. The base surface color (#121212 in dark) is unchanged; making it darker everywhere would be a separate decision.

## Refinement, 2026-12-27: the color and opacity picked again (task T1604)

The first values, white at 80% and #1e1e1e at 76%, were chosen on a preview that did not show what the desktop shows: it painted each window's own shadow under the material, a gray veil that was strongest over a front window's sidebar (task T490). The owner asked for the preview to show the desktop exactly, and for the color and opacity to be chosen again with that repaired: "the canvas needs to show exactly what the desktop will show BUT that means we need to re-do a round of picking the material color/opacity, since the design will change. Present choices to me."

Four were shown side by side, over six wallpapers, in light and dark: the values of that day; what the owner had seen through the veil, worked out as a plain material (#e7e7e7 at 88%, #191919 at 93%); one in between; and the old colors made more solid (88%). The owner chose the one in between, for light and for dark: "Let's go with the in-between option." No other reason was given.

What it changes: in light, a sidebar stands apart from the white panel on bright and gray wallpapers. In dark, over a white window, second-level gray text goes from a contrast of 3.8:1 to 4.8:1. The blur, the saturation and the wallpaper's tint (D238) are unchanged, and so is the opaque dark tone, which comes out at #181818 with both. Menus and the dock take the new values too; they never had the veil, so they are more solid than before.

## What it costs

- Drawing. On the CPU renderer, in the round's desktop of windows with one window dragged, a frame took 20 to 24 ms with G against 11 to 12 ms opaque (a container on a development machine, scale 1). The cost on a GPU was not measured when this was decided; it is measured before the change lands. What a machine without a GPU shows instead is open (Q96).
- The two frost colors are removed and every use moves to the material. Most pictures of the library with a menu, a bar or a sidebar change.
- One material means no surface can be told from another by its material alone; they are told apart by position, shadow and border.
- In dark, the content area is nearly black, so surfaces raised on it (cards, table headers) stand out more than before. They are looked at on the new color before the change lands.

## What it does not decide

- A real window's chrome showing the wallpaper and the windows behind it. Inside a window the material blurs what that window draws; what is behind the window belongs to the compositor, which does not blur behind windows yet (task T530, Q96). Until it does, a window's own chrome draws the material's opaque form.
- Whether the base surface color changes in dark.

## Links

- Task T061 (the round, its thread and its measurements); task T530 (blur behind a window).
- `kit/design/theme.css` and `kit/design/tokens.md` hold the values once the change lands.
