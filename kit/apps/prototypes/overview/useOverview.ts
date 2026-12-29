// The state of the overview's prototype (T801): the invented windows, whether the overview is open, and
// what the last change did to the windows that were already there.
import { useState } from "react";
import { APPS, type AppId } from "../dock/dock-apps.ts";
import { SCREEN_W } from "../dock/dock-geometry.ts";
import { compared, placed, type LayoutId, type Placed } from "./overviewLayout.ts";
import { nextWindow, worldOf, type SetId } from "./overview-windows.ts";
import { inFront, reopened, withWindow, withoutWindow, type Rect, type World } from "./world.ts";

//
// Types.
//

/** What pressing a window in the overview does here. In the real one it goes to the window. */
export type PressDoes = "goes" | "closes";

export interface OverviewStart {
  readonly layout: LayoutId;
  readonly set: SetId;
  readonly isOpen: boolean;
  /** Previews only: apps that open a window, then windows that close, each a change. */
  readonly opened?: readonly AppId[];
  readonly closed?: readonly string[];
}

/** What a change did to the windows seen before it and after it. */
interface Change {
  readonly others: number;
  readonly moved: number;
  /** Where those that moved were. */
  readonly outlines: readonly Rect[];
}

interface Shown {
  readonly layout: LayoutId;
  readonly set: SetId;
  readonly isOpen: boolean;
  readonly world: World;
  /** The overview as it was last seen, to say what has moved since. */
  readonly seen: Placed;
  readonly change: Change | undefined;
  /** How many windows were opened by hand. */
  readonly count: number;
}

export interface Overview extends Shown {
  readonly at: Placed;
  readonly onLayout: (layout: LayoutId) => void;
  readonly onSet: (set: SetId) => void;
  readonly onOpenChange: (isOpen: boolean) => void;
  readonly onDesktop: (desktop: number) => void;
  readonly onOpenWindow: (app: AppId) => void;
  readonly onGoTo: (id: string) => void;
  readonly onClose: (id: string) => void;
  readonly onMoveFront: () => void;
}

//
// Functions.
//

function changed(before: Placed, after: Placed): Change {
  const { others, moved } = compared(before, after);
  return { others, moved: moved.length, outlines: moved.map(id => before.pictures[id]!) };
}

/** With the overview open, a change of the windows is seen at once; otherwise when it is next opened. */
function withWorld(shown: Shown, world: World): Shown {
  if (!shown.isOpen) {
    return { ...shown, world };
  }
  const seen = placed(shown.layout, world);
  return { ...shown, world, seen, change: changed(shown.seen, seen) };
}

function withAppWindow(shown: Shown, app: AppId): Shown {
  const count = shown.count + 1;
  return { ...withWorld(shown, withWindow(shown.world, nextWindow(shown.world, app, APPS[app].name, count))), count };
}

/** From here on, nothing has been seen before. */
function afresh(shown: Shown): Shown {
  return { ...shown, seen: placed(shown.layout, shown.world), change: undefined };
}

function started(start: OverviewStart): Shown {
  const { layout, set, isOpen, opened = [], closed = [] } = start;
  const world = worldOf(set);
  const first: Shown = { layout, set, isOpen, world, seen: placed(layout, world), change: undefined, count: 0 };
  return closed.reduce((shown, id) => withWorld(shown, withoutWindow(shown.world, id)), opened.reduce(withAppWindow, first));
}

export function useOverview(start: OverviewStart): Overview {
  const [shown, setShown] = useState(() => started(start));

  return {
    ...shown,
    at: placed(shown.layout, shown.world),
    onLayout: layout => setShown(s => afresh({ ...s, layout, world: reopened(s.world) })),
    onSet: set => setShown(s => afresh({ ...s, set, world: worldOf(set) })),
    onOpenChange: isOpen => setShown(s => (isOpen ? withWorld({ ...s, isOpen }, reopened(s.world)) : { ...s, isOpen, change: undefined })),
    onDesktop: desktop => setShown(s => afresh({ ...s, world: { ...s.world, desktop } })),
    onOpenWindow: app => setShown(s => withAppWindow(s, app)),
    onGoTo: id => setShown(s => ({ ...s, isOpen: false, change: undefined, world: inFront(s.world, id) })),
    onClose: id => setShown(s => withWorld(s, withoutWindow(s.world, id))),
    onMoveFront: () => setShown(s => {
      const front = s.world.order.filter(id => s.world.windows.some(w => w.id === id && w.desktop === s.world.desktop)).at(-1);
      // To the other side of the screen, and back.
      const across = ([x, y, w, h]: Rect): Rect => [SCREEN_W - x - w, y, w, h];
      return withWorld(s, { ...s.world, windows: s.world.windows.map(w => (w.id === front ? { ...w, rect: across(w.rect) } : w)) });
    }),
  };
}
