// The standard border on app icons, for the owner to choose (T2392): every kind of icon at the sizes
// places draw them, on a window and on the dock's material, in light and dark. The other makers'
// icons are made up and drawn in code, and ours are the approved set.
import type { FC } from "react";
import { entry, knob, useKnobs } from "@rouge-kit/canvas";
import { Column, Preview, Row } from "@rouge-kit/components";
import { Fakes, type DecodedPixels } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { approvedIconFakes, approvedIconFile } from "../../../packages/components/canvas/approvedIcons.ts";
import { onBackdrop } from "../materials/legibility.ts";
import { MATERIAL_RECIPE } from "../materials/material.ts";
import { sample, WALLPAPERS, type WallpaperId } from "../materials/wallpaper-tint.ts";
import { WallpaperField } from "../materials/wallpaperField.tsx";
import { BorderedAppIcon } from "./borderedAppIcon.tsx";

//
// Types.
//

type Color = readonly [number, number, number];

interface Shown {
  readonly name: string;
  /** Put on the plain tile, as its picture is not a full square. */
  readonly isOnPlainTile: boolean;
}

//
// Pictures.
//

const SIDE = 256;

/** How much of a pixel is inside a shape, from its distance outside it in parts of the side. */
const cover = (outside: number) => Math.min(Math.max(0.5 - outside * SIDE, 0), 1);

const disc = (x: number, y: number, radius: number) => Math.hypot(x, y) - radius;

const box = (x: number, y: number, w: number, h: number, radius: number) =>
  Math.hypot(Math.max(Math.abs(x) - w + radius, 0), Math.max(Math.abs(y) - h + radius, 0)) + Math.min(Math.max(Math.abs(x) - w + radius, Math.abs(y) - h + radius), 0) - radius;

/** Shapes painted in their order over `ground`, or over nothing. `x` and `y` go from -0.5 to 0.5. */
function drawn(ground: ((x: number, y: number) => Color) | undefined, shapes: readonly (readonly [(x: number, y: number) => number, Color])[]): DecodedPixels {
  const rgba = new Uint8Array(SIDE * SIDE * 4);
  for (let pixel = 0; pixel < SIDE * SIDE; pixel++) {
    const x = (pixel % SIDE + 0.5) / SIDE - 0.5;
    const y = (Math.floor(pixel / SIDE) + 0.5) / SIDE - 0.5;
    let color: Color = ground ? ground(x, y) : [0, 0, 0];
    let alpha = ground ? 1 : 0;
    for (const [outside, paint] of shapes) {
      const over = cover(outside(x, y));
      const sum = over + alpha * (1 - over);
      color = sum === 0 ? color : [0, 1, 2].map(i => (paint[i]! * over + color[i]! * alpha * (1 - over)) / sum) as unknown as Color;
      alpha = sum;
    }
    rgba.set([...color, alpha * 255], pixel * 4);
  }
  return { width: SIDE, height: SIDE, rgba };
}

