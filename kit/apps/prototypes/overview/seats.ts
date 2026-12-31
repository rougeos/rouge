// Who sits where in the overview of every window (T801): a seat for each app and a slot for each of its
// windows, which they keep. Plain arithmetic with no drawing, so that a test can say what moves when a
// window opens or closes (test/overview.test.mjs).
//
// A grid grows at its end alone: a new column at the far side, then a new row at the bottom. So a seat's
// column and row never change, whatever the grid's size.

//
// Types.
//

/** Columns and rows. */
export type Grid = readonly [number, number];
/** By who sits there, their number: 0 is the first seat. */
export type Seats = Readonly<Record<string, number>>;

//
// Functions.
//

/** The grid after `steps` have all been used goes on in the same way: a column, then a row. */
export function gridAt(steps: readonly Grid[], step: number): Grid {
  const last = steps.length - 1;
  if (step <= last) {
    return steps[step]!;
  }
  const more = step - last;
  return [steps[last]![0] + Math.ceil(more / 2), steps[last]![1] + Math.floor(more / 2)];
}

/** The first step with room for seat `seat`. */
export function stepFor(steps: readonly Grid[], seat: number): number {
  for (let step = 0; ; step++) {
    const [columns, rows] = gridAt(steps, step);
    if (columns * rows > seat) {
      return step;
    }
  }
}

/** The column and the row of a seat, the same in every grid that has it. */
export function cellOf(steps: readonly Grid[], seat: number): readonly [number, number] {
  const step = stepFor(steps, seat);
  const [columns, rows] = gridAt(steps, step);
  const [oldColumns, oldRows] = step === 0 ? [0, 0] : gridAt(steps, step - 1);
  let left = seat - oldColumns * oldRows;
  // The new columns beside the old rows, from the top; then the new rows, all across.
  const beside = (columns - oldColumns) * oldRows;
  if (left < beside) {
    return [oldColumns + Math.floor(left / oldRows), left % oldRows];
  }
  left -= beside;
  return [left % columns, oldRows + Math.floor(left / columns)];
}

/** The lowest number that nobody in `taken` has. */
export function freeSeat(taken: Iterable<number>): number {
  const all = new Set(taken);
  let seat = 0;
  while (all.has(seat)) {
    seat++;
  }
  return seat;
}

/** When a smaller grid has room for all, those outside it move into its free seats, in their order.
 *  Everybody else stays. */
export function settled(steps: readonly Grid[], seats: Seats): Seats {
  const ids = Object.keys(seats).sort((a, b) => seats[a]! - seats[b]!);
  if (ids.length === 0) {
    return seats;
  }
  const [columns, rows] = gridAt(steps, stepFor(steps, ids.length - 1));
  const room = columns * rows;
  const after: Record<string, number> = {};
  for (const id of ids.filter(one => seats[one]! < room)) {
    after[id] = seats[id]!;
  }
  for (const id of ids.filter(one => seats[one]! >= room)) {
    after[id] = freeSeat(Object.values(after));
  }
  return after;
}
