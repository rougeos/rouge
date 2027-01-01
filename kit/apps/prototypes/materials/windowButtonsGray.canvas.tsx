// Window buttons: the top edge in light (T2306). The owner on the see-through grays: "I like A and B."
// Then: "On light mode, the grey blends too much into the background at the top. We need a stronger
// border or stronger top highlight. For the colorful pills, the top highlights is very visible in dark
// mode (good!) but not at all in light mode." So: A and B, and Rich, each with today's edge beside two
// others. Only light changes; dark is today's. Drawn here only: the frames are the library's, with
// these buttons put in the header's place, Peek's panel is a copy of the one on its branch (T650), and
// nothing in the library changes.
import { useState, type FC, type ReactNode } from "react";
import { entry } from "@rouge-kit/canvas";
import { minus, plus, x } from "@rouge-kit/icons";
import {
  Column, Icon, Pressable, Row, SegmentedControl, Toolbar, ToolbarSpace, ToolbarTitle, WindowChromeContext, WindowContent,
  WindowFrame, WindowTitle,
} from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { MATERIAL } from "./material.ts";
import { WALLPAPERS, type WallpaperId } from "./wallpaper-tint.ts";
import { WallpaperField } from "./wallpaperField.tsx";

//
// Types.
//

type Strength = "faint" | "middle";
type Edge = "today" | "rim" | "shine";
type Kind = "close" | "minimize" | "zoom";
type State = "rest" | "signs" | "pressed";
type Ground = "plain" | "material" | "sidebar" | "peek";

//
// Constants.
//

const KINDS: readonly Kind[] = ["close", "minimize", "zoom"];
const GLYPHS = { close: x, minimize: minus, zoom: plus } as const;

const STRENGTHS: readonly { readonly strength: Strength; readonly short: string }[] = [
  { strength: "middle", short: "B" },
  { strength: "faint", short: "A" },
];

const EDGES: readonly { readonly edge: Edge; readonly name: string }[] = [
  { edge: "today", name: "Today's top edge" },
  { edge: "rim", name: "1 · Darker rim at the top (my pick)" },
  { edge: "shine", name: "2 · Stronger highlight" },
];

// The default yellow first, then the five others the accent's rule is held to (kit/design/accent.md).
const ACCENTS: readonly Accent[] = [
  { name: "Yellow", l: "#f0b100", d: "#d08700" },
  { name: "Green", l: "#00c950", d: "#00a63e" },
  { name: "Teal", l: "#00bba7", d: "#009689" },
  { name: "Blue", l: "#2b7fff", d: "#155dfc" },
  { name: "Purple", l: "#8e51ff", d: "#7f22fe" },
  { name: "Red", l: "#fb2c36", d: "#e7000b" },
];

const GROUNDS: readonly { readonly ground: Ground; readonly name: string }[] = [
  { ground: "plain", name: "Opaque title bar" },
  { ground: "material", name: "Window material" },
  { ground: "sidebar", name: "Material, darker sidebar row" },
  { ground: "peek", name: "Peek's material" },
];

const WALLS: { value: WallpaperId; label: string }[] = [
  { value: "vivid", label: "Colorful" },
  { value: "bright", label: "Light" },
  { value: "night", label: "Dark" },
];

const SCENE = { w: 912, h: 200 };

//
// Props.
//

interface Accent {
  readonly name: string;
  readonly l: string;
  readonly d: string;
}

interface DiscProps {
  readonly edge: Edge;
  readonly accent: Accent;
  readonly strength: Strength;
  readonly kind: Kind;
  readonly isGray: boolean;
  readonly hasSign: boolean;
  readonly isHeld?: boolean;
}

interface ButtonProps {
  readonly edge: Edge;
  readonly strength: Strength;
  readonly kind: Kind;
  readonly isGray: boolean;
  readonly hasSign: boolean;
  readonly isRefused?: boolean;
}

interface LightsProps {
  readonly edge: Edge;
  readonly strength: Strength;
  readonly isActive: boolean;
  readonly isMinimizeRefused?: boolean;
}

interface WindowSampleProps {
  readonly edge: Edge;
  readonly strength: Strength;
  readonly title: string;
  readonly isActive: boolean;
  readonly hasMaterial: boolean;
}

interface PeekProps {
  readonly edge: Edge;
  readonly strength: Strength;
}

interface CaseProps {
  readonly caption: string;
  readonly children: ReactNode;
}

interface SceneProps {
  readonly edge: Edge;
  readonly strength: Strength;
  readonly wallpaper: WallpaperId;
}