/** Other makers' icons, in the shapes they come in. */
const MADE: Record<string, DecodedPixels> = {
  round: drawn(undefined, [[(x, y) => disc(x, y, 0.47), [40, 150, 120]], [(x, y) => disc(x, y, 0.17), [248, 250, 244]]]),
  drawing: drawn(undefined, [
    [(x, y) => box(x, y - 0.24, 0.035, 0.24, 0.02), [122, 88, 52]],
    [(x, y) => Math.max(disc(x - 0.2, y + 0.24, 0.44), disc(x + 0.2, y - 0.14, 0.44)), [62, 160, 70]],
  ]),
  corners: drawn(undefined, [[(x, y) => box(x, y, 0.4, 0.4, 0.04), [188, 80, 158]], [(x, y) => box(x, y, 0.22, 0.09, 0.02), [255, 255, 255]]]),
  wide: drawn(undefined, [
    [(x, y) => box(x, y, 0.49, 0.24, 0.05), [230, 139, 30]],
    [(x, y) => disc(x + 0.28, y, 0.1), [255, 255, 255]],
    [(x, y) => box(x - 0.14, y, 0.22, 0.055, 0.03), [255, 255, 255]],
  ]),
  darkDisc: drawn(undefined, [[(x, y) => disc(x, y, 0.47), [30, 32, 36]], [(x, y) => disc(x, y, 0.13), [112, 120, 138]]]),
  whiteDisc: drawn(undefined, [[(x, y) => disc(x, y, 0.47), [252, 252, 252]], [(x, y) => disc(x, y, 0.15), [80, 138, 230]]]),
  darkSquare: drawn(() => [22, 23, 26], [[(x, y) => disc(x, y, 0.2), [120, 130, 150]]]),
  lightSquare: drawn(() => [255, 255, 255], [[(x, y) => box(x, y, 0.24, 0.24, 0.06), [236, 108, 80]], [(x, y) => disc(x, y, 0.09), [255, 255, 255]]]),
  busySquare: drawn((x, y) => [90 + x * 60, 60 + y * 40, 170], [
    [(x, y) => Math.abs(Math.max(Math.abs(x), Math.abs(y)) - 0.445) - 0.015, [255, 236, 170]],
    [(x, y) => disc(Math.abs(x) - 0.39, Math.abs(y) - 0.39, 0.05), [255, 236, 170]],
    [(x, y) => disc(x, y, 0.18), [255, 236, 170]],
  ]),
};

//
// Constants.
//

const PLAIN: readonly Shown[] = ["round", "drawing", "corners", "wide", "darkDisc", "whiteDisc"].map(name => ({ name, isOnPlainTile: true }));
const SQUARES: readonly Shown[] = ["darkSquare", "lightSquare", "busySquare"].map(name => ({ name, isOnPlainTile: false }));
const OURS: readonly Shown[] = ["Files", "Settings", "Calendar", "Browser"].map(name => ({ name, isOnPlainTile: false }));

const ALL = [...PLAIN, ...SQUARES, ...OURS];
const only = (...names: readonly string[]) => names.map(name => ALL.find(shown => shown.name === name)!);

const IN_DOCK = only("round", "drawing", "darkDisc", "whiteDisc", "darkSquare", "lightSquare", "Files", "Calendar");
const IN_STORE = [only("round", "drawing", "corners", "wide", "darkDisc", "whiteDisc", "darkSquare"), only("lightSquare", "busySquare", "Files", "Settings", "Calendar", "Browser")];
const LARGE = only("drawing", "lightSquare", "Calendar");

const DOCK_SIDE = 484, DOCK_HEIGHT = 72;

const STRENGTHS = { "None, as today": "none", "Hairline (recommended)": "standard", "Stronger": "strong" } as const;

const EVERY = "Every icon (recommended)", PLAIN_ONLY = "Only on a plain tile";

//
// Props.
//

interface Choice {
  readonly strength: "none" | "standard" | "strong";
  readonly isOnEvery: boolean;
}

interface IconsProps extends Choice {
  readonly shown: readonly Shown[];
  readonly size: number;
}

interface DockStripProps extends Choice {
  readonly wallpaper: WallpaperId;
  readonly isDark: boolean;
}

interface AppearanceColumnProps extends Choice {
  readonly isDark: boolean;
}

//
// Style.
//

const Appearances = tiwi(Row)`
  items-start
  gap-3
`;

const Sheet = tiwi(Column)`
  gap-2
  p-3
  rounded-xl
  corner-continuous
  bg-surface-1
`;

const Label = tiwi.text`
  text-xs
  text-secondary
`;

const Group = tiwi(Row)`
  items-center
  gap-1
`;

const Groups = tiwi(Row)`
  items-center
  gap-3
`;

const Strip = tiwi.view`
  relative
  overflow-hidden
  rounded-lg
  corner-continuous
`;

