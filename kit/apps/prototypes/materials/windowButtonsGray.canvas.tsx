// Window buttons (T2306): the gray ones with their outline at four fifths, and Peek's button turned
// around. The owner: "The new iteration is perfect. That's the right one for normal windows. For
// peek: let's try inverted colors. Black in light mode, white in dark mode (not full opacity in
// either case). With the shape inside as a cutout". Drawn here only: the frames are the library's,
// with these buttons put in the header's place, and Peek's panel is a copy of the one on its branch
// (T650).
import { useState, type FC, type ReactNode } from "react";
import { entry } from "@rouge-kit/canvas";
import { minus, plus, x } from "@rouge-kit/icons";
import {
  Column, Icon, Pressable, Row, Toolbar, ToolbarSpace, ToolbarTitle, WindowChromeContext, WindowContent,
  WindowFrame, WindowTitle,
} from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { MATERIAL } from "./material.ts";
import { WALLPAPERS, type WallpaperId } from "./wallpaper-tint.ts";
import { WallpaperField } from "./wallpaperField.tsx";

//
// Types.
//

type Look = "before" | "new";
type Kind = "close" | "minimize" | "zoom";
type State = "rest" | "signs" | "pressed";
type Row3 = "front" | "behind" | "peek";
type Strength = "weak" | "middle" | "strong";

//
// Constants.
//

// Peek's inverted button: one shape, a disc with the cross cut out of it.
const CUT_CLOSE = {
  name: "peek-close-cut",
  o: "",
  f: "M12 0A12 12 0 1 1 12 24A12 12 0 1 1 12 0Z M12.000 13.650L15.508 17.158A1.167 1.167 0 0 0 17.158 15.508L13.650 12.000L17.158 8.492A1.167 1.167 0 0 0 15.508 6.842L12.000 10.350L8.492 6.842A1.167 1.167 0 0 0 6.842 8.492L10.350 12.000L6.842 15.508A1.167 1.167 0 0 0 8.492 17.158Z",
} as const;

// How strong it is, at rest and pressed, the same numbers in light and dark.
const STRENGTHS: readonly { readonly strength: Strength; readonly name: string }[] = [
  { strength: "weak", name: "Weaker, 40%" },
  { strength: "middle", name: "Inverted, 50%" },
  { strength: "strong", name: "Stronger, 60%" },
];

const KINDS: readonly Kind[] = ["close", "minimize", "zoom"];
const GLYPHS = { close: x, minimize: minus, zoom: plus } as const;

const LOOKS: readonly { readonly look: Look; readonly name: string }[] = [
  { look: "new", name: "Now" },
  { look: "before", name: "Iteration 6" },
];

// Light only: the fine darker rim at the top and the light line under it, on a colored button as
// steps of lightness from its face, on a gray one the line as white.
const RICH_LINES = { rim: -0.14, line: 0.3 } as const;
const GRAY_LINE = "#ffffffa6";
// The black all the way round a gray one: the rim at the top, the shade below and the ring. Now at
// four fifths of iteration 6's.
const OUTLINE: Record<Look, { readonly rim: string; readonly ring: string; readonly bottom: string }> = {
  before: { rim: "#00000066", ring: "#00000029", bottom: "#00000040" },
  new: { rim: "#00000052", ring: "#00000021", bottom: "#00000033" },
};

// The default yellow first, then the five others the accent's rule is held to (kit/design/accent.md).
const ACCENTS: readonly Accent[] = [
  { name: "Yellow", l: "#f0b100", d: "#d08700" },
  { name: "Green", l: "#00c950", d: "#00a63e" },
  { name: "Teal", l: "#00bba7", d: "#009689" },
  { name: "Blue", l: "#2b7fff", d: "#155dfc" },
  { name: "Purple", l: "#8e51ff", d: "#7f22fe" },
  { name: "Red", l: "#fb2c36", d: "#e7000b" },
];

const WALLS: readonly { readonly value: WallpaperId; readonly short: string }[] = [
  { value: "vivid", short: "colorful" },
  { value: "bright", short: "light" },
  { value: "night", short: "dark" },
];

