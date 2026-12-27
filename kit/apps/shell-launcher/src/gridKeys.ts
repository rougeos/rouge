// How the keyboard moves the selection over the pages of the grid (T204, kit/design/app-grid.md), as
// a plain function of where it is:
// - Left and Right walk the reading order: over a row, on to the next one, and from a page's last
//   cell to the next page's first.
// - Up and Down keep the column on the page. Down to a shorter last row lands on its last cell. Down
//   from the last row stays. Up from the first row leaves the grid: the field has the keyboard.
// - Page Up and Page Down turn the page and keep the place on it. Home and End go to the first cell
//   and the last.
// - With nothing selected, any of them but Up selects: the page's first cell, for Home the grid's
//   first and for End its last.

//
// Constants.
//

export const COLUMNS = 5;
export const ROWS = 4;
export const PER_PAGE = COLUMNS * ROWS;
export const GRID_KEYS = ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "PageUp", "PageDown", "Home", "End"] as const;

//
// Types.
//

export type GridKey = (typeof GRID_KEYS)[number];

//
// Functions.
//

/** How many pages `count` cells take, at least one. */
export const pageCount = (count: number): number => Math.max(1, Math.ceil(count / PER_PAGE));

/** The cell that `key` selects from cell `at` of `count`, and -1 for none. `page` is the one shown,
 *  which counts when no cell is selected (`at` is -1). */
export function moveInGrid(at: number, key: GridKey, count: number, page: number): number {
  const last = count - 1;
  if (count === 0) {
    return -1;
  }
  if (key === "Home") {
    return 0;
  }
  if (key === "End") {
    return last;
  }
  if (at < 0) {
    return key === "ArrowUp" ? -1 : Math.min(last, page * PER_PAGE);
  }
  const start = Math.floor(at / PER_PAGE) * PER_PAGE;
  const pageEnd = Math.min(last, start + PER_PAGE - 1);
  switch (key) {
    case "ArrowLeft":
      return Math.max(0, at - 1);
    case "ArrowRight":
      return Math.min(last, at + 1);
    case "ArrowUp":
      return at - start < COLUMNS ? -1 : at - COLUMNS;
    case "ArrowDown": {
      const isInLastRow = Math.floor((at - start) / COLUMNS) === Math.floor((pageEnd - start) / COLUMNS);
      return isInLastRow ? at : Math.min(pageEnd, at + COLUMNS);
    }
    case "PageUp":
      return start === 0 ? 0 : at - PER_PAGE;
    case "PageDown":
      return Math.min(last, at + PER_PAGE);
  }
}
