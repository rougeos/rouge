// How the menu bar gives out its room (T606, a proposal for the design round): where the menus, the
// status items and the now playing item go, all worked out in one step from the widths their words
// have (barMeasure.tsx), so that a change of the menus, of the screen or of what plays moves each
// of them once.
//
// The menus fill the bar from its start. With a camera housing, the first one that would reach it
// goes on after it, with those that follow. The status items then give way, the one nearest the
// menus first; the clock stays. If the menus are still too long, the last of them go into one more
// menu at their end (the owner, 2026-12-27: "let's have an overflow menu").
//
// What plays never moves a menu: the now playing item is given what is left. It sits in the middle
// of the screen while there is room for it there, else at the end of what the menus leave free,
// beside the status items; with little room as its artwork and its level alone, as beside a
// housing; with none, not at all. While it plays, the status items give way to the least of it, and
// it goes only when that does not fit either; paused, it gives way before them.

//
// Types.
//

/** The part of the bar in which no menu and no status item is laid out, in points from its start. */
export interface BarMiddle {
  readonly x: number;
  readonly w: number;
}

/** The widths of what the bar draws, in points. */
export interface BarWidths {
  /** The app's name, in its sides. */
  readonly name: number;
  /** Each menu's title, in its sides. */
  readonly titles: readonly number[];
  readonly clock: number;
  /** What plays: its title, its artist and its level. */
  readonly song: { readonly title: number; readonly artist: number; readonly level: number };
}

/** The now playing item's place in a bar without a housing: its own box, in points from the
 *  screen's start. */
export interface NowPlayingRoom {
  readonly x: number;
  readonly w: number;
  /** With its title and artist, or its artwork and level alone. */
  readonly look: "whole" | "small";
  /** The widest its title and artist may be drawn. */
  readonly textMax: number;
  /** In the middle of the screen, or at the end of what the menus leave free. */
  readonly place: "middle" | "end";
  /** It is there at once, without travelling: it was nowhere, or it only follows the screen's edge as
   *  the screen is narrowed or widened. */
  readonly isAtOnce?: boolean;
}

export interface BarPlaces {
  /** The first title after the housing, and the space before it. */
  readonly after: { readonly title: number; readonly space: number } | undefined;
  /** How many of the app's menus have their title in the bar; the others are in the last menu. */
  readonly titleCount: number;
  /** How many of the status items before the clock are shown, counted from the clock. */
  readonly statusCount: number;
}

export interface BarLayout extends BarPlaces {
  /** Where the now playing item goes without a housing; undefined where it has no room. */
  readonly song: NowPlayingRoom | undefined;
}

export interface BarAsked {
  readonly widths: BarWidths;
  readonly width: number;
  /** The bar's padding before its first item and after its last. */
  readonly start: number;
  readonly end: number;
  /** Taken by a camera housing and what sits beside it; undefined on a screen without one. */
  readonly middle: BarMiddle | undefined;
  readonly isPlaying: boolean;
  /** How many status items there are before the clock. */
  readonly statusItems: number;
  /** The now playing item's place before the screen's width changed, "none" if it had no room:
   *  it takes a roomier one only with some to spare. Undefined after any other change. */
  readonly was: NowPlayingRoom["place"] | "small" | "none" | undefined;
}

//
// Constants.
//

/** The widest the item is in the bar. */
export const NOW_PLAYING_MAX = 380;

/** What the item takes besides its texts: its 8 pt sides, its artwork and three 8 pt gaps. */
const SONG_CHROME = 8 + 16 + 8 + 8 + 8;

/** What NOW_PLAYING_MAX keeps of itself for what is not text. */
export const NOW_PLAYING_NOT_TEXT = 16 + 16 + 8 + 8 + 10;

/** The narrowest the item is with a title: less would show a word or two of it. */
const WHOLE_MIN = 180;

/** Its artwork and its level alone, in its 8 pt sides. */
export const NOW_PLAYING_SMALL_W = 52;

/** The title's share of the text's widest (NowPlayingTitle). */
const TITLE_SHARE = 0.62;

