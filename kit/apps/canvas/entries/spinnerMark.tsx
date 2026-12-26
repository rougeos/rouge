// The spinner designs compared in T1609's design round. Each is drawn from paths in a 24 unit
// grid and only turns (or, at rest, fades), so the renderer plays it with no frame from the app.
import { tiwi } from "@rouge-kit/style";
import { loaderCircle, type Icon } from "@rouge-kit/icons";
import type { FC } from "react";
import { SpinnerPhase } from "../../shell-painter/src/spinnerPhase.tsx";

//
// Types.
//

export type Design = "loader" | "stuck" | "comet" | "breath" | "dots" | "ring";

export type Tone = "ink" | "accent" | "white";

interface Layer {
  readonly glyph: Icon;
  /** The line's width in grid units. */
  readonly stroke: number;
  readonly opacity: number;
}

//
// Constants.
//

const GRID = 24;
const RADIUS = 9;

// The line's width in grid units for each size in points: heavier where the mark is small.
const STROKES: Record<number, number> = { 12: 2.4, 16: 2.1, 20: 2, 32: 1.9 };

const COMET_LAYERS = 24;

/** How long each design takes to look the same again, in seconds. */
export const CYCLES: Record<Design, number> = { loader: 1, stuck: 0.96, comet: 0.9, breath: 1.8, dots: 1.2, ring: 0.96 };

/** The moment a still picture shows, as a part of the cycle. */
export const STILL = 0.22;

//
// Props.
//

interface SpinnerMarkProps {
  readonly design: Design;
  /** The mark's side, in points. */
  readonly side: number;
  readonly tone: Tone;
  /** Held at this many seconds into its motion; it moves by itself when undefined. */
  readonly at: number | undefined;
  /** The form for Reduce Motion: still, fading slowly. */
  readonly isResting?: boolean;
}

//
// Style.
//

const Box = tiwi.view`
  shrink-0

  ${{
    tone: {
      ink: `text-primary`,
      accent: `text-accent`,
      white: `text-white`,
      solid: `
        text-black
        dark:text-white
      `,
    },
    rest: `loop-pulse`,
  }}
`;

const Turn = tiwi.view`
  absolute
  left-0
  top-0

  ${{
    turn: {
      none: "",
      loader: `animate-[spin_1s_linear_infinite]`,
      stuck: `animate-[spin_0.96s_linear_infinite]`,
      comet: `animate-[spin_0.9s_linear_infinite]`,
      dots: `animate-[spin_1.2s_linear_infinite]`,
      ring: `animate-[spin_0.96s_linear_infinite]`,
    },
  }}
`;

const Line = tiwi.icon`
  absolute
  left-0
  top-0

  ${{
    turn: {
      none: "",
      lead: `animate-[spin_0.9s_linear_infinite]`,
      trail: `animate-[spin_1.8s_linear_infinite]`,
    },
  }}
`;

//
// Component.
//

export const SpinnerMark: FC<SpinnerMarkProps> = props => {
  const { design, side, tone, at, isResting } = props;
  const isMoving = at === undefined && !isResting;
  const seconds = at ?? (isResting ? STILL * CYCLES[design] : 0);
  const size = { w: side, h: side };
  const stroke = STROKES[side] ?? 2;

  // Angles run clockwise from twelve o'clock, in turns.
  const point = (turns: number) => {
    const a = 2 * Math.PI * (turns - 0.25);
    return `${(GRID / 2 + RADIUS * Math.cos(a)).toFixed(3)} ${(GRID / 2 + RADIUS * Math.sin(a)).toFixed(3)}`;
  };
  const arc = (from: number, length: number): Icon => ({
    name: `spinner-arc-${from.toFixed(4)}-${length.toFixed(4)}`,
    o: `M${point(from)}A${RADIUS} ${RADIUS} 0 ${length > 0.5 ? 1 : 0} 1 ${point(from + length)}`,
  });
  const dot = (turns: number): Icon => ({ name: `spinner-dot-${turns.toFixed(4)}`, o: `M${point(turns)}h0.01` });
  const line = (layer: Layer, key: number, turn: "none" | "lead" | "trail") => (
    <Line key={key} $turn={turn} glyph={layer.glyph} filled={false} stroke={layer.stroke} style={{ ...size, opacity: layer.opacity }} role="none" />
  );
  const turned = seconds / CYCLES[design];

  if (design === "stuck") {
    return (
      <Box style={size} role="none" $rest={isResting}>
        <Turn $turn={isMoving ? "stuck" : "none"} style={size} role="none">
          <SpinnerPhase side={side} phase={Math.round(turned * 116) % 116} phases={116} />
        </Turn>
      </Box>
    );
  }

  if (design === "breath") {
    // Two arcs of 170 degrees, one turning twice as fast as the other: together they grow from
    // half a ring to nearly a whole one and back.
    return (
      // The text's color lets one arc show through the other, so this design takes it opaque.
      <Box style={size} role="none" $tone={tone === "ink" ? "solid" : tone} $rest={isResting}>
        {line({ glyph: arc(seconds / 0.9, 0.47), stroke, opacity: 1 }, 0, isMoving ? "lead" : "none")}
        {line({ glyph: arc(seconds / 1.8, 0.47), stroke, opacity: 1 }, 1, isMoving ? "trail" : "none")}
      </Box>
    );
  }

  const layers: Layer[] = design === "loader"
    ? [{ glyph: at === undefined && !isResting ? loaderCircle : arc(turned + 0.25, 0.8), stroke: 1.75, opacity: 1 }]
    : design === "comet"
      // Arcs that all end at the head, each shorter one over the longer: their opacities add up to
      // an even fade from the tail to the head.
      ? Array.from({ length: COMET_LAYERS }, (_, i) => {
          const length = (0.8 * (COMET_LAYERS - i)) / COMET_LAYERS;
          return { glyph: arc(turned - length, length), stroke, opacity: 1 / (COMET_LAYERS - i) };
        })
      : design === "dots"
        ? Array.from({ length: 8 }, (_, i) => ({ glyph: dot(turned + i / 8), stroke: stroke * 1.4, opacity: 0.25 + (0.75 * i) / 7 }))
        : [
            { glyph: arc(0, 0.999), stroke, opacity: 0.2 },
            { glyph: arc(turned, 115 / 360), stroke, opacity: 1 },
          ];

  return (
    <Box style={size} role="none" $tone={tone} $rest={isResting}>
      <Turn $turn={isMoving ? design : "none"} style={size} role="none">
        {layers.map((layer, i) => line(layer, i, "none"))}
      </Turn>
    </Box>
  );
};