interface StripProps {
  readonly accent: Accent;
  readonly isGray: boolean;
  readonly edge: Edge;
  readonly strength: Strength;
  readonly state: State;
}

interface TileProps {
  readonly ground: Ground;
  readonly wallpaper: WallpaperId;
  readonly w: number;
  readonly h: number;
  readonly children: ReactNode;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-6
  p-4
  w-[968px]
  text-primary
`;

const Heading = tiwi.text`
  text-sm
  font-semibold
`;

const Name = tiwi.text`
  text-xs
  font-medium
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

const Across = tiwi(Row)`
  items-center
`;

const Block = tiwi(Column)`
  gap-2
`;

const Scene = tiwi.view`
  relative
  w-[912px]
  h-[200px]
  rounded-xl
  corner-continuous
  overflow-hidden
`;

const Over = tiwi(Row)`
  absolute
  inset-0
  p-3
  gap-3
  items-end
`;

const Case = tiwi(Column)`
  gap-1.5
  items-center
`;

// A wallpaper can be any color, so its captions stand on their own material.
const Chip = tiwi.view`
  px-1.5
  rounded-md
  bg-material
  backdrop-material
`;

const Lead = tiwi(Row)`
  ms-2
  items-center
  h-full
  flex-1
  min-w-0
  gap-2
`;

const Lights = tiwi.view`
  flex
  flex-row
  items-center
  shrink-0
  -mx-1
`;

const Split = tiwi.view`
  flex
  flex-row
  h-full
`;

const Side = tiwi(Column)`
  w-16
  px-2
  gap-1
`;

const SideRow = tiwi.view`
  h-4
  rounded-md

  ${{
    on: "bg-fill-2",
  }}
`;

const Lines = tiwi(Column)`
  flex-1
  p-3
  gap-2
`;

const Line = tiwi.view`
  h-2
  rounded-full
  bg-fill-2
`;

const Panel = tiwi(Column)`
  w-[210px]
  h-[132px]
  rounded-window
  corner-continuous
  overflow-hidden
  bg-material
  backdrop-material
  text-primary
  ring-[0.5px]
  ring-line-2
  shadow-dialog
`;

const PanelBar = tiwi(Row)`
  h-[38px]
  shrink-0
  items-center
  ps-[13px]
  pe-3
  gap-3
`;

const PanelLight = tiwi(Row)`
  -mx-1
`;

const Photo = tiwi.view`
  flex-1
  mx-2
  mb-2
  rounded-window-card
  corner-continuous
  bg-linear-to-b
  from-[#7fb4e0]
  to-[#d9b98a]
  dark:from-[#1d3a5c]
  dark:to-[#5a4128]
`;

const Hit = tiwi.view`
  flex
  items-center
  justify-center
  size-5
`;

// The same square, taking a press.
const Target = tiwi(Pressable)`
  flex
  items-center
  justify-center
  size-5
`;

const Face = tiwi.view`
  items-center
  justify-center
  size-3
  rounded-full

  ${{
    drop: `
      shadow-[0_0.5px_1.5px_rgb(0_0_0/0.32)]
      dark:shadow-[0_0.5px_1.5px_rgb(0_0_0/0.55)]
    `,
    gray: {
      faint: "bg-fill-3",
      middle: "bg-fill-4",
    },
  }}
`;

// Lies over the disc: its light from above, its inner edges, and what a press adds. "Today" is the
// last sheet's; "rim" and "shine" change light only, and keep today's dark.
const Coat = tiwi.view`
  absolute
  inset-0
  rounded-full

  ${{
    coat: {
      glow: `
        bg-linear-to-b
        from-[rgb(255_255_255/0.3)]
        to-[rgb(0_0_0/0.04)]
        dark:from-[rgb(255_255_255/0.1)]
        dark:to-[rgb(0_0_0/0.08)]
      `,
      even: `
        bg-linear-to-b
        from-[rgb(0_0_0/0.14)]
        to-[rgb(255_255_255/0.2)]
        dark:from-[rgb(255_255_255/0.1)]
        dark:to-[rgb(0_0_0/0.08)]
      `,
      richToday: `
        shadow-[inset_0_0.5px_0_rgb(255_255_255/0.18),inset_0_-0.5px_0.5px_rgb(0_0_0/0.24),inset_0_0_0_0.5px_rgb(0_0_0/0.08)]
        dark:shadow-[inset_0_0.5px_0_rgb(255_255_255/0.24),inset_0_-0.5px_0.5px_rgb(0_0_0/0.3)]
      `,
      richRim: `
        shadow-[inset_0_1.5px_0_rgb(255_255_255/0.65),inset_0_0.75px_0_rgb(0_0_0/0.24),inset_0_-0.5px_0.5px_rgb(0_0_0/0.24),inset_0_0_0_0.5px_rgb(0_0_0/0.08)]
        dark:shadow-[inset_0_0.5px_0_rgb(255_255_255/0.24),inset_0_-0.5px_0.5px_rgb(0_0_0/0.3)]
      `,
      richShine: `
        shadow-[inset_0_1px_0_rgb(255_255_255/0.7),inset_0_2px_1px_rgb(255_255_255/0.25),inset_0_-0.5px_0.5px_rgb(0_0_0/0.24),inset_0_0_0_0.5px_rgb(0_0_0/0.08)]
        dark:shadow-[inset_0_0.5px_0_rgb(255_255_255/0.24),inset_0_-0.5px_0.5px_rgb(0_0_0/0.3)]
      `,
      grayToday: `
        shadow-[inset_0_0.5px_0_rgb(255_255_255/0.35),inset_0_-0.5px_0.5px_rgb(0_0_0/0.14)]
        dark:shadow-[inset_0_0.5px_0_rgb(255_255_255/0.2),inset_0_-0.5px_0.5px_rgb(0_0_0/0.2)]
      `,
      grayRim: `
        shadow-[inset_0_1.5px_0_rgb(255_255_255/0.85),inset_0_0.75px_0_rgb(0_0_0/0.28),inset_0_-0.5px_0.5px_rgb(0_0_0/0.14)]
        dark:shadow-[inset_0_0.5px_0_rgb(255_255_255/0.2),inset_0_-0.5px_0.5px_rgb(0_0_0/0.2)]
      `,
      grayShine: `
        shadow-[inset_0_1px_0_rgb(255_255_255),inset_0_1.5px_0.5px_rgb(255_255_255/0.4),inset_0_-0.5px_0.5px_rgb(0_0_0/0.14)]
        dark:shadow-[inset_0_0.5px_0_rgb(255_255_255/0.2),inset_0_-0.5px_0.5px_rgb(0_0_0/0.2)]
      `,
      held: "bg-fill-3",
      heldRich: `
        bg-black/16
        shadow-[inset_0_1px_1.5px_rgb(0_0_0/0.3)]
      `,
    },
  }}
`;

// The sign on an accent button, as today; on a gray one the text's color, see-through too.
const Ink = tiwi.view`
  ${{
    on: {
      accent: "text-black/55",
      gray: `
        text-black/65
        dark:text-white/80
      `,
    },
  }}
`;

const Tile = tiwi.view`
  relative
  overflow-hidden
  rounded-lg
  corner-continuous
`;

const Sheet = tiwi.view`
  absolute
  inset-1
  rounded-md
  corner-continuous
  items-center
  justify-center

  ${{
    ground: {
      plain: "bg-surface-2",
      material: `
        bg-material
        backdrop-material
      `,
      sidebar: `
        bg-material
        backdrop-material
      `,
      peek: `
        bg-material
        backdrop-material
      `,
    },
  }}
`;

// A selected sidebar row under the buttons: the darkest a see-through ground gets.
const Selected = tiwi.view`
  absolute
  inset-x-1
  inset-y-1.5
  rounded-md
  bg-fill-2
`;

const Group = tiwi.view`
  flex
  flex-row
  items-center
`;

// The space an enlarged strip takes.
const Room = tiwi.view`
  w-[196px]
  h-full
  items-center
  justify-center
`;

const Enlarge = tiwi.view`
  flex
  flex-row
  scale-[3.5]
`;

//
// Component.
//

function channels(hex: string) {
  return [1, 3, 5].map(i => parseInt(hex.slice(i, i + 2), 16) / 255) as [number, number, number];
}

function toHex(rgb: readonly number[]) {
  return "#" + rgb.map(v => Math.round(Math.min(1, Math.max(0, v)) * 255).toString(16).padStart(2, "0")).join("");
}

/** `hex` as Oklab's lightness, chroma and hue (in degrees), which follow what the eye sees. */
function toOklch(hex: string) {
  const [r, g, b] = channels(hex).map(v => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4)) as [number, number, number];
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
  const lightness = 0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s;
  const a = 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s;
  const bb = 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s;
  return { lightness, chroma: Math.hypot(a, bb), hue: (Math.atan2(bb, a) * 180) / Math.PI };
}

