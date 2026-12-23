// Where the menus and the status items of the menu bar go when the bar's middle is taken, as by a
// camera housing (T606, a proposal for the design round). The menus fill the bar from its start;
// the first one that would reach the middle goes on after it, with those that follow. The status
// items then give way, the one nearest the menus first; the clock stays.
//
// The titles are as wide as their words, so their places are read once they are drawn, and again
// when a title comes or the middle changes. Without a middle, nothing is read and nothing moves.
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

export interface BarRoom {
  readonly barRef: RefObject<HostNode | null>;
  readonly statusRef: RefObject<HostNode | null>;
  /** The ref of a title's place, by the title. */
  readonly titleRef: (title: string) => (node: HostNode | null) => void;
  /** The space before a title: across the middle for the first one after it, else none. */
  readonly spaceBefore: (title: string) => number;
  /** How many of the status items before the clock are shown, counted from the clock. */
  readonly statusCount: number;
}

interface Places {
  /** The first title after the middle, and the space before it. */
  readonly after: { readonly title: string; readonly space: number } | undefined;
  readonly statusCount: number;
}

//
// Constants.
//

/** The space between two titles (the bar's `gap-0.5`). */
const TITLE_GAP = 2;

/** What one status item takes: its icon, and the row's `gap-3`. */
const STATUS_ITEM = 16 + 12;

/** How long after a change the places are read, and how often again until all are drawn. */
const READ_MS = 30;
const READ_TRIES = 40;

//
// Hook.
//

/** `width` and `end`: the bar's width and the padding at its end; `items`: how many status items
 *  there are before the clock. */
export const useBarRoom = (middle: BarMiddle | undefined, width: number, end: number, items: number): BarRoom => {
  const barRef = useRef<HostNode | null>(null);
  const statusRef = useRef<HostNode | null>(null);
  const titles = useRef(new Map<string, HostNode>());
  const refs = useRef(new Map<string, (node: HostNode | null) => void>());
  const [version, setVersion] = useState(0);
  const [places, setPlaces] = useState<Places>({ after: undefined, statusCount: items });
  const shown = useRef(places);
  shown.current = places;

  const read = (at: BarMiddle): boolean => {
    const bar = barRef.current && native.rect(barRef.current);
    const status = statusRef.current && native.rect(statusRef.current);
    const boxes = [...titles.current].map(([title, node]) => ({ title, r: native.rect(node) }));
    if (!bar || !status || !(bar[2] > 0) || !(status[2] > 0) || boxes.some(b => !b.r || !(b.r[2] > 0))) {
      return false;
    }
    // The canvas may be zoomed: the places are read in the window's points.
    const scale = width / bar[2];
    const row = boxes.map(b => ({ title: b.title, x: (b.r![0] - bar[0]) * scale, w: b.r![2] * scale })).sort((a, b) => a.x - b.x);
    let x = row.length > 0 ? row[0].x : 0;
    let after: Places["after"] = undefined;
    for (const { title, w } of row) {
      if (after === undefined && x + w > at.x) {
        after = { title, space: at.x + at.w - x };
        x = at.x + at.w;
      }
      x += w + TITLE_GAP;
    }
    const clock = status[2] * scale - shown.current.statusCount * STATUS_ITEM;
    const room = width - end - Math.max(x, at.x + at.w) - clock;
    const statusCount = Math.min(items, Math.max(0, Math.floor(room / STATUS_ITEM)));
    const was = shown.current;
    const isSame = was.statusCount === statusCount && was.after?.title === after?.title && Math.abs((was.after?.space ?? 0) - (after?.space ?? 0)) < 0.5;
    if (!isSame) {
      setPlaces({ after, statusCount });
    }
    return true;
  };

  const hasMiddle = middle !== undefined;
  useEffect(() => {
    if (middle === undefined) {
      setPlaces({ after: undefined, statusCount: items });
      return undefined;
    }
    let tries = 0;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const again = () => {
      tries += 1;
      if (!read(middle) && tries < READ_TRIES) {
        timer = setTimeout(again, READ_MS);
      }
    };
    timer = setTimeout(again, READ_MS);
    return () => clearTimeout(timer);
  }, [version, hasMiddle, middle?.x, middle?.w, width, end, items]);

  const titleRef = (title: string) => {
    const known = refs.current.get(title);
    if (known) {
      return known;
    }
    const ref = (node: HostNode | null) => {
      if (node) {
        titles.current.set(title, node);
      } else {
        titles.current.delete(title);
      }
      setVersion(v => v + 1);
    };
    refs.current.set(title, ref);
    return ref;
  };

  return {
    barRef,
    statusRef,
    titleRef,
    spaceBefore: title => (hasMiddle && places.after?.title === title ? places.after.space : 0),
    statusCount: hasMiddle ? places.statusCount : items,
  };
};
