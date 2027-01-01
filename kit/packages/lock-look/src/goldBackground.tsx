// The gold (T232): a second background drawn by our own GPU code, beside the dust. Flakes of metal
// in the chosen person's color tumble as they drift through dusty air, in depth: a river across
// the middle, a few motes close to the lens as large soft discs; each flares as one of its faces
// turns to the light. One light from beyond the upper left passes through gaps in something (a
// window's frame, leaves, one opening: the `light` knob), and the same light and gaps make the
// shafts seen in the air, decide which flakes are lit, and light the clock, which the scene draws
// as a surface standing in it. The framework's `gold` scene (docs/scenes.md); where there is no GPU
// it is its ground's color and the clock is ordinary text.
// Hidden from assistive technology; takes no press.
import type { FC } from "react";
import { SceneView } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Types.
//

export type BackgroundDensity = "low" | "medium" | "high";

/** Broad shafts through a window's frame, fine shafts through leaves, or one wide beam. */
export type GoldLight = "shafts" | "leaves" | "beam";

/** How the broad shafts of light move (T3116): as shipped, the whole fan swaying, each ray coming
 *  and going, two layers of rays passing each other, or a calm mix of the first two. */
export type LightMotion = "shipped" | "sway" | "breathe" | "layers" | "mix";

/** How the scene lights the time (T310; docs/scenes.md, `timeTint` and the rest): its face's tint
 *  from the light toward the metal (0 to 1), its light where no shaft reaches it, what a shaft
 *  adds, how much of the flakes' glow it takes, and the least contrast it keeps against what is
 *  behind it. */
export interface TimeLook {
  readonly tint: number;
  readonly shade: number;
  readonly light: number;
  readonly glow: number;
  readonly contrast: number;
}

//
// Constants.
//

/** The scene's numbers for the motions (docs/scenes.md, `motion`). */
const MOTIONS: Record<LightMotion, number> = { shipped: 0, sway: 1, breathe: 2, layers: 3, mix: 4 };

const DENSITY: Record<BackgroundDensity, number> = { low: 0.15, medium: 0.5, high: 1 };

/** The occluder the light passes through (docs/scenes.md, `light`). */
const LIGHTS: Record<GoldLight, number> = { shafts: 0, leaves: 1, beam: 2 };

/** How the gold lights the time (T310). T232's look was tint 0.28, shade 0.3, light 0.95, glow 0.6,
 *  contrast 4.5: the contrast floor lifted the whole time to near white, so the shafts and the flakes
 *  barely showed on it. */
export const TIME_LOOK: TimeLook = { tint: 0.6, shade: 0.1, light: 0.7, glow: 2, contrast: 1.5 };

/** The scene's blur of the time against the interface's own, at the same radius: the scene's reads
 *  about half as strong (measured on held pictures, T310), so it is given twice the number. */
const TIME_BLUR = 2;

/** The moment a frozen picture shows, in seconds of the scene's own time. */
const STILL = 40;

//
// Props.
//

