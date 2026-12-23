// The emoji grid as the list draws it (T616): sections of emoji cut into rows of a fixed number
// of cells, each section under a header row, and the moves of the arrow keys between cells. The
// list is a template list (kit/docs/lists.md), so a row is a flat record: the texts and names of
// its cells as fields, and which of its cells is selected.
import type { CategoryId, Emoji } from "./emoji.ts";

//
// Types.
//

/** A section of the grid: the recently used emoji, a category, or the results of a search. */
export type SectionId = CategoryId | "recent" | "results";

export interface Section {
  readonly id: SectionId;
  readonly emoji: readonly Emoji[];
}

/** A cell's place: its section and its emoji's text (the same emoji may be in two sections). */
export type CellKey = string;

/** A row of the list. A field per cell, since a template binds fields, not arrays. */
export interface GridRecord {
  readonly key: string;
  readonly isHeader: boolean;
  /** The header's words, or the section's for an emoji row. */
  readonly title: string;
  /** The emoji row's cells, as drawn (with their tone) and as named; "" for no cell. */
  readonly c0: string; readonly c1: string; readonly c2: string; readonly c3: string; readonly c4: string;
  readonly c5: string; readonly c6: string; readonly c7: string; readonly c8: string; readonly c9: string;
  readonly n0: string; readonly n1: string; readonly n2: string; readonly n3: string; readonly n4: string;
  readonly n5: string; readonly n6: string; readonly n7: string; readonly n8: string; readonly n9: string;
  /** The selected cell's column in this row, -1 for none. */
  readonly sel: number;
}

export interface GridCell {
  readonly key: CellKey;
  readonly emoji: Emoji;
  readonly section: SectionId;
}

export interface GridModel {
  readonly records: readonly GridRecord[];
  /** The emoji rows' cells, row by row, in reading order. */
  readonly rows: readonly (readonly GridCell[])[];
  /** Each cell by its key: its emoji row's index, its column, and its row's record key. */
  readonly places: ReadonlyMap<CellKey, { readonly row: number; readonly column: number; readonly record: string; readonly cell: GridCell }>;
  /** The key of each section's header record, to show it. */
  readonly headers: ReadonlyMap<SectionId, string>;
  /** The cells of each emoji row, by its record's key (a press names the record and a column). */
  readonly byRecord: ReadonlyMap<string, readonly GridCell[]>;
}

export interface GridText {
  readonly title: (id: SectionId) => string;
  /** The emoji as drawn: in its tone, or the stand-in a picture draws. */
  readonly glyph: (emoji: Emoji) => string;
  readonly label: (emoji: Emoji) => string;
}

/** The keys that move the selection. */
export type Move = "ArrowLeft" | "ArrowRight" | "ArrowUp" | "ArrowDown" | "PageUp" | "PageDown" | "Home" | "End";

//
// Constants.
//

/** The most cells a row has: the template has a field for each. */
export const MAX_COLUMNS = 10;

const EMPTY_CELLS = { c0: "", c1: "", c2: "", c3: "", c4: "", c5: "", c6: "", c7: "", c8: "", c9: "", n0: "", n1: "", n2: "", n3: "", n4: "", n5: "", n6: "", n7: "", n8: "", n9: "" };

//
// Helpers.
//

export const cellKey = (section: SectionId, emoji: Emoji): CellKey => `${section}:${emoji.text}`;

/** The cell selected in `sections`: `wanted` if they hold it, else the first. */
export function selectionIn(sections: readonly Section[], wanted: CellKey | undefined): CellKey | undefined {
  if (wanted !== undefined && sections.some((s) => s.emoji.some((e) => cellKey(s.id, e) === wanted))) {
    return wanted;
  }
  const first = sections.find((s) => s.emoji.length > 0);
  return first ? cellKey(first.id, first.emoji[0]) : undefined;
}

/** The rows of `sections`, `columns` cells to a row; a section with one emoji row or more gets a
 *  header unless it is the only one (search results stand alone). */
export function gridOf(sections: readonly Section[], columns: number, selected: CellKey | undefined, text: GridText): GridModel {
  const records: GridRecord[] = [];
  const rows: GridCell[][] = [];
  const places = new Map<CellKey, { row: number; column: number; record: string; cell: GridCell }>();
  const headers = new Map<SectionId, string>();
  const byRecord = new Map<string, GridCell[]>();
  const shown = sections.filter((s) => s.emoji.length > 0);
  for (const section of shown) {
    const title = text.title(section.id);
    if (shown.length > 1) {
      const key = `h:${section.id}`;
      headers.set(section.id, key);
      records.push({ key, isHeader: true, title, ...EMPTY_CELLS, sel: -1 });
    }
    for (let start = 0; start < section.emoji.length; start += columns) {
      const record = `r:${section.id}:${start}`;
      const cells = section.emoji.slice(start, start + columns).map((emoji) => ({ key: cellKey(section.id, emoji), emoji, section: section.id }));
      const fields: Record<string, string> = {};
      cells.forEach((cell, column) => {
        fields[`c${column}`] = text.glyph(cell.emoji);
        fields[`n${column}`] = text.label(cell.emoji);
        places.set(cell.key, { row: rows.length, column, record, cell });
      });
      const sel = cells.findIndex((c) => c.key === selected);
      records.push({ key: record, isHeader: false, title, ...EMPTY_CELLS, ...fields, sel });
      rows.push(cells);
      byRecord.set(record, cells);
    }
  }
  return { records, rows, places, headers, byRecord };
}

/** Where an arrow key takes the selection. Left and right run through the cells in reading
 *  order, across rows and sections; up and down keep the column, or take the last cell of a
 *  shorter row. `isRtl` swaps left and right, so that the keys follow what is drawn. */
export function move(grid: GridModel, from: CellKey | undefined, key: Move, pageRows: number, isRtl: boolean): CellKey | undefined {
  const first = grid.rows[0]?.[0]?.key;
  const lastRow = grid.rows[grid.rows.length - 1];
  const last = lastRow?.[lastRow.length - 1]?.key;
  const place = from !== undefined ? grid.places.get(from) : undefined;
  if (!place) {
    return first;
  }
  const at = (row: number, column: number) => {
    const r = grid.rows[Math.max(0, Math.min(grid.rows.length - 1, row))];
    return r[Math.min(column, r.length - 1)].key;
  };
  const flat = grid.rows.flat();
  const index = flat.findIndex((c) => c.key === from);
  const forward = (key === "ArrowRight") !== isRtl;
  switch (key) {
    case "ArrowLeft":
    case "ArrowRight":
      return flat[Math.max(0, Math.min(flat.length - 1, index + (forward ? 1 : -1)))].key;
    case "ArrowUp":
      return at(place.row - 1, place.column);
    case "ArrowDown":
      return at(place.row + 1, place.column);
    case "PageUp":
      return at(place.row - pageRows, place.column);
    case "PageDown":
      return at(place.row + pageRows, place.column);
    case "Home":
      return first;
    case "End":
      return last;
  }
}
