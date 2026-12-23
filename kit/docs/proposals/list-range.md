# A list that is given only part of its rows

Design only, nothing built (T926). The apps side has read it and wants step 1 first; what it settled is in
the text (2026-12-23). The framework's coordinator reads it next.

**The need.** Notes reads its whole library again at every edit (T924). A list should be able to hold
only the rows around the ones in view, and still behave as the whole list: scroll bar, keys, selection.

**In short**

- **First, something smaller:** `List` should compare the records it makes, and send only those that
  differ. An edit among 3,000 notes then takes less than half the time, with no change to Notes.
- **A list takes a part of its rows with one prop, `range`:** the total, the place of the first row
  given, and a way to ask for others.
- **A row that is not loaded is never drawn.** The frame that needs it waits for it.
- **The price:** such a list can wait for a busy app, which a whole one never does. So it is for
  libraries of tens of thousands of rows, and not the default.

## What an edit costs

T924 stopped before the list. This is the real `List`, our React renderer and the live query, for one
edited title among 3,000 notes, a tenth of them untitled: the median time until the batch is handed to
the native module, and the records in it.

| Read again at the edit | `List` as it is | `List` comparing its records |
| --- | --- | --- |
| every row (today) | 10.8 ms, 3,000 records, 1.26 MB | 4.5 ms, 1 record |
| the changed row only (a trial) | 7.7 ms, 3,000 records | 2.9 ms, 1 record |
| 64 rows (a trial) | 0.3 ms, 64 records | 0.2 ms, 1 record |

80 edits a case, the best of at least three runs: the Mac was busy, and other runs took up to two and a
half times as long. The database is in memory, and a stand-in takes the native module's place, so receiving the batch
and drawing it come on top. The records are counted, and the same in every run.

**Why so many.** `List` takes an item for changed when it is another object, and Notes makes 3,000 new
ones at each render. Comparing the items' fields is not enough: a localized title (`Untitled`) is a new
object each time too, and 2,991 records were still sent. The record holds the finished text, so comparing
records is right in every case tried: a changed localized title, a value inside one, rows disabled and
enabled, another row selected. Each sent the rows it changed and no other.

At 20,000 notes, with that change, the three rows of the table are 37, 25 and 0.2 ms (one run each). That is where a
range is needed.

## The contract

```tsx
interface ListRange {
  /** How many rows the whole list has. */
  readonly total: number;
  /** The place in it of `items[0]`. */
  readonly first: number;
  /** The list is about to show these rows (`last` not included): give them in this render. */
  readonly onRows: (first: number, last: number) => void;
}

<TemplateList items={part} range={{ total, first, onRows }} keyField="id" rowHeight={46} row={…} />
```

## A row that is not loaded

- **Its place is exact.** Every row has the one `rowHeight`, so `total` alone gives the scroll bar and
  each row's place, and nothing jumps. With a range the app must give `List` its `rowHeight`, which it
  works out from all its items today.
- **Mostly it is loaded in time.** The list keeps up to 200 rows, and asks again when the rows in view
  come within a viewport of the edge, as `VirtualList` does.
- **Otherwise the frame waits** (a dragged scroll bar, End, a far reveal), as `VirtualList`'s does. It is
  late and whole (D70), with no placeholder (D76).
- **An app that does not answer in a second** gets the busy window, as today. Only there is a row empty.
- **A press reports its row's key**, never a place. The list keeps the records of the part before, for
  a press made just as the part moved.

## Keys, selection and names

`List` and `Table` ask the app three more things, each answered at once by a read of SQLite:
`keysAt(first, last)`, `placeOf(key)` and `find(typed, from)`.

| | With a range |
| --- | --- |
| Up, Down, and with Option | `keysAt` beside the cursor's place, or at an end |
| Home, End, Page keys | they scroll, by `total` |
| Typing a name | `find`, by today's rule: starts with, any case, goes round |
| Shift, Select All | `keysAt` over the stretch, keys only (step 5; single selection before) |
| A selected row that is not loaded | stays selected; dropped only when `placeOf` does not find it |
| `reveal` | `placeOf`, then the list goes to that place. The row and the part around it come from the same render |
| Opening far down | the first part is the one around the revealed row, so the first frame is right |
| `isDisabled` | not offered: the keys could not tell which rows to pass over. Instead, a lock on the whole list's selection, which is all Notes needs after a failed save: the note stays selected, and scrolling and screen readers go on |
| Screen readers | as today, they are given the rows that are drawn. New, and for every list: each row tells its place and the total, which no list does now |

## A row added above, and the query

The renderer keeps the first visible row still, by its key, when rows come in above it. It can only do
so if that row is in the new part. A part held by number (`OFFSET 2936`) loses it when many come in.

**So the part is held by a row**, the first visible one: read its place, then the rows around it. At the
top the part is held at 0, so a new note shows, as today. If the row is gone, the number
stays, but never past the last full part (a deletion can take the end of the list away).

That is the same for every app, so a hook beside `useLiveQuery` does it. The app writes the statements
(the rows, the total, and the three questions) and names the row to open at:

```tsx
const { items, range } = useLiveRange<NoteSummary>({ rows, total, keysAt, placeOf, find, params, tables, around });
```

- **No frame of the old rows.** `onRows` renders synchronously, and a query with new parameters runs in
  that render. The rows, `first` and `total` leave in one batch, which is applied whole.
- **One gap.** If another process writes between two of these reads, one frame can show a row twice or
  miss one. Each row still shows and reports its own record, and the next commit corrects it.

## What stays

A list without `range` works as today: it holds every row, asks nothing, never waits, and scrolls
while its app is busy. No caller changes.

## Steps

1. **`List` compares its records:** a few lines, and a check of the records sent in the cases above.
2. **`range` on `TemplateList` alone**, the smallest step of the range itself: the core, the backend and
   one component, no SQL. The wait exists for `VirtualList`; new is taking a template list's records in
   the middle of a frame. Checked on drawn frames with 3,000 generated records: the first, middle and
   last rows, a dragged scroll bar, 500 rows added above, with the app in a worker and on the interface
   thread.
3. **`useLiveRange`, and `List` with single selection**, on 3,000 notes with the selected one out of sight.
4. **Place and total for screen readers**, on every list.
5. **`Table`, Shift and Select All.**

**Recommended:** step 1 now, then a measurement in a real window with 3,000 notes, and step 2 judged on
that. Nobody knows yet how large libraries get: 3,000 is the measured case, 20,000 a likely import, and
100,000 a stress test. None of them is a limit (apps side).

## Not known yet

- **Reading only the changed row** saves another third with no range and no waiting. SQLite would have to
  say which row changed, not the writer, whose word T923 found unsafe. Not designed.
- **What `total` still costs.** The renderer asks for every row's key at each change of a list. To be
  measured at 100,000 rows in step 2, with how long a frame waits.
