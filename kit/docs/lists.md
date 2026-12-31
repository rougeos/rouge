# Lists

How long lists are drawn, and the rule they follow (spec 13, section 4; D70): **a frame never
shows a row slot that should have content and does not.** When scrolling reaches rows the core
does not have yet, the frame waits for them; a late frame is acceptable, an empty or stale row
is not. Two kinds of list meet the rule in different ways:

- **`<VirtualList>`**: rows rendered by React, in JavaScript. The core asks for the rows a frame
  needs and the frame waits until they arrive. Rendering ahead makes the wait rare.
- **`<TemplateList>`**: the row is written once in TSX and becomes a template; the core builds
  any row from the template and its record while drawing, with no JavaScript, so there is no
  wait at all. This is the answer for plain lists.

Measurements and the checks that enforce the rule are at the end of this page.

## Choosing a list

Both lists stay, as equals, and the choice is made case by case (D81; the owner, 2026-12-17:
"let's keep both. Let's make sure we document the pros/cons so that we can reach for one or the
other depending on the situation. For example: a simple dropdown should probably use the react
list, while a list of emails should use the TemplateList."). There are three ways to draw rows,
not two, because a short list needs no list component at all.

| | Plain React children | `<VirtualList>` (React list) | `<TemplateList>` |
| --- | --- | --- | --- |
| Who builds a row | React, every row, when the parent renders | React, for the rows around the view | The core, from a template and the row's record, while drawing |
| What a row may contain | Anything | Anything: hooks, state of its own, any event, a structure that depends on the data | Text bound to fields, styles chosen by a field, elements shown by a field (`when`), press handlers. Anything else is an error at the first render that names the element |
| Scrolling while the app's JavaScript is busy | Goes on (every row is already in the core) | Waits for its rows: about 350 ms stalled in a fling during a 500 ms handler, no blank row | Goes on: longest gap 47 ms in the same fling |
| Scrolling far or fast when the app is idle | Nothing to wait for | A frame may wait for JavaScript: a far jump waits a median of 26 ms, 77 ms at worst; flings do not wait | Never waits |
| Memory | Every row mounted, whatever is in view | About 8 KB a mounted row; at most 200 mounted, or five viewports of them | The records, and the rows near the view |
| A change of data | A React render of the list | A React render of the mounted rows | The records that changed, spliced by identity; no row function runs |
| Row height | Any, from the content | One height for every row (`rowHeight`) | `rowHeight` is the estimate for rows not yet built; a built row takes its content's height, which is what the Messages thread relies on. Not yet checked for long lists of very different rows (see below) |
| Writing it | Ordinary React | Ordinary React, one `renderRow` | A row function with the rules above; the components `List`, `Table` and `Sidebar` already are template lists |

**Reach for:**

- **Plain children** when the rows are few and bounded: a menu, a dropdown's options, a
  segmented control, a settings pane. Up to a few dozen rows there is nothing to virtualize, and
  every row is a full component. Our menus are built this way.
- **`<TemplateList>`** when the list is long, or its length is the user's data, and its rows are
  records shown the same way: emails, files, messages, tasks, a sidebar, a table. It is the one
  that scrolls whatever the app is doing, which is what a person notices most in a list they
  live in. Start from `List`, `Table` or `Sidebar` where they fit.
- **`<VirtualList>`** when the list is long and a row needs what a template cannot express: a row
  with state or hooks of its own, an event other than a press (a drag, a text field in the row),
  a row whose structure changes with its data; a long dropdown or picker with rich rows is the
  usual case. Accept that it scrolls only as fast as the app answers, and keep `renderRow` cheap.

A row that fails the template's rules is not a reason to give up a template list for a whole
screen of plain rows: say which rows are special first, since rendering a few special rows in
React inside a template list is designed (below, "What a template cannot express").

**What may change.** The template list is the one we expect to grow (the owner, 2026-12-17: "We
might also improve the template list over time to support variable size rows and such"). Rows
of different heights already draw correctly once built, but what the list computes for rows it
has not built (the scroll bar's length, the range it reports, a jump to a far row) uses the one
estimate, so a long list of very different rows will be approximate until heights are measured
and a template can name a height per variant. That, sections with sticky headers, and special
rows in React are under "What is designed but not built". When one of them lands, update the
table above.

## Where rows come from

The backend lays out a list of `count` rows of an estimated height and builds the rows it
mounts, by index, during layout, on the drawing thread: the visible rows and three quarters of a
viewport either side (in a fast scroll, one viewport ahead and a quarter behind), filled in over a
few frames. Scrolling never runs the app's view.

Which list to use, and why, is in the next section.

### A React list: rows waited for

1. **Ahead of time.** When the visible rows change, the core sends `range`, and only then: the
   last range sent to each list is kept across builds of its element (T471), and at the list's end
   it is the last rows a viewport holds, never a first row past the last. `<VirtualList>` keeps
   a band of rows mounted around them, in this order (T1576):
   - a viewport either side, always: it holds what the renderer builds;
   - more ahead, up to three viewports plus what the list travels in 250 ms at its current speed;
   - more behind, up to two and a half viewports;
   - all within 200 rows, or five viewports of rows where that is more.

   It renders again once fewer than two and a half viewports (plus half the look-ahead) are left
   ahead, so each renewal brings in about half a viewport of new rows. A row that stays in the band
   is not rendered again: rows are memoized by item, index, row height and `renderRow`. That holds
   when the list scrolls. An inline `renderRow` renders every mounted row again when the list's
   **parent** renders, so pass the same function where that matters, and bring what a row shows from
   outside its item in through a new item or a new `renderRow`.

   **The renderer's rows must never be trimmed from the band.** Until T1576 the cap was 200 rows at
   any height. With 80 rows in view the renderer wants about 200, and a list left alone asked without
   end: a frame asked for rows 2320 to 2481 and got them, which dropped rows it wanted below; it then
   asked for 2480 to 2641, which dropped the first ones; and so on, at rest. From 60 rows in view a
   scroll already waited, and upward the band did not even hold the rows in view.

   **What a mounted row costs:** about 8 KB of the app's private memory for a row of four elements
   beyond what the renderer builds: React's and the core's, since the renderer holds only the rows
   near the view (hosted arm64, 2026-12-25: the process's private memory from
   `/proc/PID/smaps_rollup` with `KIT_VLIST_MAX` at 1,100 to 2,600 mounted rows, 228 to 240 MB,
   medians of three). A row the renderer also builds costs more; that was not measured apart.

   **Before and after**, the demo's 10,000-row list (28 pt rows) for memory and the jump, and the
   bench's `flick-react` scene for the rest, on one hosted arm64 runner (software drawing, two runs
   of three rounds; sizes in points at scale 2):

   | | 800x600, before | after | 800x1440, before | after |
   | --- | --- | --- | --- | --- |
   | Private memory after a jump | 133.4 MB | 133.0 MB | 139.4 MB | 137.8 MB |
   | Waits in the jump | 1 | 1 | 2 | 1 |
   | React's work for one change, middle | 8.7, 7.1 ms | 2.0, 2.2 ms | 4.5, 6.8 ms | 2.3, 1.9 ms |
   | The same, largest | 17.2, 21.3 ms | 6.1, 7.1 ms | 12.5, 15.0 ms | 6.2, 12.1 ms |
   | The longest frame | 35.6, 34.8 ms | 32.7, 33.3 ms | 76.9, 75.5 ms | 75.1, 76.4 ms |

   At 1280x800 the longest frame was 89 and 73 ms before and 72 ms after; at 2560x1440, 65 and
   61 ms before and 61 and 48 ms after. The longest frames are mostly drawing, which the band does
   not change. Renewing at one viewport left, two left and two and a half left were compared this
   way: the last has the shortest work in React, and longest frames no worse at the two large sizes,
   by less than the two runs differ. `KIT_VLIST_MAX` sets a fixed cap for measurements (0 for none).
2. **On demand.** When layout needs a row the core lacks, the frame does not draw an empty slot.
   The backend sends `rows` (`id`, `first`, `last`, `req`) for a viewport and a half past the row
   in the direction it lies and half a viewport behind it, and blocks the drawing thread until
   the batch marked `answers: req` arrives. The renderer handles `rows` before anything else:
   it renders synchronously (`flushSync`), widening the list's window to cover the rows, and
   answers even when nothing changed (the rows may already be in a batch on its way). The window
   only grows toward what is asked: it never drops the rows asked for, nor a viewport either side
   of the view.
3. **Building the rows of a batch not yet applied.** The frame is in the middle of layout and
   cannot change the core's tree, so the backend applies the batches submitted but not yet
   applied to a small tree of its own and builds the missing rows from it. The same batches are
   applied to the real tree before the next frame, as always, and the small tree is dropped.
   A row built this way has the same key as it will have in the real tree, so it is not built
   again.
4. **A watchdog.** If no answer comes within `KIT_ROWS_WAIT_MS` (1000 ms by default), the list
   stops waiting and the window is drawn busy (dimmed, a loader, no input) until the app's next
   batch (docs/threads.md, "Busy state"). Without it a script stuck in a loop would freeze the
   whole window.
5. **With the app on the interface thread** (an option; a worker is the default, docs/threads.md),
   steps 2 and 3 are the same code, but there is nothing to wait for: `rows` is emitted as a
   direct call into the app, which answers before the call returns. The cost of rows is then the
   app's render time, inside the frame.

The renderer knows a `VirtualList`'s rows by keys (`crates/core/src/row_keys.rs`). A row has the same
key mounted or not, so a scroll changes none and the renderer asks for none again; it keeps a row's
measured height, focus and selection by that key. A new `rowHeight` renames the rows not mounted.
Where a row with the focus, or any row while text is selected, is taken away, its place gets a new
key. So does every row taken from a list drawn in a further window, a shell surface or a popup, whose
focus and selection the app's own state cannot see.

Files: `crates/backend-rune/src/rows.rs` (the wait and the small tree), the `vlist` arm of
`crates/backend-rune/src/view.rs`, `packages/react/src/virtualList.tsx`, and the `rows` case in
`packages/react/src/reconciler.ts`.

### A template list: rows the core builds

The developer writes the row once:

```tsx
<TemplateList items={files} keyField="id" rowHeight={28} row={(f) => (
  <FileRow testID={`file-${f.id}`} aria-label={f.name} onPress={() => open(f.id)}>
    <Icon $kind={f.kind.is("folder", "file")} />
    <Name>{f.name}</Name>
    {when(f.kind.eq("file"), <Meta>{f.size.format("bytes")}</Meta>)}
    {when(f.kind.eq("folder"), <Meta>{plural(f.items, { one: "# item", other: "# items" })}</Meta>)}
    <Meta>{f.modified.format("date")}</Meta>
  </FileRow>
)} />
```

At the list's first render the row function runs once, with `f` standing for any record: each
field read gives a placeholder. What the function returns is walked, components and all:

- our elements (`view`, `text`) become template nodes with their props;
- a field used as a `<text>`'s content, inside a template string, or as `testID`, `aria-label`,
  `aria-description`,
  `aria-checked`, `aria-selected` or `aria-expanded`, becomes a **binding** (a selected or
  expanded state selects the `selected` or `open` styles and is reported as such; an expanded
  field that is null or missing makes a leaf, which reports neither expanded nor collapsed);
- a field given to a styled component's variant (`$kind={f.kind.is("folder", "file")}`) makes
  the walker call the component once per value; where only the style differs, the node gets a
  **style chosen by the field** (`styles: [{by, cases}]`). A boolean variant needs no `.is`;
- `when(cond, <El/>)` shows an element only for records where `cond` is truthy. One inside another
  shows where both are, and so does a component that draws nothing for some values of a variant;
- `onPress`, `onLongPress`, `onContextMenu` and `accessibleActions` handlers stay in JavaScript,
  numbered. A press on a template row, or on a part of it, sends `row` with the record's key and the
  handler's number, and for a secondary press where in the window it was; the handler then
  runs with `f` reading the pressed record's real fields (`f.id` is that row's id), as long as it
  reads them before it returns. Everything else a handler uses, it keeps from the first render,
  since the row function runs only then: a prop, a state or a function that changes later is still
  the old one in it. A handler reads what may change through a ref set at each render, as the
  library's lists do (`live.current = press`, and in the row `onPress={() => live.current(f.id)}`).

The template and the records cross to the core once (`tlist`, op `rd`); afterwards only splices
of what changed, found by identity (a live query keeps a row's identity while it is unchanged,
spec 10). The core instantiates a row while drawing from the template and the record
(`crates/core/src/template.rs`) as ordinary nodes in a scratch tree of the list's own, and draws
them with the same code as any other node, so a template row looks, animates and is reached by
assistive technology exactly as the same elements sent one by one. Rows keep their nodes by
record key while the record is unchanged, so a commit or a scroll back does not rebuild them.

`List` and `Table` make the records from their items or rows, and send those that differ, field by
field, from what they sent before. So an app may make its items, rows and columns anew at each render
(`rows.map(…)`), with localized titles: only the rows that show something else are sent (T926).

**What a template cannot express** is an error at that first render, naming the element and the
reason: a component that uses hooks, a field inside a computed style object, an event other than
a press, a held press, a secondary press or a named action, a component whose structure (not only its style) depends on a field, more
than one field driving one component's variants. Such rows are written differently: as a `<VirtualList>`, or,
for one row of an otherwise plain list, with `reactRow` (T754):

```tsx
<TemplateList items={files} keyField="id" rowHeight={28} row={(f) => <FileRow … />}
  reactRow={editing && { key: editing.id, content: <FileRowWithField file={editing} … /> }} />
```

- React draws that record's row in the place of the template's, at the old cost for that row only;
  every other row stays the template's. It can hold what a template cannot: a text field, hooks.
- It is named by the record's key. When the records are sorted or changed, it moves with its record
  and keeps its state and the focus; no other record ever takes it. Scrolled out of view it stays
  as it is. A record that leaves the list takes it with it.
- There is one. The core gives a slot to every React child with `index` over the template (as in a
  `vlist`), so several are possible; the prop takes more when a list needs more.
- `Table` draws the row of the cell being edited with it (`edit`).

Files: `packages/react/src/template.ts` (the walk), `packages/react/src/templateList.tsx`,
`crates/core/src/template.rs` (expressions and formats), `crates/backend-rune/src/template.rs`
(building rows), the demo's "Template rows" tab and the canvas's "Lab/Template lists" group
(`apps/canvas/entries/lists.canvas.tsx`: a file row, a message row with an avatar, two lines
and an unread dot, and a task row with a checkbox and a delete button shown on hover).

### Press and hold on a part of a row

`onLongPress` beside `onPress` on a row, or on any part of it, such as an emoji's cell in a row of
eight (T872):

```tsx
<Cell onPress={() => insert(r.key, column)} onLongPress={() => openTones(r.key, column)}>
```

- **The same action must also have a key, a button or a menu item:** a key or assistive technology
  never calls `onLongPress`. The emoji picker has Option-Return.
- Held still for half a second, it is called once, with the pointer still down, and `onPress` is not
  called when it lifts. A shorter press calls `onPress` alone.
- A press that becomes a scroll, or leaves the cell, calls neither. A move of more than 4 pt inside
  the cell ends the hold, and letting go there is an ordinary press.
- It is a prop of every element, in a list or not. The time is not a prop.

Checked by `long-press.*` in the behaviour suite.

### A menu for the rows

A `ContextMenu` around a table takes a function for its `entries`, and calls it with the keys of the rows
the menu is about (T1670). `CommandContextMenu` takes one for its `items`:

```tsx
<ContextMenu label="File" entries={(rows) => (rows.length === 0 ? [NEW_FOLDER] : fileEntries(rows))}
  onAction={(value, rows) => act(value, rows)} shouldFill>
  <Table rows={files} rowKey={(f) => f.path} … />
</ContextMenu>
```

As a Mac's lists do (D63):

| Asked for | The rows |
| --- | --- |
| Over a row that is not selected | That row alone. The selection stays as it is, and the row is outlined while the menu is open |
| Over one of the selected rows | Every selected row, in the order shown |
| Beside the rows, or in a table with none | `[]` |
| Over the header or a disabled row | No menu, and the function is not called |
| By the menu key or Shift F10 | The selection. The menu opens under the keyboard's row, brought into view; with nothing selected, `[]`, at the start of the rows |

- With no entries, no menu opens: a function that returns `[]` for no rows has none beside them.
- **Rows are named by their keys.** The core says which record was pressed, and where, so a list that
  scrolled in the same frame cannot give another row. The menu closes when one of its rows goes or is
  disabled, and does nothing more: also not what was chosen in the frame before, while the chosen row
  blinks. `onAction` gets the keys it opened with: read the rows again before acting on them. A menu
  that macOS shows itself stays until the person closes it, and choosing in it then does nothing.
- Opened by the menu key or Shift F10, the menu has its first item highlighted, the first that can be, as a
  `Menu` opened by Space has. Opened by the pointer, none.
- The press gives the table the focus. While a cell is edited, a press on another row ends the edit, as
  the other button's does, and opens no menu.
- The outline is the only ring drawn while the menu is open, and the selection keeps the ink it had.
- `Table`, `List`, `IconGrid` and `Sidebar` do this by themselves in such a menu (`useRowMenu`,
  `packages/components/src/row-menu.ts`). In `IconGrid` a "row" is an item: the outline goes around the
  item's own shape, and the space between items and between lines is beside them. While a name is
  edited, its own item opens no menu; the field has its own.
- A key is the item's identity: an app whose next folder could hold the same keys (names) gives keys
  that differ between folders (paths), so that a menu that is open closes with the change.

A `Sidebar` differs from a table in that selecting a row opens it:

- A heading opens no menu, as a table's header does.
- **A row that opens nothing** (`SidebarItem.isOpenable: false`, such as a folder on a disk that is
  away) is drawn dimmed and never selected, and it has its menu. A disabled row (`isDisabled`) has
  none.
- The arrow keys, Home, End and typing stop on such a row: the focus ring goes there alone and the
  selection stays. The menu key and Shift F10 are then about that row. The ring is on the selected
  row again when the app selects another, when the sidebar loses the focus, and when the row opens
  again or goes. Meanwhile, in the accent look, the selected row is drawn as without the focus.
- The menu of any other row that is not selected is reached without a pointer by selecting the row
  first, which opens it, as on macOS.
- No screen reader command opens the menu yet, here or in a table: the menu key or Shift F10 does.

Checked by `row-menu.*`, `row-menu-list.*`, `row-menu-grid.*` and `row-menu-sidebar.*` in the behaviour
suite.

Rows are dragged into another order with `reorder` (docs/drags.md, "Rows in another order").

### A row's place, for assistive technology

A list draws only the rows near its view, and only those exist for a screen reader. Each says its true
place and how many rows there are ("row 18 of 40"), and it does so by itself: the row is the one element
in its slot with the role `row`, `option`, `treeitem`, `listitem` or `article`, however many boxes stand
around it.

- A row that is no item, such as a heading between them, is left out of the count with `countedField`:
  the name of a record field that is `true` for the rows that count. `Sidebar` does this for its headings.
- Two such elements in one row, as in a grid of cards, have no place: which of them is the row is not known.
- The places are worked out only while something reads the window.
- On macOS a list box over a template list (`List`) is told as an outline and its options as rows, as the
  system's own lists are (`Tree::mac_role`). VoiceOver finds a row that was not there before by the index
  it states, and asks that only of rows. A row says its `aria-label` alone, so nothing inside it is told
  there. The place is said as VoiceOver steps into the list, and not at each row, as in the system's own
  table. A select's list is a menu, and a list where nothing can be chosen (`role="list"`) keeps its role.

### A row for assistive technology

`Table` and `List` do this (T947); a list of your own that selects says it on the row's element:

```tsx
<Line role="row" aria-selected={r.isSelected} aria-disabled={r.state.eq("off")} pressSelects
  onPress={() => select(r.key)} accessibleActions={[{ name: t`Open`, onInvoke: () => open(r.key) }]}>
```

- `pressSelects` says that a press selects and does no more. The row then says that it can be selected
  or is, and a screen reader's request to select it arrives as `onPress`. That request replaces the
  selection, as a plain press does.
- **Known limit: assistive technology cannot take a row out of the selection.** The request reaches us
  as a press like any other, and a press would select that row alone. So a selected row offers no press
  and the request is refused. The keyboard and the pointer can do it. Carrying it out needs a change in
  the renderer.
- A selected row's only action is then its named one: a client that runs a row's first action selects
  the row the first time and opens it the second.
- What a double press does needs `accessibleActions`: a client has one press, and it selects.
- `aria-disabled` may depend on a field. The row then takes no press and offers no action.
- So may one action, for rows that do not all have it: `{ name: t`Open`, isDisabled: r.isFile, onInvoke }`.
  A row whose field says so is not offered that action, and the rest of the row is as before. The field
  may change under the same key.
- **`Table` has a prop for it, `isOpenable`** (T1001), beside `isDisabled`: the rows `onOpen` can do
  something with. Another row is selected as every row is, by the pointer, the keys and assistive
  technology; a double press on it only selects, and it is not offered Open. While a cell is edited,
  Open does nothing on any row: the draft, the field and the selection stay.

Checked by `table-open.*` in the behaviour suite.

### Results under a field, for assistive technology

Where the arrow keys choose a row while the focus stays in a field above it, as in a launcher, the field
names the chosen row with `aria-activedescendant`: the `testID` of the row's element. The row has the role
`option`, in a `listbox`, and `aria-selected`.

- VoiceOver says the row and its place at each arrow key, and the new first result after a letter. Orca, on
  Linux, says the row by its name. Without `aria-activedescendant` VoiceOver says nothing of it.
- While a row is named the reader follows the row, so on macOS a letter typed is not repeated by VoiceOver.
  Name no row while none is chosen.

Checked by `assistive.chosen` and `os.mac.reader-rows.chosen` (T1122).

### Three rows in the template form

```tsx
// A file: icon, name, size, date.
row={(f) => (
  <FileRow testID={`file-${f.id}`} role="listitem" aria-label={f.name} onPress={() => open(f.id)}>
    <Icon $kind={f.kind.is("folder", "file")} />
    <Name>{f.name}</Name>
    {when(f.kind.eq("file"), <Meta>{f.size.format("bytes")}</Meta>)}
    <Meta>{f.modified.format("date")}</Meta>
  </FileRow>
)}

// A message: avatar with initials, two lines, the time, an unread dot.
row={(m) => (
  <MessageRow testID={`message-${m.id}`} aria-label={`${m.from}: ${m.subject}`} onPress={() => read(m.id)}>
    <Avatar $hue={m.hue.is("a", "b", "c")}><Initials>{m.initials}</Initials></Avatar>
    <Lines>
      <From $unread={m.unread}>{m.from}</From>
      <Preview>{`${m.subject} - ${m.preview}`}</Preview>
    </Lines>
    <When>{m.at.format("relative")}</When>
    {when(m.unread, <Dot />)}
  </MessageRow>
)}

// A task: a checkbox, a title that dims when done, a delete button shown on hover.
row={(t) => (
  <TaskRow testID={`task-${t.id}`} aria-label={t.title}>          {/* `group` in its classes */}
    <Box role="checkbox" aria-checked={t.done} $done={t.done} onPress={() => toggle(t.id)} />
    <Title $done={t.done}>{t.title}</Title>
    <Delete role="button" aria-label="Delete" onPress={() => remove(t.id)}>   {/* scale-0 group-hover:scale-100 */}
      <text>Delete</text>
    </Delete>
  </TaskRow>
)}
```

## The protocol, by meaning

Nothing of the renderer appears here (spec 13, section 2).

| Addition | Meaning |
| --- | --- |
| event `rows` `{id, first, last, req}` | A frame is waiting for these rows of a `vlist`. |
| batch field `answers: req` | This batch, or an earlier one, holds what request `req` asked for. Sent even with no ops. |
| batch field `trace` | Diagnostics only (timings of the commit); a backend may ignore it. |
| kind `tlist` | A list whose rows the core builds. Props: `template`, `key` (the record field that names a record), `estimate`. |
| op `["rd", id, start, delete, records]` | Splice records into a `tlist`. A field drawn as an icon names its drawing by a shared id, `{"gls": id}` (protocol.md, "Shared styles and glyphs"); the React renderer writes it so by itself. |
| prop `scroll_start` | Where the list is built showing: `"start"`, `"end"` (a thread opening at its newest message), `{"row": key}`, or `{"top": {"key": key, "inset": 8}}` (that row first in view). Its first frame is already there. |
| prop `follow_end` | The list follows its end (a conversation): it opens there, and while it is there, records added at the end are drawn in view in their first frame, with no glide; scrolled up, the view stays. When its viewport changes height (a compose field below it grows) and it was at its end, its end stays in view in the frame of the change. React: `shouldFollowEnd` on `<TemplateList>`. Checked by `lists.follow-end`. |
| op `["sh", id, place, animated?]` | Show a place (the same places). React: `native.show(node, place, isAnimated)` from a layout effect travels with the commit that changed the records, so a list given new content (another folder) shows its start, or the row asked for, in its first frame. A `row` or a `visible` moves there unless `isAnimated` is `false` ([scrolling.md](scrolling.md#bringing-into-view)). |
| a record's field `{"pixels": N}` | A picture decoded elsewhere, by its number (`docs/images.md`, "Decoded pixels"): the list keeps its pixels while one of its records names them. |
| event `row` `{id, key, action}` and `shift`, `cmd`, `alt` when held, `count` above 1, `at` `[x, y]` | A template row's handler `action` fired for the record `key`; `at` is for a secondary press, where in the window it was; the handler receives the modifiers held and the press count, as a press does (`{type: "press", key, shift, cmd, alt, count}`: `count` 2 on the second press of a double press). |
| inspect `{"op":"lists"}` | Each list's visible rows in the last frame, which were empty slots, and how many row keys the renderer has asked for (`keys`; a scroll that changes no data adds none); `record: true` starts recording every presented frame, `record: false` stops and returns it. |
| inspect `{"op":"scroll","id":S,"y":N,"glide":ms}` | Scroll by id, at once or gliding (a fling or a scroll-bar jump in a script). |

A template node: `{kind, props, bind: {id, label, description, text, checked, selected, expanded, shown, glyph, filled, pixels, disabled}, styles:
[{by, cases}], on: {press: n, longPress: n, context: n, actions: [n]}, children}`, where `kind` is `view`, `text`, `icon` or `image`. An
image draws decoded pixels only, which a field names (`pixels`): a file or bytes would be decoded
after the row is drawn, and a row is whole in its first frame. Fitted whole (`contain`) in a box of
both sides in points, it takes the picture's own shape inside that box, so that its corners and its
border are the picture's: a row's style is one for every record, and could not say each shape. An icon's
glyph may be bound (usually a choice of glyphs by a field: a component given the field with
`.is(...)` that picks an icon per value becomes such a choice), and so may its fill. Expressions: a field path `{"f": "author.name"}`; a literal; text
joined from parts `{"cat": [...]}`; a format `{"fmt": "bytes" | "date" | "time" | "datetime" |
"number" | "relative", "of": E}`; plural text `{"plural": E, "one": "# file", "other": "# files"}`;
`{"not": E}`, `{"eq": [E, E]}`; a choice `{"case": E, "cases": {...}, "else": E}`. Truthiness is
JavaScript's, which is what a developer writing `{m.unread && …}` means. Formats are UTC and
English until the framework has locales.

## Motion

A list's rows appear and leave at once, in both kinds of list: a row brought in by scrolling,
one inserted or removed by a change of data, and its slot (D62: frame-exact first, motion only
where it explains a change, `kit/design/README.md`). The backend drops the enter and exit of
each row's root element, whatever its classes ask; the elements inside a row keep their own
motion. Checked by `motion.virtual-rows-land`, `motion.template-rows-land` and
`motion.template-insert-lands`.

## Items side by side

With `itemWidth`, a `<TemplateList>` puts its records side by side, as many to a line as fit between
its paddings (T2395). `rowHeight` is then a line's height, with the space to the next. The room left
over is shared evenly between the items. `IconGrid` is built on it.

```tsx
<TemplateList items={photos} keyField="id" itemWidth={128} rowHeight={136} keptKey={current} row={(p) => <Photo … />} />
```

- **The core finds how many fit**, while it lays the frame out. So the first frame, and each frame of a
  window being resized, has every item in its place. The app does nothing for it, and no record is sent.
- **`keptKey`** names the record that keeps its height in the view when a line comes to hold another
  number of them: the one the keyboard is at. While that one is out of view, and without the prop, the
  first record in view keeps its height. A list at its top stays there.
- **`onVisibleRange(first, last, columns)`** counts records, as always, and says how many stand in a
  line. It is told before the frame is drawn, and is there for what a key does next (Down goes `columns`
  further). **Nothing the list draws may depend on it**: that would follow a frame late.
- A record is still one row for everything else: a press names it, and `native.show` takes its key.
- A list narrower than one item shows it from its start, cut at its end.
- **For assistive technology** the list's holder is a `grid` and each item a `gridcell` with its name, and
  no line needs an element. On Linux each cell then says its line and its place there. On macOS, where a
  grid is read by its rows, it is told as an outline whose rows are the items.

The core keeps the rows it built: 1,200 of a list, or six views of one that shows more than a sixth of that
at once.

## Inserting at the top

Scrolled away from its top, a list keeps the rows in view where they are when rows are inserted
or removed above them (the renderer's scroll anchoring). At its top, a row inserted first shows
and the rest move down, as in a Mac table: the backend turns anchoring off for a list whose last
known offset is its top. Checked by `lists.insert-at-top-shows` and
`lists.insert-above-keeps-view` (in the motion group, on the template list).

## Opening at a place

A list is built at the place it should show and moved with the change that moves it, never a
frame later (D70): `initialScroll` on `<TemplateList>` (the `scroll_start` prop), and
`native.show` from a layout effect when the content changes. The components use them: a table's
`reveal` row is where it is built, and its `contentKey` (a folder) shows the start again with
the new rows. A keyboard move in a list, table or sidebar sends `{"visible": key}` from the layout
effect of the commit that changes the selection, so the selected row is never drawn outside
the list (`table.held-down-row-always-in-view` in the components' behaviour suite). Checked frame by frame by `lists.place-first-frame` and `lists.show-same-frame`
in the conformance suite.

### A row at the list's top

`native.show(list, { top: key })` makes one row the first in view, such as a section's header
(T874); `initialScroll={{ top: key }}` opens the list there. The row is placed from the rows as they
are laid out, not from `rowHeight`, so rows of several heights and a padding above them are right,
also for a row that was not built yet.

```tsx
useLayoutEffect(() => {
  if (list.current && section) {
    native.show(list.current, { top: `h:${section}` });
  }
}, [section]);
```

- **In a list with a `scroll-fade`** the row stands clear of the whole fade: 40 pt below the edge
  with the default fade, where the end of the row before it shows, faded.
- **`{ top: key, inset: 8 }`** puts the row's top 8 pt below the edge instead, whatever the fade: for
  a header with room of its own above its words.
- **Always a move:** a row already in view goes to the top too. `{ visible: key }` is the place that
  leaves it.
- **The list's own padding** above its first row is scrolled past, as for any other row.
  `native.show(list, "start")` is the place that shows it.
- **Near an end** the list goes as far as it scrolls. A key that no item has moves nothing.

Checked frame by frame by `list-top.*` in the behaviour suite.

### The place is kept by testID

A scroll view or a list keeps its place by its `testID`. One whose content changes stays where it
was, and so does one built anew, in the same commit, under the `testID` the old one had (the pages
of the next file under the same `<scroll testID="pages">`, with a new React `key`): the new content
starts where the old was left. For new content to start at its top, build the element anew (a new
React `key`) and:

- for a `<scroll>` or a `<TemplateList>`, give it `initialScroll="start"`, which is read only when
  the element is built;
- or give it a `testID` of its own for each content (`pages-${file}`), the only way for a
  `<VirtualList>`, which has no `initialScroll`.

## No asynchronous loading: the rule for apps

D76 (the owner, 2026-12-16): the app's JavaScript updates the interface in one pass, "and not
do async list load or anything like that". A list never draws a row as a blank or a placeholder
that is filled in later: not when it is mounted, not after a jump, not when its data changes,
and not while the app's JavaScript is busy.

The framework keeps its side of this:
- A template list builds its rows in the core, from data it already holds.
- A React list's frame waits for the rows it is about to show. The app runs `renderRow` for the
  rows the core asks for and answers in one batch. While the app is busy, scrolling stalls; it
  does not show blanks. Past the busy limit, the window is drawn busy (docs/threads.md).

What an app must do:
- **Hold the data before the list shows it.** Give a list its items, or a live query's rows read
  synchronously, in the same render that mounts it. Do not mount an empty list and fill it from
  a promise. If the data truly comes later (a network fetch), show the list when it is there,
  or show a state that says so, such as an empty list with a message. Do not show rows of
  placeholders.
- **Render a row from the item alone, synchronously.** No `useEffect` that loads a row's
  content, no Suspense in a row, and no image or text that arrives a task later. A thumbnail
  that must load is drawn as a fixed placeholder that is part of the design, not as a blank row,
  and the row is complete without it.
- **Change data in one update.** Replace the items in one state update, so the next frame shows
  the new rows. Do not clear and refill.
- **Keep `renderRow` cheap.** A frame waits for it during a scroll. A slow row costs a stall,
  measured below, not blanks.

The check: the conformance group `no-async-load` (`tests/conformance/run.py`, the fixture
`tests/bench/threads`) records every frame while it does five things, for both lists:
- mounts the lists;
- renames every row;
- jumps far down;
- flings the React list while a press handler blocks the app for 500 ms;
- flings the template list during the same.

It fails if any frame shows an empty row slot. It also records the longest gap between frames
while a list moves.

## Measuring and checking it

The backend samples every frame it draws (the renderer's per-frame hook, which changes nothing
about when frames run): when it started, how long the update and the encoding took, and for each
list the visible rows and which of them were empty slots. The inspect request `lists` returns it.

- `tests/bench/lists.py` scrolls a list under a script and reports frames with empty rows, the
  most empty rows in one frame, how long they were on screen, the intervals between frames while
  the list moves, each frame's own work (update plus encode), the waits for rows, CPU time per
  thread, memory, and the load average of the machine. Scripts: `slow` (a slow touchpad drag),
  `wheel` (40 notches), `fling-1200`, `fling-2500`, `fling-5000` (touchpad flings, three each),
  `jump` (scroll-bar jumps far down and back), `glide` (programmatic glides of 300 ms across most
  of the list), `pagedown` (Page Down held for three seconds). Modes: `sync` (this design),
  `async` (rows not waited for); the `fixed` mode (the old 20-row render-ahead, the design before
  this one) was removed in T123. `KIT_TRACE=1` makes the renderer time each range and rows event through
  render, commit and hand-off.
- `tests/bench/lists.sh` runs every script in every mode, for both lists, at 800x600 and in a
  large window at scale 2; `tests/bench/lists_table.py` turns the results into tables.
- `tests/bench/lists_mac.sh` measures the jump and glide scripts on macOS off screen (the
  renderer's headless host on the GPU, no window, no system input), with the macOS build's
  environment.
- The behaviour part `tall-list` (`packages/components/test/tallList.py`) flicks a
  `<VirtualList>` with 60, 80 and 100 rows in view down and up, and fails on any wait for a row, any
  empty slot, or more rows rendered than the flick went past plus two bands.
- The conformance check `lists` (`tests/conformance/run.py`) fails when any frame of the wheel,
  fling and jump scripts shows an empty slot, for either list, and records the frame times of
  the same scrolls.

Frame intervals on a shared machine with a software painter measure the machine as much as the
list: compare a frame's own work between designs, and intervals only within one run.

**The core's nodes, each in a box of its own (T581).** The core keeps every node in a map. A slot of
that map held the node itself, 3,464 bytes, so a tree that grew past the map's room took tens of
megabytes at once. A slot now holds a pointer. Measured on the build machine on 2026-12-23, arm64:

| | Nodes in the slots | Nodes in boxes |
| --- | --- | --- |
| Growth from 3,500 to 4,000 nodes, where the map doubles | 31.7 MB | 11.3 MB |
| Growth from 7,000 to 7,500 nodes, where it doubles again | 36.1 MB | 5.8 MB |
| The app's private memory at 8,000 nodes | 382 MB | 332 MB |

What the pointer costs, the boxed map against the other:

- A switch in the canvas: no slower. +0.30 ms, error 0.31, at 4 processors and -0.48 ms, error 0.66,
  at 2, of 26 to 29 ms (six runs a side).
- A frame's own work in a list, at 2 processors: no slower. +1.0 %, error 0.8 % (twelve runs a side of
  four scripts).
- The same at 4 processors: **not decided**. +4.1 %, error 4.1 %, about 0.05 ms a frame, where the rule
  set before the run allowed an error of 4 %. The machine did the same work in 0.7 ms in one run and
  1.6 in another, with either map.

**What an element weighs (T566).** An element of the core's tree was 3,640 bytes, whatever it used, and
a template list keeps the elements of up to 1,200 rows. It is at most 280 bytes now, with its class list
beside it:

- **The styles are shared.** Class lists and inline styles took 2,448 of those bytes. Few differ: in
  Files, 4,277 elements of rows had 17 class lists. The rows of a list now point to the template's. A row
  that differs by its record (selected, or a value that chooses a style) has a copy of its own, for as
  long as it differs.
- **The rare props are apart** (`Rare` in `crates/core/src/props.rs`): shell, overlay, drag, bindings, keys
  and so on, each on fewer than 1 element in 100 over our apps and the canvas. An element with none of
  them has one empty pointer. A row's named actions are there too.
- **A patch reads again only the styles it names.** Most change a text or a flag. A change to 1,000 texts
  is applied in 2.1 ms, 2.4 (x86_64) and 2.8 (arm64) before.

A list's first frame, a scroll through 1,200 rows and a change to every row take what they did, or a
little less.

Private memory on hosted runners on 2026-12-23, before and after, medians of three runs of each app and
six of the others:

| | arm64 | x86_64 |
| --- | --- | --- |
| Files over 3,000 files, a few screens scrolled and back | 82.5 to 67.8 MB | 80.7 to 67.6 MB |
| Tasks, the same | 147.8 to 144.4 MB | 115.4 to 111.8 MB |
| A list of 1,200 rows, scrolled to its end | 137.7 to 113.1 MB | 105.2 to 79.8 MB |
| A window of 3,000 plain elements | 136.4 to 130.4 MB | 104.0 to 97.4 MB |

A new prop goes in `Rare`, unless most elements have it or it is a flag: the core's test
`an_element_stays_small` fails when an element grows. What is left beside it is the props as they were
sent, kept for the next patch, about 1 KB for an element of the window's own tree.

**Equal class lists are one (T1100).** Each element of a window's own tree had its class list twice, as it
was sent and as it was read, about 2.8 KB together. All elements with the same list now point to one
(`ClassList` in `crates/core/src/styles.rs`). It is never changed: an element whose classes change points to
another.

- **It is kept only while an element has it.** An interface never says that it is done with a list, and 41
  entries of the canvas defined 623. The table keeps what was sent, and reads it again if it is wanted
  again.
- **What cannot be read of a list** is kept with it, and named once for each kind of element that has it.
- **A list is read with the batch**, on the interface's thread, and no longer in the frame. A batch takes up to
  0.15 ms longer to read for it; read and applied together, it takes no longer.

On hosted runners on 2026-12-23, before and after, by turns:

| | arm64 | x86_64 |
| --- | --- | --- |
| Tasks, what the core holds | 1.87 to 1.22 MB | 1.87 to 1.22 MB |
| 41 canvas entries, the same (not the same 41) | 12.2 to 7.0 MB | 7.6 to 4.5 MB |
| 3,000 plain elements, their first batch applied | 7.0 to 3.2 ms | 5.5 to 2.7 ms |
| A change to all of them, applied | 2.2 to 1.9 ms | 2.3 to 1.8 ms |
| Private memory of their window | 95 to 87 MB | 93 to 85 MB |

In a whole app the gain is small: under 1 MB of the private memory of Tasks, and nothing to be seen in
Files, which has 49 elements of its own beside its rows.

**What a record weighs (T1145).** The records of a list were kept as JSON objects, each with its fields'
names written out: 3.4 KB for a file whose record is 235 bytes of text. They are kept in a closer form
now (`crates/core/src/record.rs`): an object is its values in a row and a pointer to its names, which
all objects with the same names share.

- **Nothing changes for an app**, nor in what the reconciler sends.
- **A batch's records are read straight into that form.** Read as JSON first and then rewritten, they took
  longer than before.
- **A row looks at its record and copies nothing** but the text it draws. A field is found by its name, in
  the sorted names of the record.
- **A record whose fields differ has names of its own.** So give the records of a list the same fields, with
  `null` where one has nothing.

On hosted runners on 2026-12-23, before and after, by turns:

| | arm64 | x86_64 |
| --- | --- | --- |
| The 3,002 records of Files, held | 10.4 to 2.3 MB | 10.4 to 2.3 MB |
| Their batches, read | 8.0 to 4.8 ms | 4.9 to 3.0 ms |
| One row of Files, its props made | 2.7 to 2.2 us | 1.8 to 1.65 us |
| All of a list's 1,200 rows changed, the batch applied | 2.3 to 0.8 ms | 2.3 to 0.6 ms |
| Private memory of Files, just opened | 61.8 to 54.9 MB | 60.8 to 53.3 MB |

A list's first frame and its scroll take what they did, or a little less. So does a window of 3,000 plain
elements, but only as a batch is kept whole until all of it is read: freed op by op, it left the new
elements scattered in memory, and on arm64 they took about 5 percent longer to draw.
## Open

- **The busy limit.** 1 s, a proposal (docs/threads.md). The owner decided the busy state
  itself: the whole window, its last frame with a loader over it.
- **How restricted a template row may be.** For now what a template cannot express is an error
  at its first render. `<VirtualList>` stays public for rows a template cannot express.

## What is designed but not built

- **A build-time check of template rows.** The bundler walks each `row` function of a
  `<TemplateList>` the way the first render does and reports what a template cannot express as
  a build error, with the file and line, so the error is not first seen when the list renders.

- **Data that lives on the Rust side (a later option, not planned).** Live queries stay on the
  JavaScript side for now: a query run by the core adds more complexity than it gives today. The
  design is kept here in case that changes. A `tlist` whose records come from a live query the core
  runs itself: props `source: {db, sql, params, tables, key}`. The core opens the database
  read-only, runs the query, keeps rows by primary key with their identity as the JavaScript
  live query does, and re-runs it when a write through the app's wrapper names one of its
  tables (the wrapper tells the core, `request {"op": "tables", "changed": [...]}`) or when
  another process commits (the same `data_version` check). A change then reaches visible rows
  with no JavaScript at all. Needs SQLite in a crate of ours beside the core (the core itself
  stays on serde only).
- **Variable row heights:** rows are measured by the backend as they mount; a template may name
  a height per variant (`h-7` or `h-14` by a field), so estimates are exact before a row is seen.
- **Sections and sticky headers:** a second template for header records (`kind: "header"`
  field), drawn sticky by the backend; the renderer has sticky rows.
- **Selection and keyboard navigation:** selection as a record field (spec 10: UI state lives in
  tables) bound to the `selected` state; arrow keys move it in the core and report it as an
  event, so moving through ten thousand rows needs no JavaScript per key.
- **Agents:** the inspect interface can answer "row 7000" from the records without mounting it.
- **More events:** toggle and drag carry the record key the same way as press.
- **The Rust interface** (`crates/kit`): the same template type, built by a Rust function that
  returns elements with bindings (`text(field("name"))`), or, since Rust rows are native anyway,
  a plain row function the core calls with the record: no template needed.
