// The framed list's arithmetic (list.tsx, `variant="framed"`): its sections' rows, where each item
// stands under the headings, how high the frame is, and what in an app's items is a mistake. Pure
// functions, so they are tested without a window.
import type { ListItem, ListSection } from "./list.tsx";

/** A row of an app, a printer, an account: one line. */
export const FRAMED_ROW = 36;
export const FRAMED_HEADING = 28;
/** Above the first row and below the last, and the room a row brought into view keeps (the list's
 *  `py-1`, listFramedRows.tsx). */
export const FRAMED_ENDS = 4;
/** The most a framed list is high. */
export const FRAMED_MOST = 268;

const flat = new WeakMap<readonly ListSection[], readonly ListItem[]>();

/** The items of the sections in order: the same list for the same sections. */
export function sectionItems(sections: readonly ListSection[]): readonly ListItem[] {
  let items = flat.get(sections);
  if (!items) {
    items = sections.flatMap(section => section.items);
    flat.set(sections, items);
  }
  return items;
}

/** Where each item's row begins, from the first row's top, and after them where the last one ends. A
 *  section with no items has no heading. */
export function framedTops(sections: readonly ListSection[]): number[] {
  const tops: number[] = [];
  let top = 0;
  for (const section of sections) {
    if (section.items.length > 0 && section.title !== "") {
      top += FRAMED_HEADING;
    }
    for (let i = 0; i < section.items.length; i++) {
      tops.push(top);
      top += FRAMED_ROW;
    }
  }
  tops.push(top);
  return tops;
}

/** The frame's height: all of the rows, or as many as fit with the last cut in half, which says that
 *  there is more. With no items, the most there is, for what is said in their place. */
export function framedHeight(tops: readonly number[]): number {
  const all = tops[tops.length - 1]! + 2 * FRAMED_ENDS;
  if (tops.length === 1) {
    return FRAMED_MOST;
  }
  if (all <= FRAMED_MOST) {
    return all;
  }
  let cut = FRAMED_ENDS;
  for (const top of tops.slice(0, -1)) {
    const middle = FRAMED_ENDS + top + FRAMED_ROW / 2;
    if (middle <= FRAMED_MOST) {
      cut = middle;
    }
  }
  return cut;
}

/** What is wrong in an app's sections, said in development. */
export function framedFaults(sections: readonly ListSection[]): string[] {
  const faults: string[] = [];
  const seen = new Set<string>();
  for (const item of sectionItems(sections)) {
    if (seen.has(item.id)) {
      faults.push(`two items of a framed list have the id ${JSON.stringify(item.id)}: ids are the list's, across its sections`);
    }
    seen.add(item.id);
    if (item.spoken !== undefined && !String(item.spoken).includes(String(item.title))) {
      faults.push(`the spoken words of ${JSON.stringify(item.id)} leave out its title: a screen reader hears all that is drawn, and may hear more`);
    }
  }
  return faults;
}
