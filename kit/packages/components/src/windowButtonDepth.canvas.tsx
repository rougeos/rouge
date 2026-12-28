// Window buttons: some depth without the border, and a better hover (T2306). The owner: "I want to
// rework the look of the traffic lights. The border looks bad. I'd like to give them a bit more of
// a 3D effect and better hover state." Drawn here only: the buttons and the frames are copies, and
// the library's do not change before the choice. Colors written out here get a token if they stay.
import { useState, type FC, type ReactNode } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { panelLeft, plus, x, minus, type Icon as IconData } from "@rouge-kit/icons";
import { accentInk } from "./accent-ink.ts";
import { Column } from "./column.tsx";
import { Icon } from "./icon.tsx";
import { IconButton } from "./iconButton.tsx";
import { OnMaterial } from "./material-context.ts";
import { Preview } from "./preview.tsx";
import { Row } from "./row.tsx";
import { ToolbarSizeContext } from "./scale.ts";
import { SearchField } from "./searchField.tsx";
import { SegmentedControl } from "./segmentedControl.tsx";
import { Toolbar, ToolbarSpace, ToolbarTitle } from "./toolbar.tsx";
import { ToolbarGroup } from "./toolbarGroup.tsx";
import { usePressable } from "./usePressable.ts";
import { WindowTitleRow } from "./windowTitleRow.tsx";

//
// Types.
//

type Look = "today" | "lit" | "set" | "keycap";
type Hover = "today" | "crisp" | "lights" | "rises";
type Kind = "close" | "minimize" | "zoom";
/** What one button shows: `over` the pointer on the group, `mine` on this one too. */
type State = "rest" | "over" | "mine" | "pressed" | "behind" | "behindOver" | "disabled";

interface Accent {
  readonly name: string;
  readonly light: string;
  readonly dark: string;
}

//
// Constants.
//

const KINDS: readonly Kind[] = ["close", "minimize", "zoom"];
const STROKE = 1.5;
const TODAY_GLYPHS = { close: x, minimize: minus, zoom: plus } as const;

const LOOKS: readonly { readonly look: Look; readonly name: string; readonly note: string }[] = [
  { look: "today", name: "Today", note: "Flat, with a half-point border." },
  { look: "lit", name: "A · Lit", note: "Light from above and a short soft shadow." },
  { look: "set", name: "B · Set in", note: "Sunk into the bar: shaded at the top, the bar catching light below." },
  { look: "keycap", name: "C · Keycap", note: "A crisp lip along the bottom. A press takes it down." },
];

const HOVERS: readonly { readonly way: Hover; readonly name: string; readonly note: string }[] = [
  { way: "today", name: "Today", note: "Three signs, scaled-down icons, the same whichever button the pointer is on." },
  { way: "crisp", name: "1 · Sharper signs", note: "New signs drawn for this size. All three the same." },
  { way: "lights", name: "2 · Yours lights up", note: "The other two signs are faint; yours is full and its button brighter." },
  { way: "rises", name: "3 · Yours rises", note: "As 2, and the button under the pointer grows a little (at once with Reduce Motion)." },
];

const DEFAULT_ACCENT: Accent = { name: "Yellow (default)", light: "#f0b100", dark: "#d08700" };
const ACCENTS: readonly Accent[] = [
  DEFAULT_ACCENT,
  { name: "Orange", light: "#f97316", dark: "#ea580c" },
  { name: "Red", light: "#ef4444", dark: "#dc2626" },
  { name: "Pink", light: "#ec4899", dark: "#db2777" },
  { name: "Purple", light: "#8b5cf6", dark: "#7c3aed" },
  { name: "Blue", light: "#3b82f6", dark: "#2563eb" },
  { name: "Teal", light: "#14b8a6", dark: "#0d9488" },
  { name: "Green", light: "#22c55e", dark: "#16a34a" },
  { name: "Graphite", light: "#737373", dark: "#737373" },
  { name: "Pale lime", light: "#d9f99d", dark: "#d9f99d" },
  { name: "Deep navy", light: "#1e3a8a", dark: "#1e3a8a" },
];

const STATES: readonly { readonly state: State; readonly name: string }[] = [
  { state: "rest", name: "Rest" },
  { state: "over", name: "Pointer on the group" },
  { state: "mine", name: "On this one" },
  { state: "pressed", name: "Pressed" },
  { state: "behind", name: "Behind" },
  { state: "behindOver", name: "Behind, pointer on it" },
  { state: "disabled", name: "Disabled" },
];

