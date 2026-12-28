// The pictures of drawn icons (drawn-icons.ts) for the place that shows them. Each is drawn once for a
// size, an accent and a display's scale, however many rows and controls show it. Of those that no
// control shows any more, the last ones stay for a while (`UNUSED_SIZES`).
//
// They are drawn while the control renders, all that it asks for, so that its first frame is whole: a
// frame that is late is preferred to one with empty places (D70). There are `drawnIcons` and no more.
import { useDisplayScale, type DecodedImage } from "@rouge-kit/react";
import { drawOwnSvg } from "@rouge-kit/react/own-svg";
import { useCallback, useEffect, useMemo } from "react";
import type { DrawnIcon } from "./drawn-icons.ts";
import { PICTURE, SMALL_TILE } from "./folder-drawing.ts";
import { useIconAccent } from "./useIconAccent.ts";

//
// Types.
//

/** An icon's picture, `PICTURE` times as large as its tile. */
export type PictureOfIcon = (icon: DrawnIcon, isOnAccent: boolean) => DecodedImage;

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

/** How many sizes that no control shows stay, so that who goes from a list to a grid and back, or opens
 *  a window again, does not wait for the same drawings. (docs/images.md has what they weigh.) */
const UNUSED_SIZES = 2;

/** Those that no control shows are in the order in which they were last shown. */
const kept = new Map<string, Pictures>();

/** Lets go of the pictures that no control shows, but for the last ones. They are taken out of their
 *  maps too, since a control may hold what its first render had for as long as it stays, in a callback
 *  that never changes. */
function letGo(): void {
  [...kept].filter(([, { users }]) => users === 0).slice(0, -UNUSED_SIZES).forEach(([key, { ordinary, onAccent }]) => {
    kept.delete(key);
    ordinary.clear();
    onAccent.clear();
  });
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
      kept.delete(key);
      kept.set(key, pictures);
      // Once the controls that come in this one's place have said that they show them.
      queueMicrotask(letGo);
    };
  }, [key, pictures]);

  return useCallback((icon, isOnAccent) => {
    const made = isOnAccent ? pictures.onAccent : pictures.ordinary;
    const image = made.get(icon) ?? drawOwnSvg(icon.svg({ isSmall, isOnAccent, accent }), side);
    made.set(icon, image);
    return image;
  }, [pictures]);
}
