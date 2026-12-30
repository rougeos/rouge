# @rouge-kit/icons

The icon set of the app framework (D68): every icon of [Lucide](https://lucide.dev) at a pinned version, with filled twins we draw ourselves and our own drawings where Lucide's fall short. One export per icon, so an app pays only for the icons it imports.

```tsx
import { folder, chevronDown, wifiLow } from "@rouge-kit/icons";
import { Icon } from "@rouge-kit/components";

<Icon icon={folder} isFilled />      // the filled twin: folder has one
<Icon icon={chevronDown} />
<Icon icon={chevronDown} isFilled /> // a type error: chevronDown has no filled twin
<Icon icon={wifiLow} />              // only filled: drawn so by itself, its unlit bars faint
```

## What an icon is

Path data on a 24 unit grid, in SVG path syntax: `o`, the outline, stroked with round caps and joins at the width the containing control chooses; and `f`, when the icon has one, the filled twin, filled with non-zero winding and drawn without a stroke. An icon with a filled twin has the type `FilledIcon`, so asking for a missing twin fails when the code is type-checked; nothing falls back silently to the outline.

Some drawings are only filled: their `o` is empty, and `f` is drawn whether a filled icon is asked for or not, wherever an icon goes (`Icon`, a list's row, a menu). `faint`, when an icon has it, is filled under the rest in the same color at 30% of its strength: the parts that are not lit, such as a weak signal's missing bars.

## Where each drawing comes from

`manifest.json` lists every icon with the source of its outline and of its filled twin. The sources, in order of precedence for a name:

| Source | Where | What |
|---|---|---|
| Our overrides | `kit/design/icons/overrides/<name>.svg`, `<name>.filled.svg` | Our own drawings, replacing Lucide's icon of the same name. Today: `plus` and `x` (longer strokes), `message-circle` (the bubble raised to the grid's centre, outline and filled), `share` (our own drawing, outline and filled: a box with an arrow rising out of it, the box on the folder's lines and the arrow free above, see `lucide-filled/README.md`; its twin is constructed in `lucide-filled/twins.mjs`, `own`), `folder` and `folder-plus` (after the reference app's taller folder: Lucide's with the body one unit taller, the plus centered in it, outline and filled, also constructed in `own`). |
| Our solid drawings | `kit/design/icons/overrides/<name>.solid.svg`, built from `kit/design/icons/solid/` | Our own drawings that are only filled, replacing Lucide's icon of the same name, outline included. An element with an `opacity` is a faint part. Today: `wifi`, with its weaker signals `wifi-high`, `wifi-low` and `wifi-zero` and its `wifi-off` (T676). Change the construction, `solid/wifi.mjs`, and run it; not its output. |
| Our filled twins | `kit/design/icons/lucide-filled/svg/`, built from `twins.mjs` | Filled forms of Lucide's shapes, constructed from Lucide's own geometry (96 today: the 36 of the first trial, then every shape among the icons the reference app uses, then skip-back for the now-playing panel, T313, and the speaker with one wave and the crossed one, T619, and the speaker alone, T2762; copy, share and calendar are the redraws of 2026-12-16 for small sizes, see the folder's README; the twin of Lucide's share is no longer shipped, our `share` override replaces it). Improve a twin by changing its construction in `twins.mjs`, not its output. |
| Lucide | `lucide-static`, at the version pinned in `scripts/generate.mjs` | Every other outline. |

The speaker for a volume is chosen by `volumeLevel(level, isMuted)` among `volumeX`, `volume1` and `volume2`, as the desktop's overlay does.

One drawing is made to a value and is a function: `batteryLevel(level, isCharging)`, the battery filled to its level, with a bolt when charging (`src/batteryLevel.ts`, written by hand; T619). It is only filled, as our solid drawings are, and it is not in the manifest. Its third argument is the stroke of the icons beside it, 1.75 when left out.

The SVG files and the manifest are the source of truth; `src/index.ts` is derived from them and is not edited by hand. Other generators (the Rust interface's, later) read the same files.

## Names

Names are Lucide's (`chevron-down`), exported in camel case (`chevronDown`; a name starting with a digit gets a leading `i`, a reserved word a trailing `Icon`: `deleteIcon`). Names are stable: an override keeps the name of the icon it replaces, and Lucide's older names, which it keeps as aliases, are exported too and point at the same icon. Moving to a new Lucide version is a deliberate change: update the pin, run the generator, and check the twins against the new outlines.

## Generating

```sh
tools/yarn install             # brings lucide-static at the pinned version
tools/yarn workspace @rouge-kit/icons run generate
```

The generator stops with a list of problems rather than writing a partial set: an outline it cannot read, a twin named in `twins.mjs` whose output is missing, two names with the same export.

## Licence

Lucide's drawings, and the twins and overrides derived from them, are under Lucide's ISC licence, in `LICENSE-lucide` and at the top of `src/index.ts`. The rest of the package is under the framework's licence.