const FILES = ["Invoices", "Photos from the coast", "Recipes", "Trip plan.md", "Budget 2027.ods"];
const NOTE = ["Saturday market", "Apples, a loaf, two lemons.", "Ask about the honey stall.", "Back before noon."];

//
// Props.
//

interface SignProps {
  readonly kind: Kind;
  readonly size: number;
  /** Whether the sign is white: the accent is too deep for a dark one. */
  readonly isLightInk: boolean;
  readonly isFaint: boolean;
}

interface DiscProps {
  readonly look: Look;
  readonly way: Hover;
  readonly kind: Kind;
  readonly state: State;
  /** Gray, with the signs always shown: Quick Look's (T650). */
  readonly isNeutral?: boolean;
  readonly accent?: Accent;
  /** The disc's diameter in points; the hit square is 8 more. */
  readonly size?: number;
}

interface LightsProps {
  readonly look: Look;
  readonly way: Hover;
  readonly isActive: boolean;
  readonly accent?: Accent;
  readonly size?: number;
}

interface ButtonProps extends LightsProps {
  readonly kind: Kind;
  readonly isOver: boolean;
  readonly isMine: boolean;
  readonly onMine: (isMine: boolean) => void;
}

interface SampleProps {
  readonly look: Look;
  readonly way: Hover;
  readonly isActive: boolean;
  readonly onActivate: () => void;
}

interface DeskProps {
  readonly look: Look;
  readonly way: Hover;
  readonly name: string;
  readonly note: string;
}

interface StripProps {
  readonly look: Look;
  readonly way: Hover;
  readonly accent?: Accent;
  readonly size?: number;
  readonly isNeutral?: boolean;
  readonly state: State;
}