/** The color of an Oklab lightness, chroma and hue, with less chroma if a screen cannot show it. */
function fromOklch(lightness: number, chroma: number, hue: number): string {
  const a = chroma * Math.cos((hue * Math.PI) / 180);
  const b = chroma * Math.sin((hue * Math.PI) / 180);
  const l = (lightness + 0.3963377774 * a + 0.2158037573 * b) ** 3;
  const m = (lightness - 0.1055613458 * a - 0.0638541728 * b) ** 3;
  const s = (lightness - 0.0894841775 * a - 1.291485548 * b) ** 3;
  const linear = [
    4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
    -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
    -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s,
  ];
  if (chroma > 0.002 && linear.some(v => v < -0.001 || v > 1.001)) return fromOklch(lightness, chroma * 0.96, hue);
  return toHex(linear.map(v => (v <= 0.0031308 ? v * 12.92 : 1.055 * Math.max(0, v) ** (1 / 2.4) - 0.055)));
}

/** `hex` with its lightness moved by `by` (0 to 1), its hue and saturation kept. */
function lighten(hex: string, by: number) {
  const [r, g, b] = [1, 3, 5].map(i => parseInt(hex.slice(i, i + 2), 16) / 255) as [number, number, number];
  const light = (Math.max(r, g, b) + Math.min(r, g, b)) / 2;
  const chroma = Math.max(r, g, b) - Math.min(r, g, b);
  const saturation = chroma === 0 ? 0 : chroma / (1 - Math.abs(2 * light - 1));
  const next = Math.min(1, Math.max(0, light + by));
  const spread = saturation * (1 - Math.abs(2 * next - 1));
  // Each channel keeps its place between the lowest and the highest.
  return "#" + [r, g, b].map(v => {
    const place = chroma === 0 ? 0.5 : (v - Math.min(r, g, b)) / chroma;
    return Math.round((next + (place - 0.5) * spread) * 255).toString(16).padStart(2, "0");
  }).join("");
}

