# The accent a person chooses

The desktop has one accent, and a person may choose another (T1530). Every color that comes from it is made
by one rule, in the core (`crates/core/src/accent.rs`). This page has the rule and its numbers.

Which accents are offered is not settled: that is a choice for the owner, in the design of Settings. Until one is
chosen, everything has our own yellow.

## What an app does

Nothing. The classes of the accent (`bg-accent`, `text-accent-ink`, `ring-focus-ring`, `caret-accent` and the others
of the table below) follow the person's choice, while the app runs and from its first frame.

- A picture that an app draws in code asks `useAccent()`.
- An app whose own theme sets `--color-accent` keeps its own.
- A yellow written by hand beside the accent does not follow. Name the token.

## The rule

It works in OKLCH, where a step of lightness looks alike in every hue. For our own accent it gives the theme's own
values, to the bit, and a test holds it to that.

| Color | Token | Made so |
| --- | --- | --- |
| The accent, light | `accent` | What was chosen, its lightness held between 0.45 and 0.80 (our yellow is at 0.80): a lighter one is lost on white |
| The accent, dark | `accent` | The one of light, its lightness held between 0.56 and 0.682. One that comes down loses 0.93 of its chroma for each step of lightness, and a hue between 45 and 110 degrees turns 97.3 degrees toward red for each, since a yellow that is only darkened goes green. Both as between our own two yellows |
| Pressed | `accent-active` | 70% of the accent's lightness and chroma: 30% black, mixed in Oklab |
| Words and icons on it | `accent-ink` | White where that reaches 4.5:1, else `#1a1a1a`, else black. One of the three always does |
| Words on a fill of that ink | `on-accent-ink` | `#1a1a1a` on white, else white |
| A mark on it: the check, the radio's dot | `on-accent` | White, down to 1.9:1 (white on our yellow is at 1.91). On a lighter accent, the ink |
| A selected row, in the tint look | `accent-tint` | The accent at 25% in light and 30% in dark, thinned by steps of a twentieth until a row's second words reach 4.5:1 on it, over the chrome |
| The ring around what has the keyboard | `focus-ring` | The accent at 50% |
| Selected text | `selection` | The accent at 35% |
| The caret | `--caret-ink` | The accent |
| A window's minimize and zoom | `window-minimize`, `window-zoom` | Close is the accent. These two are 0.06 and 0.115 lower in lightness, with 2% and 4% less chroma, their hue turned 13 degrees a step toward red for a warm accent (a hue under 120 or over 330) and 8 degrees a step toward violet for another: deeper, with no black added, which makes a yellow brown. A gray only darkens |
| A window control's light and edges | `window-close-top`, `-bottom`, `-rim`, `-line`, and so for the other two | Its face with HSL's lightness moved by +0.055 (top), -0.035 (bottom), -0.14 (the rim inside the top edge) and +0.3 (the line under the rim). In dark the rim is white and there is no line |

A class that asks for less of a color (`bg-accent/20`) has that share of the chosen one.

## How it reads

The worst of six accents around the circle (`#f0b100`, `#00c950`, `#00bba7`, `#2b7fff`, `#8e51ff`, `#fb2c36`), in light
and in dark:

| | Contrast |
| --- | --- |
| Words on the accent | 4.6:1 |
| Text on selected text | 8.1:1 |
| A row's second words on the tint | 4.5:1 (red in light, which the rule thins) |
| A white mark on the accent | 1.9:1, our yellow; every other at least 2.2:1 |
| The focus ring on its ground | 1.3:1, our yellow in light; the others up to 2.6:1 |

Over 5,832 colors, a grid of the whole cube, words on the accent never go under 4.5:1. `crates/core/tests/accent.rs`
holds the six and the grid.

The last two rows are under the 3:1 usually asked of a mark. That the marks are white and the ring this light are the
owner's choices for the yellow ([tokens.md](tokens.md)), kept here for every accent.

`#8e51ff` takes black words, since white is at 4.4:1 on it. A purple a little deeper would take white.

## Where the choice comes from

The desktop's settings portal, `org.freedesktop.appearance` `accent-color`, in the same answer as light and dark. So other
makers' apps are told the same accent, and a sandboxed app has it too.

A portal that is late or silent, or one that gives no accent, leaves ours. Nothing waits for it.

On macOS our apps keep our yellow: the accent of that system is not taken.

## What does not follow

- The cursor theme's files for other makers' apps (`cursors/`), which are built into the image. The pointer that the
  desktop's painter draws does follow.
- The defaults: `ACCENT` in the portal (`desktop/portal/src/appearance.rs`), `DEFAULT_ACCENT` in
  `cursors/ours/draw.mjs`. They are what there is before a choice.
- The web site.