interface CaptionedProps {
  readonly name: string;
  readonly children: ReactNode;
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

const Wrap = tiwi.view`
  flex
  flex-row
  flex-wrap
  gap-6
  w-[940px]
`;

const Across = tiwi(Row)`
  gap-4
  items-start
`;

const Line = tiwi(Row)`
  gap-3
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

const RowName = tiwi.text`
  w-40
  text-xs
  text-secondary
`;

const Cell = tiwi.view`
  w-28
  items-center
  justify-center
  h-7
`;

const HeadCell = tiwi.text`
  w-28
  text-xs
  text-secondary
  text-center
  whitespace-normal
`;

const DeskBox = tiwi(Column)`
  w-[458px]
  gap-1
`;

const Wall = tiwi.view`
  relative
  w-[458px]
  h-[262px]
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
  left-4
  top-4
`;

const Front = tiwi.view`
  absolute
  left-16
  top-20
`;

const Shade = tiwi.view`
  w-[378px]
  h-[166px]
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

const Group = tiwi.view`
  flex
  flex-row
  items-center
  shrink-0
  -mx-1
`;

const ToolbarArea = tiwi.view`
  flex
  flex-row
  items-center
  flex-1
  min-w-0
  h-full
`;

const SearchBox = tiwi.view`
  w-32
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
`;

const Stack = tiwi.view`
  relative

  ${{
    rise: {
      grown: `
        scale-[1.17]
        transition
      `,
      still: "transition",
    },
  }}
`;

// The disc's box: the shadow outside it and the color. What is drawn on it lies over it.
const Face = tiwi.view`
  items-center
  justify-center
  rounded-full

  ${{
    drop: {
      none: "",
      lit: `
        shadow-[0_0.5px_1.5px_rgb(0_0_0/0.32)]
        dark:shadow-[0_0.5px_1.5px_rgb(0_0_0/0.55)]
      `,
      litUp: `
        shadow-[0_1px_2.5px_rgb(0_0_0/0.35)]
        dark:shadow-[0_1px_2.5px_rgb(0_0_0/0.6)]
      `,
      set: `
        shadow-[0_0.75px_0_rgb(255_255_255/0.85)]
        dark:shadow-[0_0.75px_0_rgb(255_255_255/0.16)]
      `,
      keycap: "",
    },
    lowered: "translate-y-px",
    gray: {
      behind: "bg-fill-4",
      dead: "bg-fill-3",
    },
  }}
`;

// The keycap's lip: the disc's color, darkened, one point lower than the cap.
const Lip = tiwi.view`
  absolute
  left-0
  top-px
  rounded-full
  shadow-[0_0.5px_1px_rgb(0_0_0/0.28)]
  dark:shadow-[0_0.5px_1px_rgb(0_0_0/0.55)]
`;

// Lies over the disc: the black steps, the light and the inner edges.
const Over = tiwi.view`
  absolute
  inset-0
  rounded-full

  ${{
    coat: {
      stepOne: "bg-black/18",
      stepTwo: "bg-black/34",
      held: "bg-black/16",
      todayHeld: "bg-black/30",
      bright: "bg-white/12",
      hairline: `
        border-hairline
        border-line-2
      `,
      litRim: `
        shadow-[inset_0_0.5px_0_rgb(255_255_255/0.18),inset_0_-0.5px_0.5px_rgb(0_0_0/0.24),inset_0_0_0_0.5px_rgb(0_0_0/0.08)]
        dark:shadow-[inset_0_0.5px_0_rgb(255_255_255/0.24),inset_0_-0.5px_0.5px_rgb(0_0_0/0.3)]
      `,
      litHeld: `
        bg-linear-to-b
        from-[rgb(0_0_0/0.16)]
        to-[rgb(255_255_255/0.06)]
        shadow-[inset_0_1px_1.5px_rgb(0_0_0/0.3)]
      `,
      setSheen: `
        bg-linear-to-b
        from-[rgb(0_0_0/0.12)]
        to-[rgb(255_255_255/0.12)]
      `,
      setRim: `
        shadow-[inset_0_1px_1.5px_rgb(0_0_0/0.34),inset_0_-0.5px_0_rgb(255_255_255/0.3),inset_0_0_0_0.5px_rgb(0_0_0/0.12)]
        dark:shadow-[inset_0_1px_1.5px_rgb(0_0_0/0.5),inset_0_-0.5px_0_rgb(255_255_255/0.25)]
      `,
      setHeld: `
        shadow-[inset_0_1.5px_2.5px_rgb(0_0_0/0.55),inset_0_0_0_0.5px_rgb(0_0_0/0.15)]
      `,
      keycapRim: `
        shadow-[inset_0_0.5px_0_rgb(255_255_255/0.22),inset_0_0_0_0.5px_rgb(0_0_0/0.06)]
      `,
      keycapHeld: `
        shadow-[inset_0_0.5px_1px_rgb(0_0_0/0.3),inset_0_0_0_0.5px_rgb(0_0_0/0.08)]
      `,
      keycapLip: "bg-black/36",
    },
  }}
`;

const SignBox = tiwi.view`
  ${{
    ink: {
      dark: "text-black/65",
      darkFaint: "text-black/32",
      light: "text-white/95",
      lightFaint: "text-white/45",
    },
  }}
`;

const Swatch = tiwi.view`
  flex
  flex-row
  items-center
  gap-1
  px-2
  py-1
  rounded-lg

  ${{
    ground: {
      bar: "bg-surface-2",
      chrome: "bg-chrome",
      material: "bg-material",
    },
  }}
`;

const Glass = tiwi.view`
  p-1
  rounded-xl
  corner-continuous
  bg-linear-to-r
  from-[#3b82f6]
  via-[#a855f7]
  to-[#f59e0b]
`;

const Zoomed = tiwi.view`
  w-[420px]
  h-[132px]
  items-center
  justify-center
  rounded-xl
  corner-continuous
  overflow-hidden

  ${{
    ground: {
      bar: "bg-surface-2",
      chrome: "bg-chrome",
    },
  }}
`;

const Enlarge = tiwi.view`
  flex
  flex-row
  scale-[6]
`;

//
// Component.
//

/** `hex` under black at `amount`, as the steps of the other looks are drawn. */
function darken(hex: string, amount: number) {
  return "#" + [1, 3, 5].map(i => Math.round(parseInt(hex.slice(i, i + 2), 16) * (1 - amount)).toString(16).padStart(2, "0")).join("");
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
  const { kind, size, isLightInk, isFaint } = props;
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
    <SignBox $ink={`${isLightInk ? "light" : "dark"}${isFaint ? "Faint" : ""}`}>
      <Icon icon={icon} size={size} />
    </SignBox>
  );
};

