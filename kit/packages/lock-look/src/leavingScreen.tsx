// A lock screen that can leave and come (T232, T310): what is behind, the time, what is drawn over it
// and the interface, and the one move they make together. `children` draws them, told where the
// move's scene stands.
import { useEffect, useLayoutEffect, useRef, useState, type FC, type ReactNode } from "react";
import { native, notifyOnNextCommit } from "@rouge-kit/react";
import type { Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { Frost, isZoomable, percent } from "./frost.ts";

//
// Types.
//

/** The lock screen leaving at sign-in (T232): it fades out over `length` seconds while, over the
 *  gold, the camera moves forward through the flakes (`travel`), and the whole screen grows to
 *  `zoom` and blurs to `blur` points as it fades (T310: "it's not just the flakes, but everything
 *  that should zoom in"). The move's progress, 0 to 1, is published as the value
 *  `<testID>-leave`, so the desktop arriving behind can blur in step. `at` holds the move at that
 *  point of it, 0 to 1 (previews); `isReduced`, reduced motion: the fade alone. */
export interface LockLeaving {
  readonly length: number;
  readonly travel: number;
  readonly zoom?: number;
  readonly blur?: number;
  readonly at?: number;
  readonly isReduced?: boolean;
  /** Locking (T310, "Locking should play the opposite animation"): the same move backward, the
   *  screen coming in from grown, blurred and clear to its place. */
  readonly isArriving?: boolean;
  /** The move's curve, a CSS cubic Bézier played exactly over `length` (T310: "I want something
   *  much smoother"); without it, a spring of that length. */
  readonly curve?: readonly [number, number, number, number];
  /** How much a flake streaks as the camera passes it: 1 as first designed, 0 none (T310). */
  readonly streak?: number;
  /** Over how deep a band, in the scene's units, a flake near the lens fades as the camera passes
   *  it, instead of going or coming back at once (T310, locking: "the end is too brutal"). */
  readonly lensFade?: number;
  /** How long the flakes' move takes, in seconds, when it is not the screen's `length` (T310,
   *  16:41Z, locking: "I want a BUTTER smooth ending (for the flakes, the UI can already be
   *  interactive and in final position by that point)"). */
  readonly sceneLength?: number;
  /** What this screen is drawn on fades it as a whole, over a desktop that is none of ours (the
   *  compositor does, T2220): it stays whole itself, and grows and blurs in step. It comes from
   *  where it is, at once, and turned round on the way it goes back from there. */
  readonly isFadedAround?: boolean;
}

/** The move as the scene takes it (goldBackground.tsx says each). */
export interface SceneMotion {
  readonly isEntering: boolean;
  readonly isReversed: boolean;
  /** In place, or on a move that draws everything at each size: the date stands under the scene's
   *  near flakes, as the time does, and not with the interface. */
  readonly isAtHome: boolean;
  readonly enterAt: number | undefined;
  readonly enterLength: number | undefined;
  readonly travel: number | undefined;
  readonly curve: LockLeaving["curve"];
  readonly streak: number | undefined;
  readonly lensFade: number | undefined;
  /** The blur at the end of the move, in points. */
  readonly blur: number;
}

//
// Constants.
//

/** Where a CSS cubic Bézier stands at `x` (0 to 1) of its time: its x solved by Newton's
 *  method, then its y. */
const bezierAt = (curve: readonly [number, number, number, number], x: number): number => {
  const [x1, y1, x2, y2] = curve;
  const at = (a: number, b: number, t: number) => 3 * a * t * (1 - t) ** 2 + 3 * b * t * t * (1 - t) + t ** 3;
  const slope = (a: number, b: number, t: number) => 3 * a * (1 - t) ** 2 + 6 * (b - a) * t * (1 - t) + 3 * (1 - b) * t * t;
  let t = x;
  for (let i = 0; i < 8; i++) {
    const d = slope(x1, x2, t);
    if (Math.abs(d) < 1e-6) { break; }
    t = Math.min(1, Math.max(0, t - (at(x1, x2, t) - x) / d));
  }
  return at(y1, y2, t);
};

//
// Props.
//

interface LeavingScreenProps {
  readonly w: number;
  readonly h: number;
  readonly testID: string;
  /** Undefined for a screen that is no place of its own to a screen reader. */
  readonly label?: Text;
  /** Set as the screen begins to leave or to come. */
  readonly leaving: LockLeaving | undefined;
  /** The scene draws the time, lit by it, and blurs it too. */
  readonly isTimeInScene?: boolean;
  /** Coming, the interface has been drawn and begins to come: what the screen covers may leave.
   *  Not before: the keyboard focus it holds goes to the password field only if that is there. */
  readonly onArrive?: () => void;
  readonly children: (scene: SceneMotion) => {
    readonly background: ReactNode;
    readonly clock?: ReactNode;
    /** The date where it stays under the scene's near flakes on a move too (`isFadedAround`). */
    readonly day?: ReactNode;
    /** Over the time. */
    readonly front?: ReactNode;
    /** The interface: all the rest. */
    readonly content: ReactNode;
  };
}

//
// Style.
//

const Layout = tiwi.view`
  relative
  overflow-hidden
`;

// The background, the time and what is drawn over it: the part that fades as the screen leaves.
const Scene = tiwi.view`
  absolute
  bg-black
`;

// The interface over the scene, grown and blurred as a whole when the screen leaves or arrives
// (T310). The scene is outside it: it makes its own move, and a scene whose size changes every
// frame starts again every frame. The time has one of its own, scaled in place: the scene draws it
// where its text is. All the rest, the date with it, leaves and comes as one drawing (`scale-N`
// and a blur), which costs a fraction of drawing it again at every size.
const Zoom = tiwi.view`
  absolute
`;

//
// Component.
//

export const LeavingScreen: FC<LeavingScreenProps> = props => {
  const { w, h, testID, label, leaving, isTimeInScene, onArrive, children } = props;
  // Leaving: the move runs in the scene from the moment it is asked for, the fade on the
  // renderer's own curve; held, both stand at that point.
  const hasMotion = !!leaving && !leaving.isReduced;
  const isEntering = hasMotion && leaving.at === undefined;
  const isReversed = hasMotion && !!leaving.isArriving;
  const enterAt = hasMotion ? leaving.at : undefined;
  const zoom = hasMotion ? leaving.zoom ?? 1 : 1;
  const blur = hasMotion ? leaving.blur ?? 0 : 0;
  // How far gone the screen is, 0 (in place) to 1 (gone): leaving, 1 on the move's spring; held,
  // at that point; arriving (locking), drawn gone first and then brought to 0 on the spring.
  const isWhole = !!leaving?.isFadedAround;
  const isArriving = !!leaving?.isArriving;
  const [hasArrivalStarted, setHasArrivalStarted] = useState(false);
  useEffect(() => {
    if (!isArriving) { setHasArrivalStarted(false); return; }
    const t = setTimeout(() => {
      void notifyOnNextCommit().then(() => onArrive?.());
      setHasArrivalStarted(true);
    }, 30);
    return () => clearTimeout(t);
  }, [isArriving]);
  const hasBegun = isWhole || hasArrivalStarted;
  const gone = !leaving ? 0 : leaving.at !== undefined ? leaving.at : isArriving ? (hasBegun ? 0 : 1) : 1;
  const isMoving = !!leaving && leaving.at === undefined && (!isArriving || hasBegun);
  // On the move's curve, played exactly, or else a spring of its length.
  const curve = leaving?.curve;
  const moveLength = leaving?.length ?? 0.7;
  const motion = isMoving && curve ? { motion: { d: leaving!.length, e: [...curve] } } : {};
  const leaveStyle = leaving && !isWhole ? { opacity: 1 - gone, ...motion } : {};
  const zoomStyle = { w, h, ...(leaving ? { scale: 1 + (zoom - 1) * gone, ...motion } : {}) };
  const softStyle = isWhole ? { ...zoomStyle, blur: blur * gone } : zoomStyle;
  // Everything but the time leaves and comes with the renderer's own zoom, when the move is one
  // it can play (a curve, a scale and a blur within its limits). Nothing in it is frosted
  // meanwhile, from a frame before it leaves until it has come: a frosted panel would have the
  // whole drawn again at every size. That frame is waited for, not timed: what leaves is drawn as
  // it was last drawn, and the desktop's first frame, at the same moment, is a long one.
  // Faded around, it cannot play it: what leaves so fades by itself, and has no way back.
  const isDrawnOnce = !isWhole && !!curve && leaving?.at === undefined && zoom !== 1 && isZoomable(zoom, blur);
  const isPlain = isDrawnOnce || isWhole;
  const [isInterfaceGone, setIsInterfaceGone] = useState(false);
  const [isSettled, setIsSettled] = useState(true);
  useEffect(() => {
    if (!isPlain) { setIsSettled(true); setIsInterfaceGone(false); return; }
    let isCurrent = true;
    if (!isArriving && isDrawnOnce) {
      void notifyOnNextCommit().then(() => { if (isCurrent) { setIsInterfaceGone(true); } });
    }
    setIsSettled(false);
    const t = isArriving ? setTimeout(() => setIsSettled(true), moveLength * 1000 + 100) : undefined;
    return () => { isCurrent = false; clearTimeout(t); };
  }, [isDrawnOnce, isPlain, isArriving, moveLength]);
  const hasInterface = !isDrawnOnce || (isArriving ? hasArrivalStarted : !isInterfaceGone);
  const interfaceStyle = isDrawnOnce ? { w, h, enter: `scale-${percent(zoom)}`, exit: `scale-${percent(zoom)}`, blur_fade: blur, motion: { d: moveLength, e: [...curve] } } : softStyle;
  // In place, or on a move that is not that one: frosted, and the date under the scene's near grains.
  const isAtHome = !isPlain || isSettled;
  const spring: [number, number] | undefined = isMoving && !curve ? [leaving!.length, 0] : undefined;
  // The blur follows the same value, published for the desktop behind to blur in step. It is set
  // once a change, and the renderer eases a bound value on its own (about a third of a second),
  // so nothing is sent every frame.
  const leaveValue = `${testID}-leave`;
  const leaveBind = blur > 0 && !isWhole ? [{ p: "blur" as const, src: leaveValue, i: [0, 1] as [number, number], o: [0, blur] as [number, number] }] : undefined;
  // On a curve, the blur follows it, a value a frame from here to there; else one change, eased
  // by the renderer on its own.
  const lastGone = useRef(gone);
  const curveKey = curve?.join(",");
  useLayoutEffect(() => {
    // (No desktop of ours is behind it.)
    if (isWhole) { return; }
    const from = lastGone.current;
    lastGone.current = gone;
    const bezier = curveKey ? (curveKey.split(",").map(Number) as [number, number, number, number]) : undefined;
    if (!isMoving || !bezier || from === gone) { native.setValue(leaveValue, gone); return; }
    const start = Date.now();
    const t = setInterval(() => {
      const x = Math.min(1, (Date.now() - start) / 1000 / moveLength);
      native.setValue(leaveValue, from + (gone - from) * bezierAt(bezier, x));
      if (x >= 1) { clearInterval(t); }
    }, 16);
    return () => clearInterval(t);
  }, [isWhole, gone, leaveValue, isMoving, curveKey, moveLength]);

  const { background, clock, day, front, content } = children({
    isEntering, isReversed, isAtHome, enterAt, blur,
    enterLength: leaving?.sceneLength ?? leaving?.length,
    travel: leaving?.travel, curve, streak: leaving?.streak, lensFade: leaving?.lensFade,
  });

  return (
    <Layout
      role={label ? "group" : "none"}
      aria-label={label}
      testID={testID}
      spring={spring}
      style={{ w, h, ...(isDrawnOnce ? {} : leaveStyle) }}
    >
      <Scene role="none" style={{ w, h, ...(isDrawnOnce ? leaveStyle : {}) }}>
        {background}
        {clock ? (
          <Zoom role="none" spring={spring} style={isTimeInScene ? zoomStyle : softStyle} bind={isDrawnOnce && isTimeInScene ? undefined : leaveBind}>
            {clock}
          </Zoom>
        ) : null}
        {day ? <Zoom role="none" spring={spring} style={softStyle} bind={leaveBind}>{day}</Zoom> : null}
        {front}
      </Scene>
      <Frost.Provider value={isAtHome}>
        {hasInterface ? (
          <Zoom role="none" spring={isDrawnOnce ? undefined : spring} style={interfaceStyle} bind={isDrawnOnce ? undefined : leaveBind}>
            {content}
          </Zoom>
        ) : null}
      </Frost.Provider>
    </Layout>
  );
};
