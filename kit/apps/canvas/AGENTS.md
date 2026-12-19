# The canvas, for agents: look, measure, adjust

The canvas has a control API for agents: a headless canvas that stays up with hot reload, and
`kit-canvas` commands that take pictures of any part of an entry, measure it as numbers, and try
changes without editing files. Pictures come from our renderer, never from a screen. Protocol and
field names: [docs/canvas-control.md](../../docs/canvas-control.md).

Run from `kit/` (`kit-canvas` is `node packages/canvas/node/cli.mjs`). Every command waits for
your saved files to be applied and the frame to settle before it answers: no sleeps. If a saved
file does not compile, the command fails with the compiler's message. Add `--json` for the full
answer.

## Start

```sh
kit-canvas start            # a headless canvas on kit/ (Linux; about a second); kit-canvas stop
kit-canvas entries          # what there is
kit-canvas health           # every entry file loaded? (exit 1 and the failures if not)
kit-canvas open Button      # by title, Group/Title or id
```

The owner's open canvas (`kit-canvas dev`) answers the same commands with `--live`. Without it,
you can look at it and measure it, but nothing that changes what it shows is allowed. Do not use
`--live` unless the owner asked you to.

## The loop

1. **Look**: `kit-canvas shot "cell=Primary/Rest" --scale 2 --magnify 8 --overlay bounds,center,baseline`
   prints the PNG path; read the picture.
2. **Measure**: `kit-canvas measure "cell=Primary/Rest >> role=button" --scale 2`.
3. **Try**: `kit-canvas try "<target>" px-2.5`, measure again; `kit-canvas reset`.
4. **Find the line**: `kit-canvas source "<target>"` gives the file and line, and the Tiwi
   component's declaration.
5. **Edit and look again**: save the file, run the same `shot` or `measure`. Save to picture is
   about 50 to 150 ms for a class change.

## Commands

| Command | Example |
| --- | --- |
| Stage | `kit-canvas stage dark --scale 2 --size 320x200 --background checker` (`--zoom 1.5`: the canvas's zoom, 0.25 to 8; `--lines macos`: all text on macOS's line heights, `ours` again by default) |
| Knobs | `kit-canvas knobs label="Save as…" disabled=true` (an entry's `useKnobs`) |
| Force a state | `kit-canvas state "cell=Plain/Rest >> role=button" press focus` (`hover`, `open`, `checked`, `selected`, `highlighted`, `invalid`, `disabled`; `-press` or `none` to release). A forced press paints the pressed colours and the control stays put; a forced focus draws the focus ring without moving focus. These are the states a component's `forceState` sets inside `<Preview>`: one mechanism, two ways in. |
| Motion | `kit-canvas drawn "#panel"` (what is drawn now: bounds, layout target, opacity, scale); `kit-canvas drawn "#panel" --for 600 --during "knobs open=true"` samples it while the entry's own code makes a change |
| Picture | `kit-canvas shot "#save" --pad 8 --appearance both --magnify 6 --overlay bounds,padding,center,baseline,ink,rulers` |
| Find | `kit-canvas find "role=button name=Save"` (all matches, with bounds) |
| Measure | `kit-canvas measure "text=\"New task\"" --scale 2` |
| Two elements | `kit-canvas relate "#title" "#subtitle"` (gaps, edges, centres, baselines) |
| Colour | `kit-canvas sample 40,12 --against "#ffffff"`; `kit-canvas contrast "#label"` |
| Compare | `kit-canvas baseline btn "cell=Primary/Rest"`, later `kit-canvas diff "cell=Primary/Rest" --baseline btn` |
| Contact sheet | `kit-canvas sheet` (every variants cell, light and dark) or `kit-canvas sheet "role=button"` |
| Try a style | `kit-canvas try "#card" p-5 rounded-2xl` (`--replace` drops the element's own classes); `kit-canvas overrides`; `kit-canvas reset` |
| Source | `kit-canvas source "#card"` |
| Tree | `kit-canvas tree`, `kit-canvas node "#card"` |

Targets: `stage`, `entry`, `#id`, `role=`, `name=`, `text=`, `kind=`, `cell=Row/Column`,
`src=file.tsx:12`, `rect=x,y,w,h` (stage points); `A >> B` for B inside A; `nth=1` for the second
match. Pictures go to `kit/tests/results/canvas-control/` unless `--out` says where.

From a test: `import { canvas } from "@rouge-kit/canvas/control"` gives the same calls
(`await c.measure(target)`), see the protocol document.

## What the numbers mean, and what to hold

Work at `--scale 2` (a Retina screen) and check scale 1 too. Points are stage points; device
pixels (px) are points × scale.

- **Optical centring**: `ink.offCenter` is the ink's box centre minus the element's centre, in px.
  Hold |x| and |y| within **0.25 px** at scale 2 for labels in buttons, icons in their boxes,
  text in fields. For text, the ink box runs from ascenders to descenders; when a label has no
  descenders, also compare `capTop` and `baseline` against the box.
- **Hairlines**: a 1-point border is 2 px at scale 2. A hairline must be exactly **one device
  pixel**: check it in a magnified shot and in `style.borderWidth`.
- **Pixel grid**: `bounds.onPixelGrid` (and the baselines' `baselineOnPixelGrid`) tell whether an
  edge lies on a device pixel boundary. Edges of filled shapes, borders and baselines should;
  a fractional width (text-sized buttons) leaves the far edge soft.
- **Spacing**: `relate` gives gaps in points and px; equal gaps should be equal to the pixel.
- **Contrast**: `contrast` is the WCAG ratio of the ink against its background: 4.5 for body
  text, 3 for large text and for controls' boundaries.
- **Corners**: `style.radius` and `style.cornerCurve`; look at the curve in a magnified shot.

- **Motion**: changes made by the entry's code (a knob) animate as in the app; what the control
  API changes (the stage, overrides, forced states) lands at once. With `drawn --for`, check
  that what should land at once has no sample between the start and the end, and that a pressed
  control's bounds and scale never change.

Overrides are for trying: they are cleared on the next hot update and by `reset`, and never
touch files. Write the winner into the source.
