// Window buttons: the colors (T2306, iteration 2). The owner, on the first round: "I like the lit
// design, but without hover effect. Let's tweak the colors too." So every set here is lit from above
// with a short soft shadow, and the pointer over the group only brings the signs, as today (D62).
// Drawn here only: the buttons and the frames are copies, and the library's do not change before the
// choice. Colors written out here get a token if they stay.
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { panelLeft, plus, x, minus, type Icon as IconData } from "@rouge-kit/icons";
import { Column } from "./column.tsx";
import { Icon } from "./icon.tsx";
import { IconButton } from "./iconButton.tsx";
import { OnMaterial } from "./material-context.ts";
import { Preview } from "./preview.tsx";
import { Row } from "./row.tsx";
import { ToolbarSizeContext } from "./scale.ts";
import { Toolbar, ToolbarSpace, ToolbarTitle } from "./toolbar.tsx";
import { ToolbarGroup } from "./toolbarGroup.tsx";
import { usePressable } from "./usePressable.ts";
import { WindowTitleRow } from "./windowTitleRow.tsx";

//
// Types.
//

type Shades = "today" | "close" | "wide" | "calm" | "warm";
type Kind = "close" | "minimize" | "zoom";
type State = "rest" | "over" | "pressed" | "behind" | "behindOver" | "disabled";

interface Accent {
  readonly name: string;
  readonly light: string;
  readonly dark: string;
}

//
// Constants.
//

const KINDS: readonly Kind[] = ["close", "minimize", "zoom"];
const GLYPHS = { close: x, minimize: minus, zoom: plus } as const;
const STROKE = 1.5;

const SETS: readonly { readonly shades: Shades; readonly name: string; readonly note: string }[] = [
  { shades: "today", name: "1 · Today's steps", note: "The accent, then darker, then darker again." },
  { shades: "close", name: "2 · Closer", note: "The same, with half the difference between the three." },
  { shades: "wide", name: "3 · Wider", note: "Each step much darker than the one before." },
  { shades: "calm", name: "4 · Quieter", note: "Today's steps, less saturated, so the content stands out more." },
  { shades: "warm", name: "5 · Rich", note: "Deeper by turning the color, not by adding black." },
];

const ACCENTS: readonly Accent[] = [
  { name: "Yellow (default)", light: "#f0b100", dark: "#d08700" },
  { name: "Blue", light: "#3b82f6", dark: "#2563eb" },
  { name: "Green", light: "#22c55e", dark: "#16a34a" },
  { name: "Graphite", light: "#737373", dark: "#737373" },
];

const NEUTRAL = { light: "#d1d1d6", dark: "#68686e" };

const STATES: readonly { readonly state: State; readonly name: string }[] = [
  { state: "rest", name: "Rest" },
  { state: "over", name: "Pointer over" },
  { state: "pressed", name: "Pressed" },
  { state: "behind", name: "Behind" },
];

const FILES = ["Invoices", "Recipes", "Trip plan.md"];
const NOTE = ["Saturday market", "Apples, a loaf."];

//
// Props.
//

interface SignProps {
  readonly kind: Kind;
  readonly size: number;
}

interface DiscProps {
  readonly shades: Shades;
  readonly accent: Accent;
  readonly kind: Kind;
  readonly state: State;
  /** Gray, with the signs always shown: Quick Look's (T650). */
  readonly isNeutral?: boolean;
}

interface LightsProps {
  readonly shades: Shades;
  readonly accent: Accent;
  readonly isActive: boolean;
}

interface ButtonProps {
  readonly shades: Shades;
  readonly accent: Accent;
  readonly kind: Kind;
  readonly isActive: boolean;
  readonly isOver: boolean;
}

interface SampleProps {
  readonly shades: Shades;
  readonly accent: Accent;
  readonly isActive: boolean;
  readonly onActivate: () => void;
}

interface DeskProps {
  readonly shades: Shades;
  readonly accent: Accent;
}

