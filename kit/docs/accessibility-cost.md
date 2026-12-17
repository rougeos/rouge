# What keeping the accessibility tree costs a first visit

When an assistive client (a screen reader, an automation or window tool) reads a window, the
renderer keeps the window's accessibility tree up to date and hands every change to the
platform's adapter. On Linux that adapter is AccessKit's (the `accesskit_unix` and
`accesskit_atspi_common` crates, over AT-SPI on D-Bus), with `accesskit_consumer` holding the
tree. With no assistive client reading, none of this runs. The test sessions run that way by
default; the conformance group `assistive` turns it on and reports what it costs as REPORT lines
named `.assistive` (`docs/ci.md`). Measured under T075, on 2026-12-17.

## The cost

On hosted runners, with an assistive client reading, the first visit to the scroll-bar screens
of the canvas (600 to 700 elements) takes 10 to 15 ms more from the press to the frame, about a
third of the whole; list screens 4 to 6 ms more. With the AT-SPI bus present but no client
reading, the cost is the same as with no bus at all.

Where it goes, from call stacks of the drawing thread (perf with DWARF stacks, a production
canvas, 8 first visits: Bar, BarInsets, Compare and BounceLists twice each): 96.5 ms in the
renderer's accessibility sync (`rune::a11y::Adapter::sync_core`), 12 ms a visit.

| Part | ms | Share |
| --- | --- | --- |
| `accesskit_consumer` walking up to the root for each node's inherited hidden flag (`NodeRef::is_hidden` → `fetch_inherited_flag`), inside its filters | 67 | 70% |
| Other filter work in `accesskit_consumer` (`common_filter`, filtered siblings, bounding boxes) | 13 | 14% |
| The renderer building the update (`rune::a11y::tree`) | 9.5 | 10% |
| `process_changes`: added nodes copied into the consumer's state | 2.5 | 3% |
| The AT-SPI adapter's `add_node` (interfaces, events queued) | 2 | 2% |
| The diff of the incoming nodes against the stored ones | 1.5 | 2% |
| Dropping the update and old nodes | 0.5 | 1% |

The D-Bus messages are not in it: the adapter queues them on a channel and its own thread sends
them.

## Why the walk is quadratic in depth

In `accesskit_consumer` 0.39 (0.39.3 is the version the renderer pins), `filters::common_filter`
first calls `common_filter_base(node)`, which asks `node.is_hidden()`; `is_hidden` walks every
ancestor up to the root (`NodeRef::fetch_inherited_flag`, `src/node.rs`). Then `common_filter`
recurses into `common_filter(parent)`, which walks again from the parent (`src/filters.rs`). One
call on a node at depth d is about d²/2 parent lookups, each a hash lookup. The adapter calls the
filter several times per added node (its interfaces, `supports_action`, `filtered_parent`, the
filtered siblings), so a first visit pays it hundreds of times over.