/** The room to spare before a roomier place is taken back as the screen changes width: more than
 *  the width slider's step, so that a step back and forth changes nothing. */
const MARGIN = 24;

/** The system menu's mark at the bar's start: an icon in 8 pt sides. */
const MARK_W = 16 + 2 * 8;

/** The last menu's title: an icon in a title's 8 pt sides. */
const MORE_W = 16 + 2 * 8;

/** The space between two items of the bar (its `gap-0.5`). */
const GAP = 2;

/** What one status item takes: its icon, and the row's `gap-3`. */
const STATUS_ITEM = 16 + 12;

/** The status row's sides (`px-2`), which it takes besides its items and the clock. */
const STATUS_SIDES = 2 * 8;

const RANK = { none: 0, small: 1, end: 2, middle: 3 } as const;

//
// Functions.
//

function songIn(free: { readonly start: number; readonly end: number }, asked: BarAsked): NowPlayingRoom | undefined {
  const { width, widths, was } = asked;
  const spare = (rank: number) => (was !== undefined && RANK[was] < rank ? MARGIN : 0);
  const middle = width / 2;
  const around = 2 * Math.min(middle - free.start, free.end - middle);
  const room = free.end - free.start;
  const whole = (avail: number) => {
    const textMax = avail - NOW_PLAYING_NOT_TEXT;
    const title = Math.min(widths.song.title, Math.round(textMax * TITLE_SHARE));
    const artist = Math.min(widths.song.artist, Math.round(textMax * (1 - TITLE_SHARE)) - 8);
    return { w: Math.min(avail, SONG_CHROME + title + artist + widths.song.level), textMax, look: "whole" as const };
  };

  if (around >= WHOLE_MIN + spare(RANK.middle)) {
    const item = whole(Math.min(NOW_PLAYING_MAX, around));
    return { ...item, x: middle - item.w / 2, place: "middle" };
  }
  if (room >= WHOLE_MIN + spare(RANK.end)) {
    const item = whole(Math.min(NOW_PLAYING_MAX, room));
    return { ...item, x: free.end - item.w, place: "end" };
  }
  if (room >= NOW_PLAYING_SMALL_W + spare(RANK.small)) {
    return { x: free.end - NOW_PLAYING_SMALL_W, w: NOW_PLAYING_SMALL_W, look: "small", textMax: 0, place: "end" };
  }
  return undefined;
}

export function barLayoutIn(asked: BarAsked): BarLayout {
  const { widths, width, start, end, middle, isPlaying, statusItems } = asked;
  const startsAt = start + MARK_W + GAP + widths.name + GAP;
  const place = (row: readonly number[]) => {
    let x = startsAt;
    let after: BarPlaces["after"] = undefined;
    for (const [title, w] of row.entries()) {
      if (middle && after === undefined && x + w > middle.x) {
        after = { title, space: middle.x + middle.w - x };
        x = middle.x + middle.w;
      }
      x += w + GAP;
    }
    return { after, end: middle ? Math.max(x, middle.x + middle.w) : x };
  };

  // Where the menus end at the latest: at the clock, with every status item gone.
  const last = width - end - STATUS_SIDES - widths.clock;
  let titleCount = widths.titles.length;
  let at = place(widths.titles);
  while (at.end > last && titleCount > 0) {
    titleCount -= 1;
    at = place([...widths.titles.slice(0, titleCount), MORE_W]);
  }
  // With the last menu out, what is left over is less than a title: it stays empty, or what plays
  // would come and go with the bar's width. The status items have gone before what plays does, and
  // do not come back when it goes too.
  const hasMore = titleCount < widths.titles.length;
  const kept = !middle && isPlaying ? NOW_PLAYING_SMALL_W : 0;
  const statusCount = hasMore ? 0 : Math.max(0, Math.min(statusItems, Math.floor((last - at.end - kept) / STATUS_ITEM)));
  const free = { start: hasMore ? last : at.end, end: last - statusCount * STATUS_ITEM };
  return { after: at.after, titleCount, statusCount, song: middle ? undefined : songIn(free, asked) };
}