interface GoldBackgroundProps {
  readonly w: number;
  readonly h: number;
  /** `#rrggbb`: the color the palette is worked out from (the metal, the light, the ground). */
  readonly color: string;
  /** 1 is the designed pace; 0 is still. */
  readonly speed: number;
  readonly density: BackgroundDensity;
  /** Drawn still, at `time` or a chosen moment. */
  readonly isFrozen?: boolean;
  /** It stands where it is, and goes on from there. */
  readonly isHeld?: boolean;
  /** Its time is the computer's clock, so that another program that draws it has the same moment (the
   *  sign-in screen and the desktop that it hands over to). Held before it ever moved, it is the same still
   *  picture in both. */
  readonly isSharedClock?: boolean;
  /** With `isFrozen`, the moment shown, in seconds. */
  readonly time?: number;
  /** Depth of field: 0 is all in focus, 1 the designed blur, 2 twice it. */
  readonly focus?: number;
  readonly brightness?: number;
  /** The light's strength: 0 none, 1 designed. */
  readonly rays?: number;
  /** What the light passes through. */
  readonly light?: GoldLight;
  /** How the broad shafts move; without it, as shipped. */
  readonly motion?: LightMotion;
  /** How fast they move: 1 as designed. */
  readonly motionSpeed?: number;
  /** How much the flakes flare: 0 none (matte), 1 designed. */
  readonly shine?: number;
  /** The id of the element the scene is drawn around (the clock's time): the flakes pass behind
   *  and in front of it, and the scene's light lights it. */
  readonly shapeOf?: string;
  /** Around a shape: the part of the scene behind it (the background) or in front of it (a
   *  second element, after the shape in paint order, which also draws the shape lit). */
  readonly layer?: "behind" | "front";
  /** The sign-in move: the camera moves forward through the flakes from the moment this is set. */
  readonly isEntering?: boolean;
  /** The move's length in seconds, and how far the camera travels (1 designed). */
  readonly enterLength?: number;
  readonly travel?: number;
  /** The move held at this point of it, 0 to 1 (previews). */
  readonly enterAt?: number;
  /** The move backward, the camera coming back out of the flakes (locking, T310). */
  readonly isReversed?: boolean;
  /** The move's curve, a CSS cubic Bézier, the interface's own (T310); without it, a smoothstep. */
  readonly curve?: readonly [number, number, number, number];
  /** How much a flake streaks as the camera passes it: 1 as first designed, 0 none (T310). */
  readonly streak?: number;
  /** Over how deep a band, in the scene's units, a flake near the lens fades as the camera passes
   *  it; 0 or absent: at once (T310: locking). */
  readonly lensFade?: number;
  /** Front layer: how much the time blurs at the end of the move, in points, as the interface does
   *  (T310). */
  readonly timeBlur?: number;
  /** Front layer: how long the time takes to come in once it is there, in seconds; 0 or absent: at once. */
  readonly timeIn?: number;
  /** The screen's corner radius in points (T310): the scene rounds itself, the renderer clipping it
   *  to its rectangle only. */
  readonly cornerRadius?: number;
  /** Black over the picture for the text on it, clear in the middle and this dark at the top and the
   *  bottom, 0 to 1 (T310: drawn by the scene, since a gradient over the whole screen is slow). */
  readonly veil?: number;
  /** One band of depth alone, for showing them apart. */
  readonly only?: "near" | "mid" | "far";
  /** How long a change of `color` takes, in seconds: the scene eases to the new color (T310). */
  readonly colorLength?: number;
  /** How the time is lit, in the front layer; without it, the scene's own defaults. */
  readonly timeLook?: TimeLook;
}

//
// Style.
//

const Layout = tiwi.view`
  absolute
`;

//
// Component.
//

export const GoldBackground: FC<GoldBackgroundProps> = props => {
  const { w, h, color, speed, density, isFrozen, isHeld, isSharedClock, time, focus = 1, brightness = 1, rays = 1, light = "shafts", shine = 1, motion, motionSpeed, shapeOf, layer, isEntering, enterLength = 0.7, travel = 1, enterAt, isReversed, curve, streak, lensFade, timeBlur, timeIn, cornerRadius, veil, only, colorLength, timeLook } = props;
  const channel = (i: number) => parseInt(color.slice(1 + 2 * i, 3 + 2 * i), 16) / 255;
  const params: Record<string, number> = { red: channel(0), green: channel(1), blue: channel(2), density: DENSITY[density], speed, focus, brightness, rays, light: LIGHTS[light], shine, enterLength, travel };
  if (isFrozen || speed === 0) params.time = time ?? STILL;
  if (isHeld) params.hold = 1;
  if (isSharedClock) params.sharedClock = 1;
  if (shapeOf) params.layer = layer === "front" ? 2 : 1;
  if (isEntering) params.enter = 1;
  if (enterAt !== undefined) params.enterAt = enterAt;
  if (isReversed) params.enterReverse = 1;
  if (streak !== undefined) params.streak = streak;
  if (lensFade !== undefined) params.lensFade = lensFade;
  if (curve) Object.assign(params, { enterX1: curve[0], enterY1: curve[1], enterX2: curve[2], enterY2: curve[3] });
  if (timeBlur) params.timeBlur = timeBlur * TIME_BLUR;
  if (timeIn) params.timeIn = timeIn;
  if (cornerRadius) params.cornerRadius = cornerRadius;
  if (veil) params.veil = veil;
  if (colorLength !== undefined) params.colorLength = colorLength;
  if (timeLook) Object.assign(params, { timeTint: timeLook.tint, timeShade: timeLook.shade, timeLight: timeLook.light, timeGlow: timeLook.glow, timeContrast: timeLook.contrast });
  if (motion) params.motion = MOTIONS[motion];
  if (motionSpeed !== undefined) params.motionSpeed = motionSpeed;
  if (only) params.only = only === "near" ? 1 : only === "mid" ? 2 : 3;

  return (
    <Layout role="none" testID={layer === "front" ? "lock-background-front" : "lock-background"} style={{ abs: [0, 0], w, h }}>
      <SceneView name="gold" params={params} shapeOf={shapeOf} />
    </Layout>
  );
};