const Dock = tiwi.view`
  absolute
  flex
  flex-row
  items-center
  justify-center
  gap-1
  rounded-2xl
  corner-continuous
`;

//
// Component.
//

const Icons: FC<IconsProps> = props => {
  const { shown, size, strength, isOnEvery } = props;

  return (
    <Group>
      {shown.map(({ name, isOnPlainTile }) => (
        <BorderedAppIcon
          key={name}
          icon={name in MADE ? { folder: "made", file: name, stamp: "1" } : approvedIconFile(name as "Files")}
          size={size}
          strength={isOnEvery || isOnPlainTile ? strength : "none"}
        />
      ))}
    </Group>
  );
};

const DockStrip: FC<DockStripProps> = props => {
  const { wallpaper, isDark, strength, isOnEvery } = props;
  const under = sample(WALLPAPERS[wallpaper], [DOCK_SIDE, DOCK_HEIGHT], [0, 0, DOCK_SIDE, DOCK_HEIGHT]);

  return (
    <Strip role="none" style={{ w: DOCK_SIDE, h: DOCK_HEIGHT }}>
      <WallpaperField wallpaper={WALLPAPERS[wallpaper]} w={DOCK_SIDE} h={DOCK_HEIGHT} />
      <Dock role="none" style={{ abs: [16, 6], w: DOCK_SIDE - 32, h: DOCK_HEIGHT - 12, fill: onBackdrop(MATERIAL_RECIPE, under, isDark) }}>
        <Icons shown={IN_DOCK} size={48} strength={strength} isOnEvery={isOnEvery} />
      </Dock>
    </Strip>
  );
};

const AppearanceColumn: FC<AppearanceColumnProps> = props => {
  const { isDark, strength, isOnEvery } = props;

  return (
    <Sheet appearance={isDark ? "dark" : "light"}>
      <Label>In a list, 16 and 20</Label>
      {[16, 20].map(size => (
        <Groups key={size}>
          {[PLAIN, SQUARES, OURS].map((shown, i) => <Icons key={i} shown={shown} size={size} strength={strength} isOnEvery={isOnEvery} />)}
        </Groups>
      ))}
      <Label>32</Label>
      <Groups>{[PLAIN, SQUARES, OURS].map((shown, i) => <Icons key={i} shown={shown} size={32} strength={strength} isOnEvery={isOnEvery} />)}</Groups>
      <Label>The dock, 48, over a light and a dark wallpaper</Label>
      <DockStrip wallpaper="bright" isDark={isDark} strength={strength} isOnEvery={isOnEvery} />
      <DockStrip wallpaper="night" isDark={isDark} strength={strength} isOnEvery={isOnEvery} />
      <Label>A store, 64 and 128</Label>
      {IN_STORE.map((shown, i) => <Icons key={i} shown={shown} size={64} strength={strength} isOnEvery={isOnEvery} />)}
      <Icons shown={LARGE} size={128} strength={strength} isOnEvery={isOnEvery} />
    </Sheet>
  );
};

const Border: FC = () => {
  const knobs = useKnobs({
    Border: knob("Hairline (recommended)", Object.keys(STRENGTHS)),
    On: knob(EVERY, [EVERY, PLAIN_ONLY]),
  });
  const strength = STRENGTHS[knobs.Border as keyof typeof STRENGTHS];
  const isOnEvery = knobs.On === EVERY;

  return (
    <Fakes fakes={approvedIconFakes(MADE)}>
      <Appearances>
        <AppearanceColumn isDark={false} strength={strength} isOnEvery={isOnEvery} />
        <AppearanceColumn isDark strength={strength} isOnEvery={isOnEvery} />
      </Appearances>
    </Fakes>
  );
};

//
// Entries.
//

export const AppIconBorder = entry("App icons: the standard border", () => <Preview><Border /></Preview>, { group: "Prototypes/App icons", size: "content", padding: 8 });
