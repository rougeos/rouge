// A level as a bar the width of its place (T203's quick controls, after Android's brightness and
// volume bars): a rounded bar 36 pt tall, the level filled in the accent from its start, with a
// rounded end, and the icon inside the fill at the start, so the fill is never shorter than the
// icon's circle. A press or a drag anywhere on it sets the level where the pointer is; from the
// keyboard it is a slider: the arrows move it by 5%, Home and End to its ends. It is drawn in the
// appearance it is in; on the column on black, the dark one.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import type { AdjustEvent, TrackEvent } from "@rouge-kit/react";
import type { Icon as IconData } from "@rouge-kit/icons";
import { Icon } from "@rouge-kit/components";

//
// Constants.
//

/** The bar's height, and the width of the icon's circle at its start (pt). */
const H = 36;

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
  bg-fill-2

  focus-visible:ring-2
  ring-focus-ring
`;

// The fill's straight part runs over the bar less one circle; its rounded end is a circle placed
// where the straight part ends.
const Travel = tiwi.view`
  absolute
`;

const Fill = tiwi.view`
  absolute
  bg-accent
`;

const End = tiwi.view`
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

const Catcher = tiwi.view`
  absolute
  inset-0
`;

//
// Component.
//

export const LevelBar: FC<LevelBarProps> = props => {
  const { label, icon, value, testID, onChange } = props;
  const t = clamp(value);
  const set = (v: number) => {
    const n = clamp(Math.round(v * 100) / 100);
    if (n !== t) {
      onChange(n);
    }
  };
  // The pointer's place, with the circle's half at each end, is the level.
  const onTrack = (e: TrackEvent) => {
    if (!e.canceled) {
      set((e.x - H / 2) / Math.max(1, e.w - H));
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
    <Bar role="slider" aria-label={label} range={{ v: t, min: 0, max: 1, step: STEP }} onAdjust={onAdjust} testID={testID}>
      <Travel role="none" style={{ abs: [0, 0, H, 0] }}>
        <Fill role="none" style={{ abs: [0, 0], w: `${t * 100}%`, h: H }} testID={`${testID}-fill`} />
        <End role="none" style={{ abs: [`${t * 100}%`, 0], w: H, h: H }} />
      </Travel>
      <Glyph role="none" style={{ abs: [0, 0], w: H, h: H }}>
        <Icon icon={icon} size={16} stroke={2} />
      </Glyph>
      <Catcher role="none" onTrack={onTrack} testID={`${testID}-track`} />
    </Bar>
  );
};