const SCENE = { w: 912, h: 190 };
const ROW = { w: 912, h: 112 };
const REAL = { w: 912, h: 72 };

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
  readonly look: Look;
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

interface CutDiscProps {
  readonly strength: Strength;
  readonly isHeld: boolean;
}

interface CutButtonProps {
  readonly strength: Strength;
}

interface HeaderProps {
  /** Absent: the button with depth. */
  readonly strength?: Strength;
  readonly isHeld: boolean;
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
  readonly row: Row3;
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
      held: `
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

const Group = tiwi.view`
  flex
  flex-row
  items-center
`;

// A title bar's material, for the row drawn large.
const Bar = tiwi.view`
  w-[300px]
  h-[96px]
  rounded-xl
  corner-continuous
  items-center
  justify-center
  bg-material
  backdrop-material
`;

const Wide = tiwi(Bar)`
  w-[440px]
`;

// The same material behind the row at its own size.
const Small = tiwi(Bar)`
  w-[170px]
  h-[38px]
`;

// Peek's header by itself, as wide as its button and title need.
const Head = tiwi(Panel)`
  w-[140px]
  h-[38px]
`;

// Room for one button at rest and pressed, drawn large.
const Cell = tiwi(Bar)`
  w-[210px]
`;

const CutInk = tiwi.view`
  ${{
    strength: {
      weak: `
        text-black/40
        dark:text-white/40
      `,
      middle: `
        text-black/50
        dark:text-white/50
      `,
      strong: `
        text-black/60
        dark:text-white/60
      `,
    },
    held: {
      weak: `
        text-black/60
        dark:text-white/60
      `,
      middle: `
        text-black/70
        dark:text-white/70
      `,
      strong: `
        text-black/80
        dark:text-white/80
      `,
    },
  }}
`;

const EnlargePresses = tiwi.view`
  flex
  flex-row
  scale-[2.8]
`;

const Enlarge = tiwi.view`
  flex
  flex-row
  scale-[4.5]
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
  const { accent, kind, isGray, hasSign, look, isHeld } = props;
  const index = KINDS.indexOf(kind);
  const face = { l: richShade(accent.l, index), d: richShade(accent.d, index) };
  const top = { l: lighten(face.l, 0.055), d: lighten(face.d, 0.055) };
  const bottom = { l: lighten(face.l, -0.035), d: lighten(face.d, -0.035) };
  // Half a point each, and gone by the sides: the line first, the rim over it.
  const shadow = [
    [0, 1, 0, 0, { l: isGray ? GRAY_LINE : lighten(face.l, RICH_LINES.line), d: "#00000000" }, true],
    [0, 0.5, 0, 0, { l: isGray ? OUTLINE[look].rim : lighten(face.l, RICH_LINES.rim), d: isGray ? "#ffffff33" : "#ffffff3d" }, true],
    [0, -0.5, 0.5, 0, { l: isGray ? OUTLINE[look].bottom : "#0000003d", d: isGray ? "#00000033" : "#0000004d" }, true],
    [0, 0, 0, 0.5, { l: isGray ? OUTLINE[look].ring : "#00000014", d: "#00000000" }, true],
  ];
  return (
    <Face $gray={isGray} $drop={!isHeld} style={{ fill: isGray ? undefined : face }}>
      {!isGray && !isHeld ? <Coat style={{ grad: { a: 180, s: [[0, top], [1, bottom]] } }} /> : undefined}
      {isGray && !isHeld ? <Coat $coat="glow" /> : undefined}
      {!isHeld ? <Coat style={{ shadow }} /> : undefined}
      {isHeld ? <Coat $coat="held" /> : undefined}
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
  return (
    <Target label={kind} isDisabled={isRefused} isFocusable={false}
      onTrack={e => setIsHeld(e.phase !== "up" && e.x >= 0 && e.y >= 0 && e.x <= e.w && e.y <= e.h)}>
      <Disc accent={ACCENTS[0]!} look={look} kind={kind} isGray={isGray || !!isRefused} hasSign={!isRefused && (hasSign || isHeld)} isHeld={isHeld && !isRefused} />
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

const CutDisc: FC<CutDiscProps> = props => {
  const { strength, isHeld } = props;
  return (
    <CutInk $strength={isHeld ? undefined : strength} $held={isHeld ? strength : undefined}>
      <Icon icon={CUT_CLOSE} isFilled size={12} />
    </CutInk>
  );
};

/** The inverted button, taking a real press. The pointer over it changes nothing, as on the others. */
const CutButton: FC<CutButtonProps> = props => {
  const { strength } = props;
  const [isHeld, setIsHeld] = useState(false);
  return (
    <Target label="close" isFocusable={false}
      onTrack={e => setIsHeld(e.phase !== "up" && e.x >= 0 && e.y >= 0 && e.x <= e.w && e.y <= e.h)}>
      <CutDisc strength={strength} isHeld={isHeld} />
    </Target>
  );
};

/** Peek's header: at rest its button takes a real press, pressed it stands held. */
const Header: FC<HeaderProps> = props => {
  const { strength, isHeld } = props;
  return (
    <Head>
      <PanelBar>
        <PanelLight>
          {isHeld ? (
            <Hit>
              {strength ? <CutDisc strength={strength} isHeld /> : <Disc accent={ACCENTS[0]!} look="new" kind="close" isGray hasSign isHeld />}
            </Hit>
          ) : strength ? <CutButton strength={strength} /> : <Button look="new" kind="close" isGray hasSign />}
        </PanelLight>
        <WindowTitle title="Moonrise.jpg" />
      </PanelBar>
    </Head>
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

/** Peek's cross beside a yellow and an orange one, each at rest and pressed. The ones at rest take
 *  a real press. */
const Presses: FC = () => (
  <Across style={{ gap: 10 }}>
    {KINDS.filter(kind => kind !== "minimize").flatMap(kind => (kind === "close" ? [true, false] : [false]).map(isGray => (
      <Group key={kind + String(isGray)}>
        <Button look="new" kind={kind} isGray={isGray} hasSign />
        <Hit>
          <Disc accent={ACCENTS[0]!} look="new" kind={kind} isGray={isGray} hasSign isHeld />
        </Hit>
      </Group>
    )))}
  </Across>
);

/** Buttons at rest as they stand in a title bar: a front window's three with minimize not available,
 *  the three of a window behind, or Peek's one with its cross. */
const Strip: FC<StripProps> = props => {
  const { look, row } = props;
  return (
    <Group>
      {(row === "peek" ? KINDS.slice(0, 1) : KINDS).map(kind => (
        <Hit key={kind}>
          <Disc accent={ACCENTS[0]!} look={look} kind={kind} isGray={row !== "front" || kind === "minimize"} hasSign={row === "peek"} />
        </Hit>
      ))}
    </Group>
  );
};

const Board: FC = () => (
  <Page>
    <Heading>Peek's button, with depth as before and inverted at three strengths, each at rest and pressed</Heading>
    {WALLS.map(({ value }) => (
      <Scene key={value} style={{ h: 144 }}>
        <WallpaperField wallpaper={WALLPAPERS[value]} w={SCENE.w} h={144} />
        <Over style={{ alignItems: "center" }}>
          <Labeled caption="With depth">
            <Cell>
              <Enlarge>
                <Button look="new" kind="close" isGray hasSign />
                <Hit>
                  <Disc accent={ACCENTS[0]!} look="new" kind="close" isGray hasSign isHeld />
                </Hit>
              </Enlarge>
            </Cell>
          </Labeled>
          {STRENGTHS.map(({ strength, name }) => (
            <Labeled key={strength} caption={name}>
              <Cell>
                <Enlarge>
                  <CutButton strength={strength} />
                  <Hit>
                    <CutDisc strength={strength} isHeld />
                  </Hit>
                </Enlarge>
              </Cell>
            </Labeled>
          ))}
        </Over>
      </Scene>
    ))}

    <Heading>The same at real size: at rest above, pressed below. Press the ones above</Heading>
    {WALLS.map(({ value }) => (
      <Scene key={value} style={{ h: 128 }}>
        <WallpaperField wallpaper={WALLPAPERS[value]} w={SCENE.w} h={128} />
        <Over style={{ alignItems: "center" }}>
          {[undefined, ...STRENGTHS.map(entry => entry.strength)].map(strength => (
            <Labeled key={strength ?? "depth"} caption={STRENGTHS.find(entry => entry.strength === strength)?.name ?? "With depth"}>
              <Header strength={strength} isHeld={false} />
              <Header strength={strength} isHeld />
            </Labeled>
          ))}
        </Over>
      </Scene>
    ))}

    <Heading>A window in front, minimize not available: now (left) and iteration 6 (right)</Heading>
    {WALLS.map(({ value }) => (
      <Scene key={value} style={{ h: ROW.h }}>
        <WallpaperField wallpaper={WALLPAPERS[value]} w={ROW.w} h={ROW.h} />
        <Over style={{ alignItems: "center" }}>
          {LOOKS.map(({ look, name }) => (
            <Labeled key={look} caption={name}>
              <Bar>
                <Enlarge>
                  <Strip look={look} row="front" />
                </Enlarge>
              </Bar>
            </Labeled>
          ))}
        </Over>
      </Scene>
    ))}

    <Heading>The same, at real size</Heading>
    {WALLS.map(({ value }) => (
      <Scene key={value}>
        <WallpaperField wallpaper={WALLPAPERS[value]} w={SCENE.w} h={SCENE.h} />
        <Over>
          {LOOKS.map(({ look, name }) => (
            <Labeled key={look} caption={name}>
              <WindowSample look={look} title="Files" isActive hasMaterial />
            </Labeled>
          ))}
        </Over>
      </Scene>
    ))}

    <Heading>Three gray ones and Peek, large: now (first) and iteration 6 (second)</Heading>
    {WALLS.map(({ value }) => (
      <Scene key={value} style={{ h: ROW.h }}>
        <WallpaperField wallpaper={WALLPAPERS[value]} w={ROW.w} h={ROW.h} />
        <Over style={{ alignItems: "center" }}>
          {LOOKS.map(({ look, name }) => (
            <Labeled key={look} caption={name}>
              <Bar>
                <Enlarge>
                  <Strip look={look} row="behind" />
                </Enlarge>
              </Bar>
            </Labeled>
          ))}
          {LOOKS.map(({ look, name }) => (
            <Labeled key={look} caption={name + ", Peek"}>
              <Small style={{ w: 120, h: 96 }}>
                <Enlarge>
                  <Strip look={look} row="peek" />
                </Enlarge>
              </Small>
            </Labeled>
          ))}
        </Over>
      </Scene>
    ))}

    <Heading>Three gray ones: a window behind, and Peek</Heading>
    {WALLS.map(({ value }) => (
      <Scene key={value}>
        <WallpaperField wallpaper={WALLPAPERS[value]} w={SCENE.w} h={SCENE.h} />
        <Over>
          {LOOKS.map(({ look, name }) => (
            <Labeled key={look} caption={name}>
              <WindowSample look={look} title="Music" isActive={false} hasMaterial />
            </Labeled>
          ))}
          {LOOKS.map(({ look, name }) => (
            <Labeled key={look} caption={name + ", Peek"}>
              <Peek look={look} />
            </Labeled>
          ))}
        </Over>
      </Scene>
    ))}
    <Heading>Pressed, as it was: Peek's cross, a yellow one and an orange one, each at rest and pressed</Heading>
    {WALLS.map(({ value }) => (
      <Scene key={value} style={{ h: ROW.h }}>
        <WallpaperField wallpaper={WALLPAPERS[value]} w={ROW.w} h={ROW.h} />
        <Over style={{ alignItems: "center" }}>
          <Wide>
            <EnlargePresses>
              <Presses />
            </EnlargePresses>
          </Wide>
          <Small>
            <Presses />
          </Small>
        </Over>
      </Scene>
    ))}
  </Page>
);

//
// Entries.
//

export const WindowButtonsGray = entry("Window buttons: gray, see-through", () => <Board />, { group: "Components/Window", size: "content" });
