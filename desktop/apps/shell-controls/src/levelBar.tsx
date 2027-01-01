// A level as a bar the width of its place (the Control Center's brightness and volume; T203, after Android's brightness and
// volume bars), 36 pt tall. A press or a drag anywhere on it sets the level where the pointer is;
// two fingers swiping sideways over it move the level by their travel along its line (up and down
// scroll the column); from the keyboard it is a slider: the arrows move it by 5%, Home and End to
// its ends. It is the system overlay's pill turned over (the owner, 2026-12-21: "their style should
// unify with the overlays. So maybe have an sort of inverted overlay: the part of the overlay that
// was black is accent, and the white part is black or something", then "The inverted overlays
// work."): the pill in the accent where the overlay's is black, the icon and the level's thin line in
// black where the overlay's are white, the line's rest black at 20%, as the overlay's is white at
// 20%. A level set from elsewhere (a volume or brightness key) glides there, as a slider's does
// (`motion-state`, T2763); the level under the pointer or the fingers, and what a press asked for,
// land at once.
import { t, type Text } from "@rouge-kit/intl";
import { useEffect, useRef, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import type { AdjustEvent, SwipeEvent, TrackEvent } from "@rouge-kit/react";
import type { Icon as IconData } from "@rouge-kit/icons";
import { Icon } from "@rouge-kit/components";

//
// Constants.
//

/** Where the level's line starts and how much of the pill's end it leaves (pt): the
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
  readonly label: Text;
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
  flex
  flex-row
  items-center
  gap-3
  w-full
  h-9
  ps-3.5
  pe-4.5
  rounded-full
  corner-continuous
  overflow-hidden
  bg-accent
  text-black

  focus-visible:ring-2
  ring-focus-ring
`;

// The thin line, as the overlay's.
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

  ${{
    glides: `motion-state`,
  }}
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
  const level = clamp(value);
  const percent = Math.round(level * 100);
  const [isHeld, setIsHeld] = useState(false);
  // What the pointer last asked for: the system says it back, after the release for a short press.
  const pointed = useRef<number | undefined>(undefined);
  useEffect(() => {
    // Moved on from there, so a later change back to it glides.
    if (!isHeld && level !== pointed.current) {
      pointed.current = undefined;
    }
  }, [level]);
  // Where a swipe's travel is counted from: the level as it began, moved along while the fingers
  // are past an end.
  const swipedFrom = useRef(level);
  const rounded = (v: number) => clamp(Math.round(v * 100) / 100);
  const set = (v: number) => {
    const n = rounded(v);
    if (n !== level) {
      onChange(n);
    }
  };
  // The pointer's place along the level's travel is the level.
  const onTrack = (e: TrackEvent) => {
    setIsHeld(e.phase !== "up" && !e.canceled);
    if (!e.canceled) {
      const to = (e.x - LINE_START) / Math.max(1, e.w - LINE_START - LINE_END);
      pointed.current = rounded(to);
      set(to);
    }
  };
  const onSwipe = (e: SwipeEvent) => {
    if (e.phase === "down") {
      swipedFrom.current = level;
    }
    setIsHeld(e.phase !== "up");
    const at = swipedFrom.current + e.dx / Math.max(1, e.w - LINE_START - LINE_END);
    const to = clamp(at);
    // Nothing shows how far past an end the fingers are, so turning back moves at once.
    swipedFrom.current += to - at;
    pointed.current = rounded(to);
    set(to);
  };
  const onAdjust = (e: AdjustEvent) => {
    pointed.current = undefined;
    if (e.limit) {
      set(e.limit === "min" ? 0 : 1);
    } else if (e.value != null) {
      set(e.value);
    } else if (e.step) {
      set(level + e.step * STEP);
    }
  };

  return (
    <Bar role="slider" aria-label={label} range={{ v: level, min: 0, max: 1, step: STEP, text: t.string`${percent}%` }} onAdjust={onAdjust} testID={testID}>
      <Icon icon={icon} size={16} stroke={2} />
      <Line role="none">
        <LineFill role="none" $glides={!isHeld && level !== pointed.current} style={{ abs: [0, 0], w: `${level * 100}%` }} testID={`${testID}-fill`} />
      </Line>
      <Catcher role="none" onTrack={onTrack} onSwipe={onSwipe} testID={`${testID}-track`} />
    </Bar>
  );
};
