// Window buttons: the look to decide on (T2306), beside what ships today. The owner on the soft and
// clear top edges: "On the colors, clear is needed otherwise it's almost not visible. On the grey, soft
// might be better otherwise it stands out too much. A is better than B." So: Rich with the clear edge,
// the gray at the fainter strength with the soft one; dark as it was. Drawn here only: the frames are
// the library's, with these buttons put in the header's place, Peek's panel is a copy of the one on its
// branch (T650), and nothing in the library changes. "Today" is the library's own WindowControl.
import { useState, type FC, type ReactNode } from "react";
import { entry } from "@rouge-kit/canvas";
import { minus, plus, x } from "@rouge-kit/icons";
import {
  Column, Icon, Pressable, Row, Toolbar, ToolbarSpace, ToolbarTitle, WindowChromeContext, WindowContent, WindowControl,
  WindowFrame, WindowTitle,
} from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { MATERIAL } from "./material.ts";
import { WALLPAPERS, type WallpaperId } from "./wallpaper-tint.ts";
import { WallpaperField } from "./wallpaperField.tsx";

//
// Types.
//

type Look = "today" | "new";
type Kind = "close" | "minimize" | "zoom";
type State = "rest" | "signs" | "pressed";
type Ground = "plain" | "material" | "sidebar" | "peek";

//
// Constants.
//

const KINDS: readonly Kind[] = ["close", "minimize", "zoom"];
const GLYPHS = { close: x, minimize: minus, zoom: plus } as const;

const LOOKS: readonly { readonly look: Look; readonly name: string }[] = [
  { look: "new", name: "New" },
  { look: "today", name: "Today" },
];

// Light only: the fine darker rim at the top and the light line under it, on a colored button as
// steps of lightness from its face (clear), on a gray one as black and white (soft).
const RICH_LINES = { rim: -0.14, line: 0.3 } as const;
const GRAY_LINES = { rim: "#0000001f", line: "#ffffffa6" } as const;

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

const WALLS: readonly { readonly value: WallpaperId; readonly short: string }[] = [
  { value: "vivid", short: "colorful" },
  { value: "bright", short: "light" },
  { value: "night", short: "dark" },
];

const SCENE = { w: 912, h: 190 };

//
// Props.
//

interface Accent {
  readonly name: string;
  readonly l: string;
  readonly d: string;
}

interface DiscProps {
  readonly accent: Accent;
  readonly kind: Kind;
  readonly isGray: boolean;
  readonly hasSign: boolean;
  readonly isHeld?: boolean;
}

interface ButtonProps {
  readonly look: Look;
  readonly kind: Kind;
  readonly isGray: boolean;
  readonly hasSign: boolean;
  readonly isRefused?: boolean;
}

interface LightsProps {
  readonly look: Look;
  readonly isActive: boolean;
  readonly isMinimizeRefused?: boolean;
}

interface WindowSampleProps {
  readonly look: Look;
  readonly title: string;
  readonly isActive: boolean;
  readonly hasMaterial: boolean;
}

interface PeekProps {
  readonly look: Look;
}

interface CaseProps {
  readonly caption: string;
  readonly children: ReactNode;
}

interface SceneProps {
  readonly look: Look;
  readonly wallpaper: WallpaperId;
}

interface StripProps {
  readonly look: Look;
  readonly accent: Accent;
  readonly isGray: boolean;
}

interface TrioProps extends StripProps {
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
  h-[190px]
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
    gray: "bg-fill-3",
  }}
