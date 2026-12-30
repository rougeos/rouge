// The password's field on the lock screen, today's beside four transparent ones (T2742; the owner,
// 2026-12-29, asked for "a different transparent style"). The first entry has them side by side; then
// each on the whole screen; then each in every state over every background. The dark, bright and busy
// pictures are drawn for this comparison; the shipped screen has the gold.
import type { FC } from "react";
import { entry, knob, useKnobs } from "@rouge-kit/canvas";
import { Column, Row } from "@rouge-kit/components";
import type { FieldLookKind } from "@rouge-kit/lock-look";
import { tiwi } from "@rouge-kit/style";
import { H, LockFieldScreen, PROMPT_TOP, W, type FieldBackground, type FieldState } from "./lockFieldScreen.tsx";

//
// Constants.
//

const GROUP = "Prototypes/Lock field (T2742)";

const LOOKS: readonly { readonly kind: FieldLookKind; readonly name: string }[] = [
  { kind: "today", name: "A: today" },
  { kind: "glass", name: "B: clear glass, a hairline" },
  { kind: "tint", name: "C: soft dark tint" },
  { kind: "material", name: "D: the bar's material" },
  { kind: "line", name: "E: a line under the text" },
];
const BACKGROUNDS: readonly FieldBackground[] = ["gold", "dark", "bright", "busy"];
const STATES: readonly FieldState[] = ["empty", "typed", "checking", "refused", "capsLock"];
/** Shown a second time as with increased contrast. */
const STRONG_STATES: readonly FieldState[] = ["empty", "typed", "refused"];
const STATE_NAMES: Record<FieldState, string> = { empty: "Empty", typed: "Typed", checking: "Being checked", refused: "Refused", capsLock: "A hint under it (Caps Lock)" };

/** The part of the screen that a cell shows: the field and the line under it. */
const CELL = { w: 320, h: 80, top: PROMPT_TOP + 140 };
const SHEET_W = 4 * CELL.w + 192 + 4 * 8 + 16;

//
// Props.
//

interface CellProps {
  readonly look: FieldLookKind;
  readonly background: FieldBackground;
  readonly state: FieldState;
  readonly isOpaque: boolean;
  readonly isStrong: boolean;
}

interface SheetProps {
  /** The rows: one look in every state, or every look in one state. */
  readonly look: FieldLookKind | undefined;
  /** Opens as with increased contrast. */
  readonly isStrong?: boolean;
}

//
// Style.
//

const Sheet = tiwi(Column)`
  gap-2
  p-2
`;

const Line = tiwi(Row)`
  items-center
  gap-2
`;

const Name = tiwi.text`
  w-48
  text-xs
  font-medium
  text-primary
`;

const Head = tiwi.text`
  w-[320px]
  text-xs
  text-secondary
`;

const Cell = tiwi.view`
  relative
  overflow-hidden
  bg-black
`;

const Offset = tiwi.view`
  absolute
`;

//
// Component.
//

const Crop: FC<CellProps> = props => {
  const { look, background, state, isOpaque, isStrong } = props;

  // `abs`: start, top, end, bottom.
  return (
    <Cell role="none" style={{ w: CELL.w, h: CELL.h }}>
      <Offset role="none" style={{ abs: [-(W - CELL.w) / 2, -CELL.top, null, null], w: W, h: H }}>
        <LockFieldScreen look={look} background={background} state={state} isOpaque={isOpaque} isStrong={isStrong} />
      </Offset>
    </Cell>
  );
};

const Grid: FC<SheetProps> = props => {
  const { look, isStrong = false } = props;
  const k = useKnobs({
    state: knob<string>("typed", STATES),
    reducedTransparency: knob<boolean>(false),
    increasedContrast: knob<boolean>(isStrong),
  });
  const rows = look === undefined
    ? LOOKS.map(l => ({ name: l.name, look: l.kind, state: k.state as FieldState, isStrong: undefined as boolean | undefined }))
    : [
      ...STATES.map(state => ({ name: STATE_NAMES[state], look, state, isStrong: undefined as boolean | undefined })),
      ...STRONG_STATES.map(state => ({ name: `More contrast: ${STATE_NAMES[state].toLowerCase()}`, look, state, isStrong: true })),
    ];

  return (
    <Sheet role="none">
      <Line role="none">
        <Name role="none">{look === undefined ? STATE_NAMES[k.state as FieldState] : ""}</Name>
        {["Gold", "Dark picture", "Bright picture", "Busy picture"].map(b => <Head key={b} role="none">{b}</Head>)}
      </Line>
      {rows.map(row => (
        <Line key={row.name} role="none">
          <Name role="none">{row.name}</Name>
          {BACKGROUNDS.map(b => <Crop key={b} look={row.look} background={b} state={row.state} isOpaque={k.reducedTransparency} isStrong={row.isStrong ?? k.increasedContrast} />)}
        </Line>
      ))}
    </Sheet>
  );
};

const Live: FC<{ readonly look: FieldLookKind }> = props => {
  const { look } = props;
  const k = useKnobs({
    background: knob<string>("gold", BACKGROUNDS),
    state: knob<string>("typed", STATES),
    reducedTransparency: knob<boolean>(false),
    increasedContrast: knob<boolean>(false),
  });

  return <LockFieldScreen look={look} background={k.background as FieldBackground} state={k.state as FieldState} isOpaque={k.reducedTransparency} isStrong={k.increasedContrast} />;
};

//
// Entries.
//

const sheet = (rows: number) => ({ group: GROUP, size: [SHEET_W, 40 + rows * (CELL.h + 8)] as [number, number], padding: 0, background: "window" as const });
const SHEET = sheet(LOOKS.length);
const STATE_SHEET = sheet(STATES.length + STRONG_STATES.length);
const SCREEN = { group: GROUP, size: [W, H] as [number, number], padding: 0 };

export const SideBySide = entry("Lock field: side by side", () => <Grid look={undefined} />, SHEET);

export const Today = entry("Lock field A: today", () => <Live look="today" />, SCREEN);
export const Glass = entry("Lock field B: clear glass", () => <Live look="glass" />, SCREEN);
export const Tint = entry("Lock field C: soft dark tint", () => <Live look="tint" />, SCREEN);
export const Material = entry("Lock field D: the bar's material", () => <Live look="material" />, SCREEN);
export const LineOnly = entry("Lock field E: a line", () => <Live look="line" />, SCREEN);

export const StrongSideBySide = entry("Lock field: side by side, more contrast", () => <Grid look={undefined} isStrong />, SHEET);

export const TodayStates = entry("Lock field: states, A today", () => <Grid look="today" />, STATE_SHEET);
export const GlassStates = entry("Lock field: states, B clear glass", () => <Grid look="glass" />, STATE_SHEET);
export const TintStates = entry("Lock field: states, C soft dark tint", () => <Grid look="tint" />, STATE_SHEET);
export const MaterialStates = entry("Lock field: states, D bar's material", () => <Grid look="material" />, STATE_SHEET);
export const LineStates = entry("Lock field: states, E line", () => <Grid look="line" />, STATE_SHEET);
