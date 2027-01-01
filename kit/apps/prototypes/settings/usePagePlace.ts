// Where the person is in the window, and the way they came (app-structure.md, "A window with
// pages"). The preview keeps it in memory, as it keeps every value; the app keeps it in its database.
import { useState } from "react";
import { controller } from "@rouge-kit/react";
import type { StoragePage } from "../../../../apps/settings/src/storageBreakdown.tsx";
import type { ThingId } from "./catalog.ts";

export interface Place {
  /** The area shown; none for the home page. */
  readonly area: string | undefined;
  /** The part of the area shown, or a thing opened from it, a step further in. */
  readonly thing?: ThingId;
  /** An app's page, opened from the list of apps. */
  readonly app?: string;
  /** An agent's account, gone into from the list of them. */
  readonly agent?: string;
  /** The screen gone into, where there are several (screen-view.ts). */
  readonly screen?: string;
  /** A page of Storage gone into from its overview: an app, a folder, all files. */
  readonly storage?: StoragePage;
}

export interface PagePlaceController {
  readonly place: Place;
  readonly canGoBack: boolean;
  readonly canGoForward: boolean;
  /** Goes to a page. */
  readonly show: (to: Place) => void;
  /** Another part of the page shown, which is no step to come back from. */
  readonly swap: (to: Place) => void;
  readonly back: () => void;
  readonly forward: () => void;
}

/** The places a window keeps; older ones are dropped. */
const KEPT = 50;

const isSame = (a: Place, b: Place) => a.area === b.area && a.thing === b.thing && a.app === b.app && a.agent === b.agent && a.screen === b.screen && JSON.stringify(a.storage) === JSON.stringify(b.storage);

export const usePagePlace = controller(function usePagePlace(start: readonly Place[]): PagePlaceController {
  const [{ stack, at }, setKept] = useState(() => ({ stack: start, at: start.length - 1 }));
  const place = stack[at]!;

  const show = (to: Place) => setKept((k) => {
    if (isSame(to, k.stack[k.at]!)) {
      return k;
    }
    const places = [...k.stack.slice(0, k.at + 1), to].slice(-KEPT);
    return { stack: places, at: places.length - 1 };
  });
  const swap = (to: Place) => setKept((k) => ({ stack: k.stack.map((p, i) => (i === k.at ? to : p)), at: k.at }));
  const back = () => setKept((k) => ({ stack: k.stack, at: Math.max(0, k.at - 1) }));
  const forward = () => setKept((k) => ({ stack: k.stack, at: Math.min(k.stack.length - 1, k.at + 1) }));

  return { place, canGoBack: at > 0, canGoForward: at < stack.length - 1, show, swap, back, forward };
});