/** Rich (the owner's pick): deeper by turning the color, not by adding black. `index` 0 is close. */
function richShade(accent: string, index: number) {
  const { lightness, chroma, hue } = toOklch(accent);
  const turn = hue > -30 && hue < 120 ? -13 : 8;
  return fromOklch(lightness - [0, 0.06, 0.115][index]!, chroma * (1 - 0.02 * index), hue + turn * index);
}

const Disc: FC<DiscProps> = props => {
  const { edge, accent, strength, kind, isGray, hasSign, isHeld } = props;
  const index = KINDS.indexOf(kind);
  const face = { l: richShade(accent.l, index), d: richShade(accent.d, index) };
  // The highlight of "shine" stands on the button's own color, not on a lighter top.
  const top = { l: edge === "shine" ? face.l : lighten(face.l, 0.055), d: lighten(face.d, 0.055) };
  const bottom = { l: lighten(face.l, -0.035), d: lighten(face.d, -0.035) };
  const edgeCoat = isGray
    ? ({ today: "grayToday", rim: "grayRim", shine: "grayShine" } as const)[edge]
    : ({ today: "richToday", rim: "richRim", shine: "richShine" } as const)[edge];
  return (
    <Face $gray={isGray ? strength : undefined} $drop={!isHeld} style={{ fill: isGray ? undefined : face }}>
      {!isGray && !isHeld ? <Coat style={{ grad: { a: 180, s: [[0, top], [1, bottom]] } }} /> : undefined}
      {isGray && !isHeld ? <Coat $coat={edge === "shine" ? "even" : "glow"} /> : undefined}
      {!isHeld ? <Coat $coat={edgeCoat} /> : undefined}
      {isHeld ? <Coat $coat={isGray ? "held" : "heldRich"} /> : undefined}
      {hasSign ? (
        <Ink $on={isGray ? "gray" : "accent"}>
          <Icon icon={GLYPHS[kind]} size={8} stroke={3.5} />
        </Ink>
      ) : undefined}
    </Face>
  );
};

/** One live button: its own press. A refused one takes none and has no sign. */
const Button: FC<ButtonProps> = props => {
  const { edge, strength, kind, isGray, hasSign, isRefused } = props;
  const [isHeld, setIsHeld] = useState(false);
  return (
    <Target label={kind} isDisabled={isRefused} isFocusable={false}
      onTrack={e => setIsHeld(e.phase !== "up" && e.x >= 0 && e.y >= 0 && e.x <= e.w && e.y <= e.h)}>
      <Disc edge={edge} accent={ACCENTS[0]!} strength={strength} kind={kind} isGray={isGray || !!isRefused} hasSign={!isRefused && (hasSign || isHeld)} isHeld={isHeld && !isRefused} />
    </Target>
  );
};

