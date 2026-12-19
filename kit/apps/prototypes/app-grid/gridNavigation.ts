// How the keyboard moves the selection over a paged grid (T204), as a plain function of where it
// is, so that the canvas, the behaviour check and the unit test read the same rules:
// - Left and Right walk the reading order: across a row, then on to the next row's first cell
//   (Launchpad's and GNOME's order), and from a page's last cell to the next page's first.
// - Up and Down move within the column on the page; Down onto a short last row lands on its last
//   cell; past the first or the last row they stop (the page does not turn by Up and Down).
// - Page Up and Page Down turn a page, keeping the place on it; Home and End go to the first and
//   the last cell.
// Cells are numbered across the whole grid; a page holds `columns * rows` of them.

//
// Types.
//

export type GridKey = "ArrowLeft" | "ArrowRight" | "ArrowUp" | "ArrowDown" | "PageUp" | "PageDown" | "Home" | "End";

export interface GridShape {
  readonly columns: number;
  readonly rows: number;
  readonly count: number;
}

//
// Constants.
//

export const GRID_KEYS: readonly GridKey[] = ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "PageUp", "PageDown", "Home", "End"];

//
// Functions.
//

/** The page a cell is on. */
export const pageOf = (index: number, shape: GridShape): number => Math.floor(index / (shape.columns * shape.rows));

/** How many pages the grid has (at least one, empty or not). */
export const pageCount = (shape: GridShape): number => Math.max(1, Math.ceil(shape.count / (shape.columns * shape.rows)));

/** Where `key` takes the selection from `index`. With nothing in the grid, nowhere (-1). The
 *  reading direction is left to right here; a right-to-left grid swaps Left and Right. */
export function moveInGrid(index: number, key: GridKey, shape: GridShape): number {
  const { columns, rows, count } = shape;
  if (count === 0) {
    return -1;
  }
  const at = Math.min(Math.max(index, 0), count - 1);
  const perPage = columns * rows;
  const page = Math.floor(at / perPage);
  const onPage = at - page * perPage;
  const row = Math.floor(onPage / columns);
  const pageStart = page * perPage;
  const pageEnd = Math.min(count, pageStart + perPage) - 1;
  switch (key) {
    case "ArrowLeft":
      return Math.max(0, at - 1);
    case "ArrowRight":
      return Math.min(count - 1, at + 1);
    case "ArrowUp":
      return row === 0 ? at : at - columns;
    case "ArrowDown": {
      if (row === rows - 1) {
        return at;
      }
      const below = at + columns;
      if (below <= pageEnd) {
        return below;
      }
      // A short last row under this one: its last cell, if there is a row below at all.
      const lastRow = Math.floor((pageEnd - pageStart) / columns);
      return row < lastRow ? pageEnd : at;
    }
    case "PageUp":
      return page === 0 ? 0 : (page - 1) * perPage + onPage;
    case "PageDown": {
      const pages = Math.ceil(count / perPage);
      if (page >= pages - 1) {
        return count - 1;
      }
      return Math.min(count - 1, (page + 1) * perPage + onPage);
    }
    case "Home":
      return 0;
    case "End":
      return count - 1;
  }
  return at;
}
