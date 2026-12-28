// The pictures of drawn icons (drawn-icons.ts) for the place that shows them. Each is drawn once for a
// size, an accent and a display's scale, however many rows and controls show it; those of a size, an
// accent or a scale that no control shows any more are let go.
//
// They are drawn while the control renders, so that a row has its icon in its first frame. A large one
// takes milliseconds, and many at once would hold that frame up: past `AT_ONCE` the others are left for
// the next turns, a frame each, and their places are empty until then.
import { useDisplayScale, type DecodedImage } from "@rouge-kit/react";
import { drawOwnSvg } from "@rouge-kit/react/own-svg";
import { useCallback, useEffect, useMemo, useReducer, useRef } from "react";
import type { DrawnIcon } from "./drawn-icons.ts";
import { PICTURE, SMALL_TILE } from "./folder-drawing.ts";
import { useIconAccent } from "./useIconAccent.ts";

//
// Types.
//

/** An icon's picture, `PICTURE` times as large as its tile. Undefined while it waits for its turn: the
 *  control then renders again, with another of these functions. */
export type PictureOfIcon = (icon: DrawnIcon, isOnAccent: boolean) => DecodedImage | undefined;

/** The pictures of one size, accent and scale. */
interface Pictures {
  /** How many controls show them. */
  users: number;
  readonly ordinary: Map<DrawnIcon, DecodedImage>;
  readonly onAccent: Map<DrawnIcon, DecodedImage>;
}

//
// Constants.
//

/** How long a turn may go on drawing, in milliseconds: half a frame at 60 a second. The picture that is
 *  begun is finished. */
const AT_ONCE = 8;
/** From one turn to the next, in milliseconds, so that a frame is drawn between them. */
const TURN = 16;

const kept = new Map<string, Pictures>();

/** Lets go of the pictures that no control shows. They are taken out of their maps too, since a control
 *  may hold what its first render had for as long as it stays, in a callback that never changes. */
function letGo(): void {
  [...kept].filter(([, { users }]) => users === 0).forEach(([key, { ordinary, onAccent }]) => {
    kept.delete(key);
    ordinary.clear();
    onAccent.clear();
  });
}

//
// Turns.
//

/** What was spent on drawing in this turn. */
let spent = 0;
let turn: ReturnType<typeof setTimeout> | undefined;
/** The controls with a picture that waits. */
const waiting = new Set<() => void>();

function awaitTurn(): void {
  turn ??= setTimeout(() => {
    turn = undefined;
    spent = 0;
    const controls = [...waiting];
    waiting.clear();
    controls.forEach(renderAgain => renderAgain());
  }, TURN);
}

function drawInTurn(svg: () => string, side: number): DecodedImage | undefined {
  if (spent >= AT_ONCE) {
    return undefined;
  }
  const start = performance.now();
  const image = drawOwnSvg(svg(), side);
  spent += performance.now() - start;
  awaitTurn();
  return image;
}

/** Renders its control again at the next turn, once `wait` was called in a render. `round` is another
 *  number then. (A hook of its own: an effect that stays for as long as the control does would hold the
 *  first pictures too, if it were written where they are.) */
function useTurns() {
  const [round, renderAgain] = useReducer((n: number) => n + 1, 0);
  const isWaiting = useRef(false);
  useEffect(() => {
    if (isWaiting.current) {
      isWaiting.current = false;
      waiting.add(renderAgain);
      awaitTurn();
    }
  });
  useEffect(() => () => void waiting.delete(renderAgain), []);
  const wait = useCallback(() => void (isWaiting.current = true), []);
  return { round, wait };
}

//
// Hook.
//

/** `size` is the side of the icon's tile, in points. */
export function useDrawnIcons(size: number): PictureOfIcon {
  const accent = useIconAccent();
  const side = Math.round(size * PICTURE * useDisplayScale());
  const isSmall = size <= SMALL_TILE;

  const key = [side, isSmall, accent].join();
  const pictures = useMemo(() => {
    const found = kept.get(key) ?? { users: 0, ordinary: new Map(), onAccent: new Map() };
    kept.set(key, found);
    return found;
  }, [key]);
  useEffect(() => {
    pictures.users++;
    // Another control that left may have let them go since the render.
    kept.set(key, pictures);
    return () => {
      pictures.users--;
      // Once the controls that come in this one's place have said that they show them.
      queueMicrotask(letGo);
    };
  }, [key, pictures]);

  const { round, wait } = useTurns();
  return useCallback((icon, isOnAccent) => {
    const made = isOnAccent ? pictures.onAccent : pictures.ordinary;
    const image = made.get(icon) ?? drawInTurn(() => icon.svg({ isSmall, isOnAccent, accent }), side);
    if (image) {
      made.set(icon, image);
    } else {
      wait();
    }
    return image;
  }, [pictures, round]);
}