const Disc: FC<DiscProps> = props => {
  const { look, way, kind, state, isNeutral, accent = DEFAULT_ACCENT, size = 12 } = props;
  const isGray = state === "behind" || state === "disabled";
  const isHeld = state === "pressed";
  const isMine = state === "mine" || isHeld;
  const isOver = isMine || state === "over" || state === "behindOver";
  const hasDepth = look !== "today" && !isGray;
  const fill = isGray ? undefined
    : isNeutral ? { l: "#d1d1d6", d: "#68686e" }
    : { l: accent.light, d: accent.dark };
  const isLightInk = !isNeutral && accentInk(accent.light) === "#ffffff";
  const step = isGray || isNeutral || kind === "close" ? undefined : kind === "minimize" ? "stepOne" : "stepTwo";
  const picks = way === "lights" || way === "rises";
  // Lit paints the disc in its own color: a lighter step at the top, a little deeper at the bottom.
  // The pointed one gives up its step and is lighter still.
  const isTinted = hasDepth && look === "lit" && !isHeld;
  const isBright = picks && state === "mine";
  const darkening = isBright || kind === "close" ? 0 : kind === "minimize" ? 0.18 : 0.34;
  const raise = isBright ? 0.11 : 0.055;
  const lit = (hex: string, by: number) => isNeutral ? lighten(hex === accent.light ? "#d1d1d6" : "#68686e", by) : lighten(darken(hex, darkening), by);
  const hasSign = state !== "disabled" && (isOver || !!isNeutral);
  const drop = !hasDepth || (isHeld && look !== "set") ? "none"
    : look === "lit" && isMine && way === "rises" ? "litUp"
    : (look as Exclude<Look, "today">);
  const rise = way !== "rises" ? undefined : state === "mine" ? "grown" : "still";

  return (
    <Stack $rise={rise}>
      {hasDepth && look === "keycap" ? (
        <Lip style={{ w: size, h: size, fill }}>
          {step ? <Over $coat={step} /> : undefined}
          <Over $coat="keycapLip" />
        </Lip>
      ) : undefined}
    <Face $drop={drop} $lowered={isHeld && look === "keycap"} style={{ w: size, h: size, fill }} $gray={state === "disabled" ? "dead" : state === "behind" ? "behind" : undefined}>
      {step && !isTinted && !(hasDepth && picks && state === "mine") ? <Over $coat={step} /> : undefined}
      {hasDepth && look !== "lit" && picks && state === "mine" ? <Over $coat="bright" /> : undefined}
      {isTinted ? <Over style={{ grad: { a: 180, s: [[0, { l: lit(accent.light, raise), d: lit(accent.dark, raise) }], [1, { l: lit(accent.light, -0.035), d: lit(accent.dark, -0.035) }]] } }} /> : undefined}
      {hasDepth && look === "lit" && isHeld ? <Over $coat="litHeld" /> : undefined}
      {hasDepth && look === "set" ? <Over $coat="setSheen" /> : undefined}
      {hasDepth && isHeld ? <Over $coat="held" /> : undefined}
      {hasDepth && look === "lit" && !isHeld ? <Over $coat="litRim" /> : undefined}
      {hasDepth && look === "set" ? <Over $coat={isHeld ? "setHeld" : "setRim"} /> : undefined}
      {hasDepth && look === "keycap" ? <Over $coat={isHeld ? "keycapHeld" : "keycapRim"} /> : undefined}
      {look === "today" && !isGray && isHeld ? <Over $coat="todayHeld" /> : undefined}
      {look === "today" ? <Over $coat="hairline" /> : undefined}
      {hasSign && way === "today" ? (
        <SignBox $ink={isLightInk ? "light" : "dark"}>
          <Icon icon={TODAY_GLYPHS[kind]} size={(size * 2) / 3} stroke={3.5} />
        </SignBox>
      ) : undefined}
      {hasSign && way !== "today" ? <Sign kind={kind} size={size} isLightInk={isLightInk} isFaint={picks && !isMine && !isNeutral} /> : undefined}
    </Face>
    </Stack>
  );
};

/** One live button: its own press and whether the pointer is on it. */
const Button: FC<ButtonProps> = props => {
  const { look, way, kind, isActive, accent, size = 12, isOver, isMine, onMine } = props;
  const [isHeld, setIsHeld] = useState(false);
  const host = usePressable({
    label: kind,
    onTrack: e => setIsHeld(e.phase !== "up" && e.x >= 0 && e.y >= 0 && e.x <= e.w && e.y <= e.h),
  });
  const state: State = isHeld ? "pressed" : isMine ? "mine" : isOver ? (isActive ? "over" : "behindOver") : isActive ? "rest" : "behind";
  return (
    <Hit {...host} focusable={false} onHoverChange={onMine} style={{ w: size + 8, h: size + 8 }}>
      <Disc look={look} way={way} kind={kind} state={state} accent={accent} size={size} />
    </Hit>
  );
};