`;

// Lies over the disc: a gray one's light from above, and what a press adds. The lit face and the
// two lines of a button are made from its color, below.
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
  const { accent, kind, isGray, hasSign, isHeld } = props;
  const index = KINDS.indexOf(kind);
  const face = { l: richShade(accent.l, index), d: richShade(accent.d, index) };
  const top = { l: lighten(face.l, 0.055), d: lighten(face.d, 0.055) };
  const bottom = { l: lighten(face.l, -0.035), d: lighten(face.d, -0.035) };
  // Half a point each, and gone by the sides: the line first, the rim over it.
  const shadow = [
    [0, 1, 0, 0, { l: isGray ? GRAY_LINES.line : lighten(face.l, RICH_LINES.line), d: "#00000000" }, true],
    [0, 0.5, 0, 0, { l: isGray ? GRAY_LINES.rim : lighten(face.l, RICH_LINES.rim), d: isGray ? "#ffffff33" : "#ffffff3d" }, true],
    [0, -0.5, 0.5, 0, { l: isGray ? "#00000024" : "#0000003d", d: isGray ? "#00000033" : "#0000004d" }, true],
    ...(isGray ? [] : [[0, 0, 0, 0.5, { l: "#00000014", d: "#00000000" }, true]]),
  ];
  return (
    <Face $gray={isGray} $drop={!isHeld} style={{ fill: isGray ? undefined : face }}>
      {!isGray && !isHeld ? <Coat style={{ grad: { a: 180, s: [[0, top], [1, bottom]] } }} /> : undefined}
      {isGray && !isHeld ? <Coat $coat="glow" /> : undefined}
      {!isHeld ? <Coat style={{ shadow }} /> : undefined}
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
  const { look, kind, isGray, hasSign, isRefused } = props;
  const [isHeld, setIsHeld] = useState(false);
  if (look === "today") {
    return <WindowControl kind={kind} label={kind} isOff={isGray} isDisabled={isRefused} hasGlyph={hasSign} />;
  }
  return (
    <Target label={kind} isDisabled={isRefused} isFocusable={false}
      onTrack={e => setIsHeld(e.phase !== "up" && e.x >= 0 && e.y >= 0 && e.x <= e.w && e.y <= e.h)}>
      <Disc accent={ACCENTS[0]!} kind={kind} isGray={isGray || !!isRefused} hasSign={!isRefused && (hasSign || isHeld)} isHeld={isHeld && !isRefused} />
    </Target>
  );
};

/** A window's three, as the library behaves: gray in a window behind until the pointer is over them. */
const Three: FC<LightsProps> = props => {
  const { look, isActive, isMinimizeRefused } = props;
  const [isOver, setIsOver] = useState(false);
  return (
    <Lights onHoverChange={setIsOver} role="group" aria-label="Window Controls">
      {KINDS.map(kind => (
        <Button key={kind} look={look} kind={kind} isGray={!isActive && !isOver} hasSign={isOver}
          isRefused={isMinimizeRefused && kind === "minimize"} />
      ))}
    </Lights>
  );
};

/** The library's window, its buttons drawn here in the header's place. */
const WindowSample: FC<WindowSampleProps> = props => {
  const { look, title, isActive, hasMaterial } = props;
  return (
    <WindowChromeContext.Provider value={hasMaterial ? { material: MATERIAL } : {}}>
      <WindowFrame title={title} isActive={isActive} layout={hasMaterial ? "unified" : "divided"} width={216} height={150}
        header={(
          <Lead>
            <Three look={look} isActive={isActive} isMinimizeRefused={isActive} />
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
  const { look } = props;
  return (
    <Panel>
      <PanelBar>
        <PanelLight>
          <Button look={look} kind="close" isGray hasSign />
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
  const { look, wallpaper } = props;
  return (
    <Scene>
      <WallpaperField wallpaper={WALLPAPERS[wallpaper]} w={SCENE.w} h={SCENE.h} />
      <Over>
        <Labeled caption="In front, minimize refused">
          <WindowSample look={look} title="Files" isActive hasMaterial />
        </Labeled>
        <Labeled caption="Behind, material">
          <WindowSample look={look} title="Music" isActive={false} hasMaterial />
        </Labeled>
        <Labeled caption="Behind, opaque">
          <WindowSample look={look} title="Notes" isActive={false} hasMaterial={false} />
        </Labeled>
        <Labeled caption="Peek">
          <Peek look={look} />
        </Labeled>
      </Over>
    </Scene>
  );
};

/** The three, still, in one state; a press is on the middle one. */
const Trio: FC<TrioProps> = props => {
  const { look, accent, isGray, state } = props;
  const hasSign = state !== "rest";
  return (
    <Group>
      {KINDS.map((kind, index) => {
        const isHeld = state === "pressed" && index === 1;
        // Today's takes the theme's accent, our yellow, and no other.
        return look === "today" ? (
          <WindowControl key={kind} kind={kind} isOff={isGray} hasGlyph={hasSign} isPressed={isHeld} />
        ) : (
          <Hit key={kind}>
            <Disc accent={accent} kind={kind} isGray={isGray} hasSign={hasSign} isHeld={isHeld} />
          </Hit>
        );
      })}
    </Group>
  );
};

/** At rest, with the signs, and with the middle one pressed. */
const Strip: FC<StripProps> = props => {
  const { look, accent, isGray } = props;
  return (
    <Across style={{ gap: 6 }}>
      {(["rest", "signs", "pressed"] as const).map(state => (
        <Trio key={state} look={look} accent={accent} isGray={isGray} state={state} />
      ))}
    </Across>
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

const Board: FC = () => (
  <Page>
    {WALLS.map(({ value, short }) => (
      <Block key={value}>
        {LOOKS.map(({ look, name }) => (
          <Block key={look}>
            <Heading>{name + ", " + short + " wallpaper"}</Heading>
            <Desk look={look} wallpaper={value} />
          </Block>
        ))}
      </Block>
    ))}

    <Block>
      <Heading>Gray on each window ground: rest, signs, middle one pressed</Heading>
      <Row>
        <Name style={{ w: 100 }}> </Name>
        {GROUNDS.map(({ ground, name }) => <Caption key={ground} style={{ w: 214 }}>{name}</Caption>)}
      </Row>
      {WALLS.map(({ value, short }) => LOOKS.map(({ look, name }) => (
        <Across key={value + look}>
          <Name style={{ w: 100 }}>{name + ", " + short}</Name>
          {GROUNDS.map(({ ground }) => (
            <Row key={ground} style={{ w: 214 }}>
              <Patch ground={ground} wallpaper={value} w={210} h={32}>
                <Strip look={look} accent={ACCENTS[0]!} isGray />
              </Patch>
            </Row>
          ))}
        </Across>
      )))}
    </Block>

    <Block>
      <Heading>Colors, each accent: rest, signs, middle one pressed (today's is drawn for yellow only)</Heading>
      <Row>
        <Name style={{ w: 100 }}> </Name>
        <Caption style={{ w: 214 }}>New</Caption>
        <Caption style={{ w: 214 }}>Today</Caption>
      </Row>
      {ACCENTS.map((accent, index) => (
        <Across key={accent.name}>
          <Name style={{ w: 100 }}>{accent.name}</Name>
          {LOOKS.map(({ look }) => (
            <Row key={look} style={{ w: 214 }}>
              {look === "new" || index === 0 ? (
                <Patch ground="plain" wallpaper="vivid" w={210} h={32}>
                  <Strip look={look} accent={accent} isGray={false} />
                </Patch>
              ) : undefined}
            </Row>
          ))}
        </Across>
      ))}
    </Block>
  </Page>
);

//
// Entries.
//

export const WindowButtonsGray = entry("Window buttons: gray, see-through", () => <Board />, { group: "Components/Window", size: "content" });
