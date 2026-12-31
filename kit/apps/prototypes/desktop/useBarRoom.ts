// Where the menus and the status items of the menu bar go when there are more than fit (T606, a
// proposal for the design round). The menus fill the bar from its start. With a camera housing, the
// first one that would reach it goes on after it, with those that follow. The status items then
// give way, the one nearest the menus first; the clock stays. If the menus are still too long, the
// last of them go into one more menu at their end (the owner, 2026-12-27: "let's have an overflow
// menu").
//
// What plays never moves a menu: the now playing item is given what is left (nowPlayingRoomIn). While
// it plays, the status items give way to the least of it, and it goes only when that does not fit
// either; paused, it gives way before them.
//
// The titles and the clock are as wide as their words, so their widths are read once they are drawn.
// Only what does not depend on this layout is read: a frame may still show the one before it.
import { native, type HostNode } from "@rouge-kit/react";
import { useEffect, useRef, useState, type RefObject } from "react";

//
// Types.
//

/** The part of the bar in which no menu and no status item is laid out, in points from its start. */
export interface BarMiddle {
  readonly x: number;
  readonly w: number;
}

/** What the menus and the status items leave free, in points from the bar's start. */
export interface BarFree {
  readonly start: number;
  readonly end: number;
}

/** How a bar lays out what it holds by the room there is. */
export interface BarRoomAsked {
  /** Taken by a camera housing and what sits beside it; undefined on a screen without one. */
  readonly middle: BarMiddle | undefined;
  /** The least that is kept free beside the status items while there is room for it: what plays. */
  readonly kept: number;
  readonly onFree: (free: BarFree) => void;
}

export interface BarRoom {
  readonly barRef: RefObject<HostNode | null>;
  readonly clockRef: RefObject<HostNode | null>;
  /** The ref of a title's place, by the title. */
  readonly titleRef: (title: string) => (node: HostNode | null) => void;
  /** The space before a title (or before the last menu, MORE): across the middle for the first one
   *  after it, else none. */
  readonly spaceBefore: (title: string) => number;
  /** How many of the app's menus have their title in the bar; the others are in the last menu. */
  readonly titleCount: number;
  /** How many of the status items before the clock are shown, counted from the clock. */
  readonly statusCount: number;
}

interface Places {
  /** The first title after the middle, and the space before it. */
  readonly after: { readonly title: string; readonly space: number } | undefined;
  readonly titleCount: number;
  readonly statusCount: number;
  readonly free: BarFree | undefined;
}

//
// Constants.
//

/** The menu that holds the menus with no room, as the hook names it. */
export const MORE = "more";

/** Its title's width: an icon in a title's 8 pt sides. */
const MORE_W = 16 + 2 * 8;

/** The space between two titles (the bar's `gap-0.5`). */
const TITLE_GAP = 2;

/** What one status item takes: its icon, and the row's `gap-3`. */
const STATUS_ITEM = 16 + 12;

/** The status row's sides (`px-2`), which it takes besides its items and the clock. */
const STATUS_SIDES = 2 * 8;

/** How long after a change the places are read, and how often again until all are drawn. */
const READ_MS = 30;
const READ_TRIES = 40;

//
// Hook.
//

/** `titles`: the app's menus, in order; `size` and `end`: the bar's width and height, and the padding at
 *  its end; `items`: how many status items there are before the clock. Undefined `asked`: nothing is
 *  read and nothing moves. */