const Lights: FC<LightsProps> = props => {
  const { look, way, isActive, accent, size } = props;
  const [isOver, setIsOver] = useState(false);
  const [mine, setMine] = useState<Kind>();
  return (
    <Group onHoverChange={setIsOver} role="group" aria-label="Window Controls">
      {KINDS.map(kind => (
        <Button key={kind} kind={kind} look={look} way={way} isActive={isActive} accent={accent} size={size} isOver={isOver || !!mine}
          isMine={mine === kind} onMine={is => setMine(current => (is ? kind : current === kind ? undefined : current))} />
      ))}
    </Group>
  );
};

/** A window with a toolbar: the unified layout, its bar 44 points. */
const ToolbarWindow: FC<SampleProps> = props => {
  const { look, way, isActive, onActivate } = props;
  return (
    <Shade $focus={isActive ? "active" : "inactive"} onPress={onActivate}>
      <Frame $layout="unified" inactive={!isActive}>
        <OnMaterial.Provider value={true}>
          <Bar $layout="unified">
            <Lights look={look} way={way} isActive={isActive} />
            <ToolbarSizeContext.Provider value="large">
              <ToolbarArea>
                <Toolbar label="Toolbar">
                  <ToolbarTitle title="Documents" />
                  <ToolbarSpace />
                  <ToolbarGroup>
                    <IconButton icon={panelLeft} label="Toggle Sidebar" />
                  </ToolbarGroup>
                  <SearchBox>
                    <SearchField label="Search" />
                  </SearchBox>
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
  const { look, way, isActive, onActivate } = props;
  return (
    <Shade $focus={isActive ? "active" : "inactive"} onPress={onActivate}>
      <Frame $layout="plain" inactive={!isActive}>
        <Bar $layout="plain">
          <Lights look={look} way={way} isActive={isActive} />
          <WindowTitleRow title="Shopping" balance={64} controls="start" isInactive={!isActive} />
        </Bar>
        <Paper>
          {NOTE.map(line => <ItemText key={line}>{line}</ItemText>)}
        </Paper>
      </Frame>
    </Shade>
  );
};

/** Two windows of one look, one in front. A click on the other brings it forward. */
const Desk: FC<DeskProps> = props => {
  const { look, way, name, note } = props;
  const [isPlainFront, setIsPlainFront] = useState(false);
  const plain = <PlainWindow look={look} way={way} isActive={isPlainFront} onActivate={() => setIsPlainFront(true)} />;
  const toolbar = <ToolbarWindow look={look} way={way} isActive={!isPlainFront} onActivate={() => setIsPlainFront(false)} />;
  return (
    <DeskBox>
      <Name>{name}</Name>
      <Note>{note}</Note>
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
    </DeskBox>
  );
};

/** The three buttons, still, in one state. */
const Strip: FC<StripProps> = props => {
  const { look, way, accent, size = 12, isNeutral, state } = props;
  // The pointer is on the middle one; a disabled one stands among live ones.
  const of = (index: number): State =>
    state === "mine" || state === "pressed" ? (index === 1 ? state : "over")
    : state === "disabled" ? (index === 1 ? "disabled" : "rest")
    : state;
  return (
    <Group>
      {KINDS.map((kind, index) => (
        <Hit key={kind} style={{ w: size + 8, h: size + 8 }}>
          <Disc look={look} way={way} kind={kind} state={of(index)} accent={accent} size={size} isNeutral={isNeutral} />
        </Hit>
      ))}
    </Group>
  );
};

const Captioned: FC<CaptionedProps> = props => {
  const { name, children } = props;
  return (
    <Line>
      <RowName>{name}</RowName>
      {children}
    </Line>
  );
};

/** The whole entry: the hover chosen at the top applies to the windows and the look's rows. */
const Board: FC = () => {
  const [chosen, setChosen] = useState<Hover>("lights");
  const of = (look: Look): Hover => (look === "today" ? "today" : chosen);
  return (
    <Page>
      <Block>
        <Heading>Move the pointer over the buttons, press them, click the window behind</Heading>
        <Line>
          <Note>Hover in the new looks:</Note>
          <SegmentedControl label="Hover" value={chosen} onChange={setChosen}
            options={HOVERS.filter(h => h.way !== "today").map(h => ({ value: h.way, label: h.name }))} />
        </Line>
        <Wrap>
          {LOOKS.map(({ look, name, note }) => <Desk key={look} look={look} way={of(look)} name={name} note={note} />)}
        </Wrap>
      </Block>

      <Block>
        <Heading>The hover, on the same body (A)</Heading>
        <Line>
          <RowName />
          {STATES.slice(0, 4).map(s => <HeadCell key={s.state}>{s.name}</HeadCell>)}
          <HeadCell>Move over it</HeadCell>
        </Line>
        {HOVERS.map(({ way: h, name }) => (
          <Captioned key={h} name={name}>
            {STATES.slice(0, 4).map(s => (
              <Cell key={s.state}>
                <Strip look={h === "today" ? "today" : "lit"} way={h} state={s.state} />
              </Cell>
            ))}
            <Cell>
              <Lights look={h === "today" ? "today" : "lit"} way={h} isActive />
            </Cell>
          </Captioned>
        ))}
        {HOVERS.map(({ way: h, name, note }) => <Note key={h}>{`${name}: ${note}`}</Note>)}
      </Block>

      <Block>
        <Heading>Every state</Heading>
        <Line>
          <RowName />
          {STATES.map(s => <HeadCell key={s.state}>{s.name}</HeadCell>)}
        </Line>
        {LOOKS.map(({ look, name }) => (
          <Captioned key={look} name={name}>
            {STATES.map(s => (
              <Cell key={s.state}>
                <Strip look={look} way={of(look)} state={s.state} />
              </Cell>
            ))}
          </Captioned>
        ))}
      </Block>

      <Block>
        <Heading>12 points (today's size), 13 and 14</Heading>
        <Line>
          <RowName />
          {[12, 13, 14].map(size => <HeadCell key={size}>{`${size} pt`}</HeadCell>)}
        </Line>
        {LOOKS.map(({ look, name }) => (
          <Captioned key={look} name={name}>
            {[12, 13, 14].map(size => (
              <Cell key={size}>
                <Strip look={look} way={of(look)} state="mine" size={size} />
              </Cell>
            ))}
          </Captioned>
        ))}
      </Block>

      <Block>
        <Heading>Every accent, on the plain bar, the window's gray and the material</Heading>
        <Across>
          {LOOKS.map(({ look, name }) => (
            <Column key={look}>
              <Name>{name}</Name>
              {ACCENTS.map(accent => (
                <Line key={accent.name}>
                  <Swatch $ground="bar">
                    <Strip look={look} way={of(look)} state="rest" accent={accent} />
                  </Swatch>
                  <Swatch $ground="chrome">
                    <Strip look={look} way={of(look)} state="rest" accent={accent} />
                  </Swatch>
                  <Glass>
                    <Swatch $ground="material">
                      <Strip look={look} way={of(look)} state="rest" accent={accent} />
                    </Swatch>
                  </Glass>
                </Line>
              ))}
            </Column>
          ))}
        </Across>
        <Note>{`From the top: ${ACCENTS.map(a => a.name).join(", ")}.`}</Note>
        <Line>
          <Note>With the signs:</Note>
          {ACCENTS.map(accent => (
            <Swatch key={accent.name} $ground="bar">
              <Strip look="lit" way={of("lit")} state="mine" accent={accent} />
            </Swatch>
          ))}
        </Line>
      </Block>

      <Block>
        <Heading>Neutral (Quick Look): gray, the signs always shown</Heading>
        {LOOKS.map(({ look, name }) => (
          <Captioned key={look} name={name}>
            <Swatch $ground="bar">
              <Strip look={look} way={of(look)} state="rest" isNeutral />
            </Swatch>
            <Swatch $ground="chrome">
              <Strip look={look} way={of(look)} state="mine" isNeutral />
            </Swatch>
            <Swatch $ground="bar">
              <Strip look={look} way={of(look)} state="pressed" isNeutral />
            </Swatch>
          </Captioned>
        ))}
      </Block>

      <Block>
        <Heading>Six times larger, to judge the drawing (rest; pointer on the middle one)</Heading>
        {LOOKS.map(({ look, name }) => (
          <Column key={look}>
            <Name>{name}</Name>
            <Across>
              <Zoomed $ground="bar">
                <Enlarge>
                  <Strip look={look} way={of(look)} state="rest" />
                </Enlarge>
              </Zoomed>
              <Zoomed $ground="chrome">
                <Enlarge>
                  <Strip look={look} way={of(look)} state="mine" />
                </Enlarge>
              </Zoomed>
            </Across>
          </Column>
        ))}
      </Block>
    </Page>
  );
};

//
// Entries.
//

export const WindowButtonDepth = entry("Window buttons: depth and hover (compare)", () => (
  <Preview>
    <Board />
  </Preview>
), { group: "Components/Window", size: "content" });
