// One phase of the spinner the compositor shows over a window whose app is not answering (D202;
// desktop/compositor/docs/window-frames.md): the wait cursor's drawing (design/cursors/ours/
// draw.mjs, `spinner`), a dark disc with a 1 point white edge, a neutral track ring and an arc of
// the accent a third of a turn long with round ends, its 28 unit box filling the cell. The arc is
// drawn at its angle for the phase, not turned as a picture, so each phase is as sharp as the
// first.
import { tiwi } from "@rouge-kit/style";
import type { FC } from "react";

//
// Constants.
//

// The cursor's drawing in its 28 unit box: the disc's radius, the edge around it, and the track's
// radius and width as GNOME's spinner has them (0.5875 and 0.2375 of the disc's radius).
const BOX = 28;
const DISC = 10;
const EDGE = 1;
const TRACK = 0.5875 * DISC;
const TRACK_WIDTH = 0.2375 * DISC;
const ARC_DEGREES = 115;
// An icon's path is in a 24 unit grid over its side.
const GRID = 24;
const TO_GRID = GRID / BOX;

//
// Props.
//

interface SpinnerPhaseProps {
  /** The cell's side, in points. */
  readonly side: number;
  /** Which phase of the turn: 0 has the arc start at twelve o'clock. */
  readonly phase: number;
  /** The phases in one turn. */
  readonly phases: number;
}

//
// Style.
//

const Cell = tiwi.view`
  shrink-0
  items-center
  justify-center
`;

const Edge = tiwi.view`
  items-center
  justify-center
  rounded-full
  bg-white
`;

const Disc = tiwi.view`
  rounded-full
  bg-black
`;

const Track = tiwi.icon`
  absolute
  left-0
  top-0
  text-[#828282]
`;

const Arc = tiwi.icon`
  absolute
  left-0
  top-0
  text-accent
`;

//
// Component.
//

export const SpinnerPhase: FC<SpinnerPhaseProps> = props => {
  const { side, phase, phases } = props;
  const unit = side / BOX;
  const c = GRID / 2;
  const r = TRACK * TO_GRID;
  const at = (a: number) => `${(c + r * Math.cos(a)).toFixed(4)} ${(c + r * Math.sin(a)).toFixed(4)}`;
  const a0 = -Math.PI / 2 + (2 * Math.PI * phase) / phases;
  const a1 = a0 + (ARC_DEGREES * Math.PI) / 180;
  const ring = { name: "spinner-track", o: `M${at(-Math.PI / 2)}A${r} ${r} 0 1 1 ${at(Math.PI / 2)}A${r} ${r} 0 1 1 ${at(-Math.PI / 2)}` };
  const arc = { name: `spinner-arc-${phase}-${phases}`, o: `M${at(a0)}A${r} ${r} 0 0 1 ${at(a1)}` };
  const stroke = TRACK_WIDTH * TO_GRID;

  return (
    <Cell style={{ w: side, h: side }} role="none">
      <Edge style={{ w: 2 * (DISC + EDGE) * unit, h: 2 * (DISC + EDGE) * unit }} role="none">
        <Disc style={{ w: 2 * DISC * unit, h: 2 * DISC * unit }} role="none" />
      </Edge>
      <Track glyph={ring} filled={false} stroke={stroke} style={{ w: side, h: side }} role="none" />
      <Arc glyph={arc} filled={false} stroke={stroke} style={{ w: side, h: side }} role="none" />
    </Cell>
  );
};