interface StripProps {
  readonly shades: Shades;
  readonly accent: Accent;
  readonly state: State;
  readonly isNeutral?: boolean;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-10
  text-primary
`;

const Block = tiwi(Column)`
  gap-3
`;

const Line = tiwi(Row)`
  gap-4
  items-center
`;

const Heading = tiwi.text`
  text-base
  font-semibold
`;

const Name = tiwi.text`
  text-xs
  font-medium
`;

const Note = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
`;

const SetName = tiwi(Column)`
  w-40
  gap-1
`;

const Head = tiwi.text`
  w-[272px]
  text-xs
  text-secondary
`;

const Wall = tiwi.view`
  relative
  w-[272px]
  h-[188px]
  rounded-xl
  corner-continuous
  overflow-hidden
  bg-linear-to-br
  from-[#8fa6bd]
  via-[#b4a3b8]
  to-[#d3b394]
  dark:from-[#243040]
  dark:via-[#33293f]
  dark:to-[#47352b]
`;

const Back = tiwi.view`
  absolute
  left-2
  top-2
`;

const Front = tiwi.view`
  absolute
  left-8
  top-12
`;

const Shade = tiwi.view`
  w-[232px]
  h-[124px]
  rounded-window
  corner-continuous

  ${{
    focus: {
      active: "shadow-window",
      inactive: "shadow-window-inactive",
    },
  }}
`;

const Frame = tiwi.view`
  w-full
  h-full
  flex
  flex-col
  overflow-hidden
  rounded-window
  corner-continuous
  ring-[0.5px]
  ring-window-rim

  ${{
    layout: {
      plain: "bg-surface-1",
      unified: "bg-chrome",
    },
  }}
`;

const Bar = tiwi.view`
  flex
  flex-row
  items-center
  shrink-0
  gap-3

  ${{
    layout: {
      plain: `
        h-[38px]
        ps-[13px]
        pe-3
        pt-px
        border-b
        border-line-0
        bg-surface-2
      `,
      unified: `
        h-11
        ps-4
        pe-2
      `,
    },
  }}
`;

const ToolbarArea = tiwi.view`
  flex
  flex-row
  items-center
  flex-1
  min-w-0
  h-full
`;

const Card = tiwi.view`
  flex-1
  min-h-0
  mx-2
  mb-2
  rounded-window-card
  corner-continuous
  bg-window-content
  overflow-hidden
  py-1
  px-2
  ring-[0.5px]
  ring-line-1
`;

const Item = tiwi.view`
  h-[21px]
  px-2
  justify-center
  rounded-md

  ${{
    striped: "bg-fill-1",
  }}
`;

const ItemText = tiwi.text`
  text-xs
`;

const Paper = tiwi.view`
  flex-1
  p-3
  gap-1.5
`;

const Hit = tiwi.view`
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
      behind: "bg-fill-4",
      dead: "bg-fill-3",
    },
  }}
`;

// Lies over the disc: the inner edges, and what a press does.
const Over = tiwi.view`
  absolute
  inset-0
  rounded-full

  ${{
    coat: {
      held: "bg-black/16",
      rim: `
        shadow-[inset_0_0.5px_0_rgb(255_255_255/0.18),inset_0_-0.5px_0.5px_rgb(0_0_0/0.24),inset_0_0_0_0.5px_rgb(0_0_0/0.08)]
        dark:shadow-[inset_0_0.5px_0_rgb(255_255_255/0.24),inset_0_-0.5px_0.5px_rgb(0_0_0/0.3)]
      `,
      shaded: `
        bg-linear-to-b
        from-[rgb(0_0_0/0.16)]
        to-[rgb(255_255_255/0.06)]
        shadow-[inset_0_1px_1.5px_rgb(0_0_0/0.3)]
      `,
    },
  }}
`;

// Today's sign's ink.
const Ink = tiwi.view`
  text-black/55
`;

const SignBox = tiwi.view`
  text-black/65
`;

const Swatch = tiwi.view`
  flex
  flex-row
  items-center
  px-2
  py-1
  rounded-lg

  ${{
    ground: {
      bar: "bg-surface-2",
      chrome: "bg-chrome",
    },
  }}
`;

const Cell = tiwi(Row)`
  w-[272px]
  gap-1
`;

const Zoomed = tiwi.view`
  w-[272px]
  h-[84px]
  items-center
  justify-center
  rounded-xl
  corner-continuous
  overflow-hidden
  bg-chrome
`;

const Enlarge = tiwi.view`
  flex
  flex-row
  scale-[4]
`;

const Group = tiwi.view`
  flex
  flex-row
  items-center
  shrink-0
  -mx-1
`;

//
// Component.
//

/** `hex` under black at `amount`, as today's steps are drawn. */
function darken(hex: string, amount: number) {
  return toHex(channels(hex).map(v => v * (1 - amount)));
}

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

/** A button's color in a set: `index` 0 is close, 2 is zoom. */
function shade(shades: Shades, accent: string, index: number) {
  if (shades === "today") return darken(accent, [0, 0.18, 0.34][index]!);
  if (shades === "close") return darken(accent, [0, 0.09, 0.18][index]!);
  if (shades === "wide") return darken(accent, [0, 0.26, 0.48][index]!);
  const { lightness, chroma, hue } = toOklch(accent);
  if (shades === "calm") return darken(fromOklch(lightness, chroma * 0.65, hue), [0, 0.18, 0.34][index]!);
  // Warm hues lean toward red as they deepen, cool ones toward violet: never toward olive or mud.
  const turn = hue > -30 && hue < 120 ? -13 : 8;
  return fromOklch(lightness - [0, 0.06, 0.115][index]!, chroma * (1 - 0.02 * index), hue + turn * index);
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

/** A sign drawn for this size, in points on the disc, 1.5 points thick and on its center, with
 *  the same soft edge on both sides. */
const Sign: FC<SignProps> = props => {
  const { kind, size } = props;
  // The icon's grid is 24 units on `size` points.
  const u = (points: number) => +((points * 24) / size).toFixed(3);
  const c = size / 2;
  const bar = (x1: number, y1: number, x2: number, y2: number, width: number) => {
    const length = Math.hypot(x2 - x1, y2 - y1);
    const nx = (-(y2 - y1) / length) * (width / 2);
    const ny = ((x2 - x1) / length) * (width / 2);
    const r = u(width / 2);
    return `M${u(x1 - nx)} ${u(y1 - ny)}L${u(x2 - nx)} ${u(y2 - ny)}A${r} ${r} 0 0 1 ${u(x2 + nx)} ${u(y2 + ny)}L${u(x1 + nx)} ${u(y1 + ny)}A${r} ${r} 0 0 1 ${u(x1 - nx)} ${u(y1 - ny)}Z`;
  };
  // Each bar ends in a round cap, so its ends stop a cap short of the sign's reach. The cross
  // reaches less each way, as its diagonals read longer.
  const reach = 3.25 - STROKE / 2;
  const slant = 1.9;
  const f = kind === "minimize" ? bar(c - reach, c, c + reach, c, STROKE)
    : kind === "zoom" ? bar(c - reach, c, c + reach, c, STROKE) + bar(c, c - reach, c, c + reach, STROKE)
    : bar(c - slant, c - slant, c + slant, c + slant, STROKE) + bar(c + slant, c - slant, c - slant, c + slant, STROKE);
  const icon: IconData = { name: `sign-${kind}`, o: "", f };
  return (
    <SignBox>
      <Icon icon={icon} size={size} />
    </SignBox>
  );
};

const Disc: FC<DiscProps> = props => {
  const { shades, accent, kind, state, isNeutral } = props;
  const isGray = state === "behind" || state === "disabled";
  const isHeld = state === "pressed";
  const index = KINDS.indexOf(kind);
  const base = (hex: string) => (isNeutral ? (hex === accent.light ? NEUTRAL.light : NEUTRAL.dark) : shade(shades, hex, index));
  const color = { l: base(accent.light), d: base(accent.dark) };
  // Lit from above: a lighter step of the color at the top, a little deeper at the bottom. A press
  // takes the color flat and shades it from the top instead.
  const lit = { a: 180, s: [[0, { l: lighten(color.l, 0.055), d: lighten(color.d, 0.055) }], [1, { l: lighten(color.l, -0.035), d: lighten(color.d, -0.035) }]] as const };

  return (
    <Face $drop={!isGray && !isHeld} $gray={state === "disabled" ? "dead" : state === "behind" ? "behind" : undefined}
      style={{ fill: isGray ? undefined : color }}>
      {!isGray && !isHeld ? <Over style={{ grad: lit }} /> : undefined}
      {!isGray && !isHeld ? <Over $coat="rim" /> : undefined}
      {!isGray && isHeld ? <Over $coat="held" /> : undefined}
      {!isGray && isHeld ? <Over $coat="shaded" /> : undefined}
      {isNeutral ? <Sign kind={kind} size={12} />
        : state === "over" || state === "behindOver" || isHeld ? (
          <Ink>
            <Icon icon={GLYPHS[kind]} size={8} stroke={3.5} />
          </Ink>
        ) : undefined}
    </Face>
  );
};

/** One live button: its own press. */
const Button: FC<ButtonProps> = props => {
  const { shades, accent, kind, isActive, isOver } = props;
  const [isHeld, setIsHeld] = useState(false);
  const host = usePressable({
    label: kind,
    onTrack: e => setIsHeld(e.phase !== "up" && e.x >= 0 && e.y >= 0 && e.x <= e.w && e.y <= e.h),
  });
  const state: State = isHeld ? "pressed" : isOver ? (isActive ? "over" : "behindOver") : isActive ? "rest" : "behind";
  return (
    <Hit {...host} focusable={false}>
      <Disc shades={shades} accent={accent} kind={kind} state={state} />
    </Hit>
  );
};

const Lights: FC<LightsProps> = props => {
  const { shades, accent, isActive } = props;
  const [isOver, setIsOver] = useState(false);
  return (
    <Group onHoverChange={setIsOver} role="group" aria-label="Window Controls">
      {KINDS.map(kind => <Button key={kind} kind={kind} shades={shades} accent={accent} isActive={isActive} isOver={isOver} />)}
    </Group>
  );
};

/** A window with a toolbar: the unified layout, its bar 44 points. */
const ToolbarWindow: FC<SampleProps> = props => {
  const { shades, accent, isActive, onActivate } = props;
  return (
    <Shade $focus={isActive ? "active" : "inactive"} onPress={onActivate}>
      <Frame $layout="unified" inactive={!isActive}>
        <OnMaterial.Provider value={true}>
          <Bar $layout="unified">
            <Lights shades={shades} accent={accent} isActive={isActive} />
            <ToolbarSizeContext.Provider value="large">
              <ToolbarArea>
                <Toolbar label="Toolbar">
                  <ToolbarTitle title="Files" />
                  <ToolbarSpace />
                  <ToolbarGroup>
                    <IconButton icon={panelLeft} label="Toggle Sidebar" />
                  </ToolbarGroup>
                </Toolbar>
              </ToolbarArea>
            </ToolbarSizeContext.Provider>
          </Bar>
        </OnMaterial.Provider>
        <Card>
          {FILES.map((file, index) => (
            <Item key={file} $striped={index % 2 === 1}>
              <ItemText>{file}</ItemText>
            </Item>
          ))}
        </Card>
      </Frame>
    </Shade>
  );
};

/** A window with a plain title: the divided layout, its bar 38 points. */
const PlainWindow: FC<SampleProps> = props => {
  const { shades, accent, isActive, onActivate } = props;
  return (
    <Shade $focus={isActive ? "active" : "inactive"} onPress={onActivate}>
      <Frame $layout="plain" inactive={!isActive}>
        <Bar $layout="plain">
          <Lights shades={shades} accent={accent} isActive={isActive} />
          <WindowTitleRow title="Shopping" balance={64} controls="start" isInactive={!isActive} />
        </Bar>
        <Paper>
          {NOTE.map(line => <ItemText key={line}>{line}</ItemText>)}
        </Paper>
      </Frame>
    </Shade>
  );
};

/** Two windows, one in front. A click on the other brings it forward. */
const Desk: FC<DeskProps> = props => {
  const { shades, accent } = props;
  const [isPlainFront, setIsPlainFront] = useState(false);
  const plain = <PlainWindow shades={shades} accent={accent} isActive={isPlainFront} onActivate={() => setIsPlainFront(true)} />;
  const toolbar = <ToolbarWindow shades={shades} accent={accent} isActive={!isPlainFront} onActivate={() => setIsPlainFront(false)} />;
  return (
    <Wall>
      {isPlainFront ? (
        <>
          <Front key="toolbar">{toolbar}</Front>
          <Back key="plain">{plain}</Back>
        </>
      ) : (
        <>
          <Back key="plain">{plain}</Back>
          <Front key="toolbar">{toolbar}</Front>
        </>
      )}
    </Wall>
  );
};

/** The three buttons, still, in one state; a press is on the middle one. */
const Strip: FC<StripProps> = props => {
  const { shades, accent, state, isNeutral } = props;
  return (
    <Group>
      {KINDS.map((kind, index) => (
        <Hit key={kind}>
          <Disc shades={shades} accent={accent} kind={kind} state={state === "pressed" && index !== 1 ? "over" : state} isNeutral={isNeutral} />
        </Hit>
      ))}
    </Group>
  );
};

/** The sets down, the accents across. */
const Board: FC = () => (
  <Page>
    <Block>
      <Heading>In windows (move over the buttons, press them, click the window behind)</Heading>
      <Line>
        <SetName />
        {ACCENTS.map(accent => <Head key={accent.name}>{accent.name}</Head>)}
      </Line>
      {SETS.map(({ shades, name, note }) => (
        <Line key={shades}>
          <SetName>
            <Name>{name}</Name>
            <Note>{note}</Note>
          </SetName>
          {ACCENTS.map(accent => <Desk key={accent.name} shades={shades} accent={accent} />)}
        </Line>
      ))}
    </Block>

    <Block>
      <Heading>Rest, pointer over, pressed (the middle one), behind</Heading>
      <Line>
        <SetName />
        {ACCENTS.map(accent => <Head key={accent.name}>{accent.name}</Head>)}
      </Line>
      {SETS.map(({ shades, name }) => (
        <Line key={shades}>
          <SetName>
            <Name>{name}</Name>
          </SetName>
          {ACCENTS.map(accent => (
            <Cell key={accent.name}>
              {STATES.map(({ state }) => (
                <Swatch key={state} $ground="bar">
                  <Strip shades={shades} accent={accent} state={state} />
                </Swatch>
              ))}
            </Cell>
          ))}
        </Line>
      ))}
    </Block>

    <Block>
      <Heading>Four times larger</Heading>
      {SETS.map(({ shades, name }) => (
        <Line key={shades}>
          <SetName>
            <Name>{name}</Name>
          </SetName>
          {ACCENTS.map(accent => (
            <Zoomed key={accent.name}>
              <Enlarge>
                <Strip shades={shades} accent={accent} state="rest" />
              </Enlarge>
            </Zoomed>
          ))}
        </Line>
      ))}
    </Block>

    <Block>
      <Heading>Quick Look: gray, the signs always shown (the same in every set)</Heading>
      <Line>
        <Swatch $ground="bar">
          <Strip shades="today" accent={ACCENTS[0]!} state="rest" isNeutral />
        </Swatch>
        <Swatch $ground="chrome">
          <Strip shades="today" accent={ACCENTS[0]!} state="rest" isNeutral />
        </Swatch>
        <Swatch $ground="bar">
          <Strip shades="today" accent={ACCENTS[0]!} state="pressed" isNeutral />
        </Swatch>
      </Line>
    </Block>
  </Page>
);

//
// Entries.
//

export const WindowButtonDepth = entry("Window buttons: colors (compare)", () => (
  <Preview>
    <Board />
  </Preview>
), { group: "Components/Window", size: "content" });