Our trees are deep, and most of the depth is nodes no assistive client needs. Measured on the
same screens with the inspect interface's tree, which is the renderer's accessibility tree (the
whole window, the canvas's sidebar included):

| Screen | Nodes | Of them, groups with no label, value or states | Median depth | Deepest | Median empty-group ancestors | Sum of depths | Without the empty groups |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Bar | 660 | 322 | 14 | 15 | 12 | 8342 | 1258 |
| BarInsets | 705 | 343 | 13 | 14 | 11 | 8573 | 1356 |
| Compare | 596 | 289 | 13 | 14 | 11 | 7269 | 1126 |
| BounceLists | 367 | 170 | 13 | 16 | 11 | 4237 | 701 |
| BigListScreen | 331 | 95 | 16 | 17 | 12 | 4410 | 1223 |

Why they are there: our backend gives every element a key (`crates/backend-rune/src/view.rs`,
`e.key(n.key)`), and the renderer keeps any keyed plain box in the accessibility tree as a group,
so that drivers can find it by key (`a11y/roles.rs`, `group()`: "kept as a group when an app
keyed or labelled it"); without a key it leaves the box out and its children join its parent.
AccessKit's filter then excludes these groups from what a client sees, but they are still in the
tree it walks.

## What a first visit sends

One update holding the whole new subtree (every node in it is new): on the scroll-bar screens
650 to 700 element nodes, plus nodes for lines of text. A screen change counts as input to the
renderer's throttle, so it is sent in the same turn. On the bus that is about one
`AddAccessible` signal per new node, plus a `Defunct` state change and a `RemoveAccessible` for
each node of the screen that left: roughly 650 to 2000 signals.

## The options, and what each changes for an assistive client

A lag of one frame is acceptable to an assistive client; a wrong tree is not.

Chosen (2026-12-17): option 1. The other options are kept here for the record and for later.

1. **Fix the walk in `accesskit_consumer`**, carried as a patched copy in our renderer fork (the
   fork already carries its own copies of the unix and AT-SPI adapters): `common_filter` checks
   only the node's own hidden flag, since its recursion already covers the ancestors, or the
   consumer works out each node's inherited hidden state once per update. Same thread, same tree;
   about 8 of the 12 ms.
2. **Hand the update to a worker thread.** The renderer builds the update (about 1.2 ms) and one
   worker applies the updates in order. A client lags by up to one update but never sees a wrong
   tree, as long as focus changes and announcements go through the same queue. The adapter's
   state is already shared with its bus thread behind a lock, so this is possible; a client's
   query holding the tree's read lock would then delay the worker, not the frame.
3. **Run the sync after the frame is presented, on the same thread.** Saves nothing: the next
   input or animation frame waits for it instead.
4. **Coalesce updates.** A first visit is already one update.
5. **Lazy children.** AccessKit has no lazy or pull-only node interface; its "lazy
   initialization" builds the tree only once a client activates, which the renderer already does.

A lever of our own, found after the five above were put to the owner (T088): **leave out the
empty groups.** Report a plain view to the accessibility tree only when it
carries something: a role, a label, an action, or an id a test or tool looks up. On these
screens it halves the nodes and takes the median depth from 13 to about 2, so the quadratic
walk shrinks most (by the sum of depths above, to about a sixth). A client sees the same tree,
since the filter excluded these groups already. It is ours to do: the key our backend gives
every element is for identity, not for drivers. Whether that is done in our backend alone or
needs the renderer to tell a key from a test id is to be found out.

Upstream, from source and changelogs only: `accesskit_consumer`'s changelog through 0.39.3 has
nothing on the filter's or the update's cost. The renderer's own unreleased changes speed up
building its tree (lazy hashing of sent nodes, a walk cache, fast paths), and it paces updates
on Android and the web; nothing touches the Linux adapter's update or the filter.

## The first fix, carried in our fork (T089)

The owner chose the first option (T088, 2026-12-17). Since pin bb1be3717 the library's filter
(`common_filter` in `accesskit_consumer`) finds a node's hidden ancestors in one walk to the
root, where it walked again at each level and for each ancestor its filtered-parent search
visited. Its cost is now linear in a node's depth instead of quadratic. On a tree shaped like
the heavy screens, the filter alone fell from 2.5 to 0.8 ms. On hosted runners, what
accessibility adds to a first visit fell by about 3 to 8 ms on the toolbar screens (arm64: Bar
8.6 to 4.9 ms, Compare 10.6 to 4.3; x86_64: Bar 10.5 to 3.9, Compare 8.7 to 1.8), roughly half
of what it cost; one run on each side, so each number carries a few milliseconds of noise. The
tree an assistive client reads is unchanged (`tests/tools/a11y-dump.py`).

Walks of the same shape remain: the bounding-box transform walks to the root at each level of
the clip check whose parent clips; the sibling searches in the clip check, and the AT-SPI
adapter's `index_in_parent` and `cache_node`, run the filter on every preceding sibling, which
is quadratic in a list's rows; the inherited text attributes walk to the root on each query.
None of these showed in the profile. macOS is not measured; its adapter uses the same filter.

## Not measured

- The marshalled size of a first visit on the bus. About 0.2 to 0.3 MB is an estimate from the
  fields of AT-SPI's cache item (references, interfaces, name, role, description, states) times
  the nodes, not a measurement.
- The time the adapter's bus thread spends, and whether a client's queries holding the tree's
  read lock ever delay an update. The profile covered the drawing thread only.
- The same on macOS, where the adapter is different.
- The effect of options 1 and 2 and of leaving out the empty groups: estimates from the profile, to be measured with the `.assistive`
  REPORT lines once one is made.
