// A window that is pulled into its place in the dock, bottom edge first (T1941). Nothing in the renderer
// bends a picture, so it is drawn as thin strips, each put where the page works it out, many times a
// second. In the compositor it would be one picture over a mesh.
import { useEffect, useMemo, useRef, useState, type FC } from "react";
import { Image, instantly } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { UNSEEN, pulledLine, type Rect } from "./ways.ts";
import { EDGE, MARGIN, release, stripLooks, type Look, type WindowPicture } from "./window-pictures.tsx";

//
// Constants.
//

const STEP_MS = 8;
/** How fast it turns when it is called back, and follows a place in the dock that makes room for
 *  another window: seconds until it is most of the way there. */
const TURNS_IN = 0.05, FOLLOWS_IN = 0.06;
/** Each strip of the window reaches this far under the next one, in points: two edges that meet between
 *  two pixels let a line of what is behind them through. */
const UNDER = 0.75;

//
// Props.
//

interface PulledWindowProps {
  readonly picture: WindowPicture;
  /** Its place on the desktop, and in the dock. */
  readonly place: Rect;
  readonly slot: Rect;
  /** How long the whole way takes, in seconds. */
  readonly seconds: number;
  readonly isAway: boolean;
  readonly isFlying: boolean;
  /** Pictures only: held at this share of the way. */
  readonly heldAt: number | undefined;
}

//
// Style.
//

const Layer = tiwi.view`
  absolute
  inset-0
`;

const Light = tiwi(Image)`
  absolute
  inset-0
  dark:opacity-0
`;

const Dark = tiwi(Image)`
  absolute
  inset-0
  opacity-0
  dark:opacity-100
`;

//
// Component.
//

export const PulledWindow: FC<PulledWindowProps> = props => {
  const { picture, place, slot, seconds, isAway, isFlying, heldAt } = props;
  const strips = useMemo(() => stripLooks(picture), [picture]);
  useEffect(() => () => release([...strips.window, ...strips.shadow]), [strips]);
  const goal = isAway ? 1 : 0;
  const [at, setAt] = useState({ u: goal, slotX: slot.x });
  const rate = useRef(0);
  const latest = useRef({ goal, seconds, slotX: slot.x });
  latest.current = { goal, seconds, slotX: slot.x };

  useEffect(() => {
    if (!isFlying) {
      rate.current = 0;
      instantly(() => setAt({ u: goal, slotX: slot.x }));
      return;
    }
    let before = performance.now();
    const timer = setInterval(() => {
      const now = performance.now(), dt = Math.min(0.05, (now - before) / 1000);
      before = now;
      const to = latest.current;
      const wanted = (to.goal === 1 ? 1 : -1) / to.seconds;
      // From rest it starts at once: the curves of the way are what is gentle.
      rate.current = rate.current === 0 ? wanted : rate.current + (wanted - rate.current) * (1 - Math.exp(-dt / TURNS_IN));
      const step = rate.current * dt, follow = 1 - Math.exp(-dt / FOLLOWS_IN);
      instantly(() => setAt(a => ({ u: Math.min(1, Math.max(0, a.u + step)), slotX: a.slotX + (to.slotX - a.slotX) * follow })));
    }, STEP_MS);
    return () => clearInterval(timer);
  }, [isFlying, isFlying ? 0 : goal, isFlying ? 0 : slot.x]);

  const u = heldAt ?? at.u, to = { ...slot, x: heldAt == null ? at.slotX : slot.x };
  // The strips of a picture that has `around` points of room on every side of the window.
  const drawStrips = (looks: readonly Look[], around: number, under: number) => {
    const high = place.h + 2 * around, aside = around / place.w;
    const lineAt = (i: number) => pulledLine(((i / looks.length) * high - around) / place.h, u, place, to);
    return looks.map((look, i) => {
      const top = lineAt(i), bottom = lineAt(i + 1);
      const start = (top.start + bottom.start) / 2, w = (top.end + bottom.end) / 2 - start;
      return (
        <view key={`${around} ${i}`} role="none" style={{ abs: [start - aside * w, top.y], w: w * (1 + 2 * aside), h: bottom.y - top.y + under }}>
          <Light source={{ pixels: look.light }} fit="fill" isDecorative />
          <Dark source={{ pixels: look.dark }} fit="fill" isDecorative />
        </view>
      );
    });
  };
  return (
    <Layer role="none" aria-hidden style={{ opacity: isFlying || heldAt != null ? 1 : UNSEEN }}>
      {drawStrips(strips.shadow, MARGIN, 0)}
      {drawStrips(strips.window, EDGE, UNDER)}
    </Layer>
  );
};