/** A window's three, as the library behaves: gray in a window behind until the pointer is over them. */
const Three: FC<LightsProps> = props => {
  const { edge, strength, isActive, isMinimizeRefused } = props;
  const [isOver, setIsOver] = useState(false);
  return (
    <Lights onHoverChange={setIsOver} role="group" aria-label="Window Controls">
      {KINDS.map(kind => (
        <Button key={kind} edge={edge} strength={strength} kind={kind} isGray={!isActive && !isOver} hasSign={isOver}
          isRefused={isMinimizeRefused && kind === "minimize"} />
      ))}
    </Lights>
  );
};

/** The library's window, its buttons drawn here in the header's place. */
const WindowSample: FC<WindowSampleProps> = props => {
  const { edge, strength, title, isActive, hasMaterial } = props;
  return (
    <WindowChromeContext.Provider value={hasMaterial ? { material: MATERIAL } : {}}>
      <WindowFrame title={title} isActive={isActive} layout={hasMaterial ? "unified" : "divided"} width={216} height={150}
        header={(
          <Lead>
            <Three edge={edge} strength={strength} isActive={isActive} isMinimizeRefused={isActive} />
            <Toolbar label={title}>
              <ToolbarTitle title={title} />
              <ToolbarSpace />
            </Toolbar>
          </Lead>
        )}>
        {hasMaterial ? (
          <Split>
            <Side>
              <SideRow />
              <SideRow $on />
              <SideRow />
            </Side>
            <WindowContent>
              <Lines>
                <Line />
                <Line />
              </Lines>
            </WindowContent>
          </Split>
        ) : (
          <Lines>
            <Line />
            <Line />
            <Line />
          </Lines>
        )}
      </WindowFrame>
    </WindowChromeContext.Provider>
  );
};

/** Peek's panel: one gray button, its sign always shown. */
const Peek: FC<PeekProps> = props => {
  const { edge, strength } = props;
  return (
    <Panel>
      <PanelBar>
        <PanelLight>
          <Button edge={edge} strength={strength} kind="close" isGray hasSign />
        </PanelLight>
        <WindowTitle title="Moonrise.jpg" />
      </PanelBar>
      <Photo />
    </Panel>
  );
};

const Labeled: FC<CaseProps> = props => {
  const { caption, children } = props;
  return (
    <Case>
      <Chip>
        <Caption>{caption}</Caption>
      </Chip>
      {children}
    </Case>
  );
};

const Desk: FC<SceneProps> = props => {
  const { edge, strength, wallpaper } = props;
  return (
    <Scene>
      <WallpaperField wallpaper={WALLPAPERS[wallpaper]} w={SCENE.w} h={SCENE.h} />
      <Over>
        <Labeled caption="In front, minimize refused">
          <WindowSample edge={edge} strength={strength} title="Files" isActive hasMaterial />
        </Labeled>
        <Labeled caption="Behind, material">
          <WindowSample edge={edge} strength={strength} title="Music" isActive={false} hasMaterial />
        </Labeled>
        <Labeled caption="Behind, opaque">
          <WindowSample edge={edge} strength={strength} title="Notes" isActive={false} hasMaterial={false} />
        </Labeled>
        <Labeled caption="Peek">
          <Peek edge={edge} strength={strength} />
        </Labeled>
      </Over>
    </Scene>
  );
};

/** The three, still, in one state; a press is on the middle one. */
const Strip: FC<StripProps> = props => {
  const { edge, accent, strength, isGray, state } = props;
  return (
    <Group>
      {KINDS.map((kind, index) => (
        <Hit key={kind}>
          <Disc edge={edge} accent={accent} strength={strength} kind={kind} isGray={isGray} hasSign={state === "signs" || state === "pressed"} isHeld={state === "pressed" && index === 1} />
        </Hit>
      ))}
    </Group>
  );
};

/** A patch of one window ground, over the wallpaper. */
const Patch: FC<TileProps> = props => {
  const { ground, wallpaper, w, h, children } = props;
  return (
    <Tile style={{ w, h }}>
      <WallpaperField wallpaper={WALLPAPERS[wallpaper]} w={w} h={h} />
      <Sheet $ground={ground}>
        {ground === "sidebar" ? <Selected /> : undefined}
        {children}
      </Sheet>
    </Tile>
  );
};

