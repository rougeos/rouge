// A level as a bar the width of its place (T203's quick controls, after Android's brightness and
// volume bars), 36 pt tall. A press or a drag anywhere on it sets the level where the pointer is;
// from the keyboard it is a slider: the arrows move it by 5%, Home and End to its ends. Two looks
// are put to the owner (2026-12-21: "their style should unify with the overlays. So maybe have an
// sort of inverted overlay: the part of the overlay that was black is accent, and the white part
// is black or something"):
// - `overlay`: the system overlay's pill turned over: the pill in the accent where the overlay's
//   is black, the icon and the level's thin line in black where the overlay's are white, the
//   line's rest black at 20%, as the overlay's is white at 20%.
// - `bar`: the level filled in the accent from the start, ending in a round end, the icon in the
//   fill's start; the rest a fill on the black. (The first version ended its fill short of its
//   round end, which left a notch above and below the end: what looked broken.)
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import type { AdjustEvent, TrackEvent } from "@rouge-kit/react";
import type { Icon as IconData } from "@rouge-kit/icons";
import { Icon } from "@rouge-kit/components";

//
// Types.
//

export type LevelBarLook = "overlay" | "bar";

//
// Constants.
//

/** The bar's height, and the width of the round end (pt). */
const H = 36;

/** `overlay`: where the level's line starts and how much of the pill's end it leaves (pt): the
 *  pill's start padding, the icon and the gap after it; the end padding. */
const LINE_START = 14 + 16 + 12;
const LINE_END = 18;

/** A step of the arrows. */
const STEP = 0.05;

const clamp = (v: number) => Math.min(1, Math.max(0, v));

//
// Props.
//

interface LevelBarProps {
  /** The accessible name ("Volume", "Brightness"). */
  readonly label: string;
  readonly icon: IconData;
  /** From 0 to 1. */
  readonly value: number;
  readonly look: LevelBarLook;
  readonly testID: string;
  readonly onChange: (value: number) => void;
}

//
// Style.
//

const Bar = tiwi.view`
  relative
  w-full
  h-9
  rounded-full
  corner-continuous
  overflow-hidden

  focus-visible:ring-2
  ring-focus-ring

  ${{
    look: {
      overlay: `
        flex
        flex-row
        items-center
        gap-3
        ps-3.5
        pe-4.5
        bg-accent
        text-black
      `,
      bar: `
        bg-fill-2
      `,
    },
  }}
`;

// `bar`: the fill runs from the start cap's middle to the end cap's middle, so the caps and the
// straight part make one shape.
const Travel = tiwi.view`
  absolute
`;

const Fill = tiwi.view`
  absolute
  bg-accent
`;

const Cap = tiwi.view`
  absolute
  rounded-full
  corner-continuous
  bg-accent
`;

const Glyph = tiwi.view`
  absolute
  flex
  items-center
  justify-center
  text-accent-ink
`;

// `overlay`: the thin line, as the overlay's.
const Line = tiwi.view`
  relative
  grow
  h-1
  rounded-full
  bg-black/20
`;

const LineFill = tiwi.view`
  absolute
  h-1
  rounded-full
  bg-black
`;

const Catcher = tiwi.view`
  absolute
  inset-0
`;

//
// Component.
//

export const LevelBar: FC<LevelBarProps> = props => {
  const { label, icon, value, look, testID, onChange } = props;
  const t = clamp(value);
  const set = (v: number) => {
    const n = clamp(Math.round(v * 100) / 100);
    if (n !== t) {
      onChange(n);
    }
  };
  // The pointer's place along the level's travel is the level.
  const onTrack = (e: TrackEvent) => {
    if (!e.canceled) {
      set(look === "overlay" ? (e.x - LINE_START) / Math.max(1, e.w - LINE_START - LINE_END) : (e.x - H / 2) / Math.max(1, e.w - H));
    }
  };
  const onAdjust = (e: AdjustEvent) => {
    if (e.limit) {
      set(e.limit === "min" ? 0 : 1);
    } else if (e.value != null) {
      set(e.value);
    } else if (e.step) {
      set(t + e.step * STEP);
    }
  };

  return (
    <Bar role="slider" aria-label={label} range={{ v: t, min: 0, max: 1, step: STEP }} onAdjust={onAdjust} testID={testID} $look={look}>
      {look === "overlay" ? (
        <>
          <Icon icon={icon} size={16} stroke={2} />
          <Line role="none">
            <LineFill role="none" style={{ abs: [0, 0], w: `${t * 100}%` }} testID={`${testID}-fill`} />
          </Line>
        </>
      ) : (
        <>
          <Cap role="none" style={{ abs: [0, 0], w: H, h: H }} />
          <Travel role="none" style={{ abs: [H / 2, 0, H / 2, 0] }}>
            <Fill role="none" style={{ abs: [0, 0], w: `${t * 100}%`, h: H }} testID={`${testID}-fill`} />
          </Travel>
          <Travel role="none" style={{ abs: [0, 0, H, 0] }}>
            <Cap role="none" style={{ abs: [`${t * 100}%`, 0], w: H, h: H }} />
          </Travel>
          <Glyph role="none" style={{ abs: [0, 0], w: H, h: H }}>
            <Icon icon={icon} size={16} stroke={2} />
          </Glyph>
        </>
      )}
      <Catcher role="none" onTrack={onTrack} testID={`${testID}-track`} />
    </Bar>
  );
};