export const useBarRoom = (asked: BarRoomAsked | undefined, titles: readonly string[], size: readonly [number, number], end: number, items: number): BarRoom => {
  const [width, height] = size;
  const barRef = useRef<HostNode | null>(null);
  const clockRef = useRef<HostNode | null>(null);
  const drawn = useRef(new Map<string, HostNode>());
  const widths = useRef(new Map<string, number>());
  const refs = useRef(new Map<string, (node: HostNode | null) => void>());
  const [version, setVersion] = useState(0);
  const [places, setPlaces] = useState<Places>({ after: undefined, titleCount: titles.length, statusCount: items, free: undefined });
  const shown = useRef(places);
  shown.current = places;
  const middle = asked?.middle;

  /** Reads what is drawn and lays it out; false while something is not drawn yet. */
  const read = (): boolean => {
    const bar = barRef.current && native.rect(barRef.current);
    const clock = clockRef.current && native.rect(clockRef.current);
    const boxes = titles.map(title => ({ title, r: drawn.current.has(title) ? native.rect(drawn.current.get(title)!) : null }));
    if (!bar || !clock || !(bar[3] > 0) || !(clock[2] > 0) || !boxes[0]?.r || !(boxes[0].r[2] > 0)) {
      return false;
    }
    // The canvas may be zoomed: the places are read in the window's points. By the height, since the
    // width drawn may still be the one before.
    const scale = height / bar[3];
    for (const { title, r } of boxes) {
      if (r && r[2] > 0) {
        widths.current.set(title, r[2] * scale);
      }
    }
    if (titles.some(title => !widths.current.has(title))) {
      if (shown.current.titleCount < titles.length) {
        setPlaces({ ...shown.current, titleCount: titles.length });
      }
      return false;
    }

    const was = shown.current;
    const startsAt = (boxes[0].r[0] - bar[0]) * scale - (was.after?.title === titles[0] ? was.after.space : 0);
    const place = (row: readonly { readonly title: string; readonly w: number }[]) => {
      let x = startsAt;
      let after: Places["after"] = undefined;
      for (const { title, w } of row) {
        if (middle && after === undefined && x + w > middle.x) {
          after = { title, space: middle.x + middle.w - x };
          x = middle.x + middle.w;
        }
        x += w + TITLE_GAP;
      }
      return { after, end: middle ? Math.max(x, middle.x + middle.w) : x };
    };
    const row = titles.map(title => ({ title, w: widths.current.get(title)! }));
    // Where the menus end at the latest: at the clock, with every status item gone.
    const last = width - end - STATUS_SIDES - clock[2] * scale;
    let titleCount = titles.length;
    let at = place(row);
    while (at.end > last && titleCount > 0) {
      titleCount -= 1;
      at = place([...row.slice(0, titleCount), { title: MORE, w: MORE_W }]);
    }
    const room = last - at.end;
    const kept = asked?.kept ?? 0;
    // With the last menu out, what is left over is less than a title: it stays empty, or what plays
    // would come and go with the bar's width.
    const hasMore = titleCount < titles.length;
    // While something plays, the status items have gone before it does, and do not come back when it
    // goes too.
    const statusCount = hasMore ? 0 : Math.max(0, Math.min(items, Math.floor((room - kept) / STATUS_ITEM)));
    const free = { start: hasMore ? last : at.end, end: last - statusCount * STATUS_ITEM };
    const isNear = (a: number | undefined, b: number | undefined) => Math.abs((a ?? 0) - (b ?? 0)) < 0.5;
    const isSame = was.statusCount === statusCount && was.titleCount === titleCount && was.after?.title === at.after?.title && isNear(was.after?.space, at.after?.space)
      && was.free !== undefined && isNear(was.free.start, free.start) && isNear(was.free.end, free.end);
    if (!isSame) {
      setPlaces({ after: at.after, titleCount, statusCount, free });
      asked?.onFree(free);
    }
    return true;
  };

  const isAsked = asked !== undefined;
  useEffect(() => {
    if (!isAsked) {
      return undefined;
    }
    let tries = 0;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const again = () => {
      tries += 1;
      if (!read() && tries < READ_TRIES) {
        timer = setTimeout(again, READ_MS);
      }
    };
    timer = setTimeout(again, READ_MS);
    return () => clearTimeout(timer);
  }, [version, isAsked, titles.join("\n"), middle?.x, middle?.w, asked?.kept, width, height, end, items]);

  const titleRef = (title: string) => {
    const known = refs.current.get(title);
    if (known) {
      return known;
    }
    const ref = (node: HostNode | null) => {
      if (node) {
        drawn.current.set(title, node);
      } else {
        drawn.current.delete(title);
      }
      setVersion(v => v + 1);
    };
    refs.current.set(title, ref);
    return ref;
  };

  return {
    barRef,
    clockRef,
    titleRef,
    spaceBefore: title => (middle && places.after?.title === title ? places.after.space : 0),
    titleCount: Math.min(places.titleCount, titles.length),
    statusCount: places.statusCount,
  };
};