/** One look at true size, at rest over the signs, and at rest three and a half times larger. */
const Look: FC<StripProps & { readonly ground: Ground; readonly wallpaper: WallpaperId }> = props => {
  const { edge, accent, strength, isGray, ground, wallpaper } = props;
  return (
    <Patch ground={ground} wallpaper={wallpaper} w={286} h={72}>
      <Across style={{ gap: 12 }}>
        <Column>
          <Strip edge={edge} accent={accent} strength={strength} isGray={isGray} state="rest" />
          <Strip edge={edge} accent={accent} strength={strength} isGray={isGray} state="signs" />
        </Column>
        <Room>
          <Enlarge>
            <Strip edge={edge} accent={accent} strength={strength} isGray={isGray} state="rest" />
          </Enlarge>
        </Room>
      </Across>
    </Patch>
  );
};

const Columns: FC = () => (
  <Across style={{ gap: 8 }}>
    <Name style={{ w: 48 }}> </Name>
    {EDGES.map(({ edge, name }) => <Name key={edge} style={{ w: 286 }}>{name}</Name>)}
  </Across>
);

const Board: FC = () => {
  const [wallpaper, setWallpaper] = useState<WallpaperId>("vivid");
  return (
    <Page>
      <Across style={{ gap: 8 }}>
        <Caption>Wallpaper:</Caption>
        <SegmentedControl label="Wallpaper" options={WALLS} value={wallpaper} onChange={setWallpaper} />
      </Across>

      <Block>
        <Heading>Gray: B (middle) and A (faint). Only light mode changes.</Heading>
        <Columns />
        {(["plain", "material"] as const).map(ground => STRENGTHS.map(({ strength, short }) => (
          <Across key={ground + strength} style={{ gap: 8 }}>
            <Name style={{ w: 48 }}>{short + (ground === "plain" ? " solid" : " glass")}</Name>
            {EDGES.map(({ edge }) => (
              <Look key={edge} edge={edge} accent={ACCENTS[0]!} strength={strength} isGray state="rest" ground={ground} wallpaper={wallpaper} />
            ))}
          </Across>
        )))}
      </Block>

      <Block>
        <Heading>Colored (Rich), each accent</Heading>
        <Columns />
        {ACCENTS.map(accent => (
          <Across key={accent.name} style={{ gap: 8 }}>
            <Name style={{ w: 48 }}>{accent.name}</Name>
            {EDGES.map(({ edge }) => (
              <Look key={edge} edge={edge} accent={accent} strength="middle" isGray={false} state="rest" ground="plain" wallpaper={wallpaper} />
            ))}
          </Across>
        ))}
      </Block>

      {EDGES.slice(1).concat(EDGES.slice(0, 1)).map(({ edge, name }) => (
        <Block key={edge}>
          <Heading>{"In windows: " + name}</Heading>
          {STRENGTHS.map(({ strength, short }) => (
            <Block key={strength}>
              <Caption>{"Gray " + short}</Caption>
              <Desk edge={edge} strength={strength} wallpaper={wallpaper} />
            </Block>
          ))}
        </Block>
      ))}

      <Block>
        <Heading>Rest, signs, middle one pressed, on each window ground</Heading>
        <Row>
          <Name style={{ w: 40 }}> </Name>
          {GROUNDS.map(({ ground, name }) => <Caption key={ground} style={{ w: 218 }}>{name}</Caption>)}
        </Row>
        {EDGES.map(({ edge, name }) => STRENGTHS.map(({ strength, short }) => (
          <Across key={edge + strength}>
            <Name style={{ w: 40 }}>{short + " " + (edge === "today" ? "now" : name[0]!)}</Name>
            {GROUNDS.map(({ ground }) => (
              <Row key={ground} style={{ w: 218 }}>
                <Patch ground={ground} wallpaper={wallpaper} w={214} h={32}>
                  <Across style={{ gap: 6 }}>
                    {(["rest", "signs", "pressed"] as const).map(state => (
                      <Strip key={state} edge={edge} accent={ACCENTS[0]!} strength={strength} isGray state={state} />
                    ))}
                  </Across>
                </Patch>
              </Row>
            ))}
          </Across>
        )))}
      </Block>
    </Page>
  );
};

//
// Entries.
//

export const WindowButtonsGray = entry("Window buttons: gray, see-through", () => <Board />, { group: "Components/Window", size: "content" });
