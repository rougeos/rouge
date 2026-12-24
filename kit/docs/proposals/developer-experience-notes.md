# The developer experience, as the code examples show it (T148)

**State: a study** (T148, 2026-12-18), not kept current: notes for the owner, with no ruling on them
yet.

Notes for the owner, written while writing the canvas's code examples (Code examples, in the
canvas; `kit/apps/canvas/examples`). Each item is a place where the code a developer writes today
is longer, less obvious or less consistent than it could be, with the code as the examples have
it and, where there is one, a proposed shape. Nothing here has been changed: the interfaces change
after the owner's feedback. Dated 2026-12-18; the code it quotes is the code of that day.

What the Rust interface is today: styles through `tiwi!` only (styled components with variants,
and icon styles), resolved when the crate is compiled into the core's style values. There are no
elements, components, state, events, windows, menus, queries or a way to run a Rust app;
`crates/kit` is a README. So the Rust side of this note is in two parts: what `tiwi!` already
makes awkward, and the choices spec 13 leaves open that the proposed Rust examples had to make.

There is no interface review document in the repository to cite (`kit/docs/layout-review.md`
does not exist on `main` as of this note); the one numbered proposal that exists in code is I14
(icons declared with `tiwi!`, its first part landed in T123).

## What the structure changed (T162)

On 2026-12-18 the owner decided that every component is written to one structure, styled only
through Tiwi components (D94, `kit/docs/component-style.md`), and the examples were rewritten to it:
each is a component file with its Props, Style and Component sections; every element's look is a
named Tiwi component in its Style section (`tiwi(Row)`, `tiwi(Column)`, `tiwi.view`, `tiwi.text`),
one utility a line; no class string in JSX; no `$gap`, `$align` or `$tone` prop. The Rust column
is the same file in Rust, with a `tiwi!` block declaring the same components, and every example's
`tiwi!` block is now compiled and checked against the TSX, variant by variant
(`crates/kit-macros/tests/generated/examples.rs`, made from the example files by
`apps/canvas/examples/styles.mjs`; the unit test fails when it is stale).

What it took off this list:

- **6, two spellings of a variant**: the examples no longer pass a look to a library component as a
  `$`-prop. An arrangement is `` const Layout = tiwi(Column)`items-start gap-3` ``, and only the
  controls' own props remain (`variant`, `size`).
- **7, three spellings of text**: one now: each file declares its text elements with `tiwi.text`.
- **R1, a variant option cannot be a number**: no example names `$gap="1.5"` any more; the gap is
  a class (`gap-1.5`), which Rust writes the same way. (`Row` and `Column` still declare the
  group; T161 removes it.)
- **10 of the Rust choices, variant enums of the library's layout components** (`ColumnGap::G3`):
  gone with them.

What it added, each a question for the owner (also on the Overview page):

- **A control cannot be given a Tiwi component.** Select, Button, Switch and SegmentedControl take
  no `className`, so `tiwi(Select)` does not work: the select's width stays a number
  (`width={160}`), where the rest of a file's looks are classes. Should every control take a
  `className` (its outer box), so that `` const SizeChoice = tiwi(Select)`w-40` `` works?
- **Wrappers become named components.** A table, a sidebar, a search field and the template list
  take their size from a wrapper, which is now a Tiwi component of its own
  (`` const Frame = tiwi.view`w-96 h-44` ``, `` const Search = tiwi.view`w-48` ``). Clearer than a class
  string, but still a wrapper. Extending them (`` tiwi(Table)`w-96 h-44` ``) would need them to take a
  `className`. The template list takes one, but a call site may only add a single class, so its
  rounded frame is a wrapper too.
- **The menu button's render prop spreads props**, which the rules forbid (no spreading):
  `trigger={(props) => <Button {...props}>Edit</Button>}`. Item 5's proposal (the trigger as a
  child, or a `MenuButton`) removes it.
- **The same small text is declared again in each file.** Six examples declare
  `` tiwi.text`text-xs text-secondary` `` under their own name (`Status`, `Caption`, `Placeholder`,
  `Detail`). The rules prefer a file's own declaration (`component-style.md`, "Open"); the
  alternative is a few named text components in the library for the common roles.
- **Row's default alignment.** `Row` centres its children unless told otherwise, so every
  `tiwi(Row)` in the examples writes `items-center` (or `items-start`) to say so; T161 removes the
  default.
- **Longer code.** The examples show their Style sections, one utility a line: the button example
  went from 24 lines to 44. The look is now read in one place, above the component.
- **Rust: `tiwi!` across crates.** `tiwi!` extends a component through a `macro_rules!` macro that
  is visible in its own crate only, so an app crate could not write `Layout = Column "…"` against
  the library's `Column` unless the library exports those macros (`#[macro_export]`, or a
  re-export the macro generates). It cannot extend a component that is not a `tiwi!` one (Select,
  Table) at all. The compiled test declares `Row` and `Column` beside the examples for this reason.
- **Library props are still bare adjectives.** The TSX uses today's names (`disabled`, `checked`,
  `invalid`, `destructive`, `framed`, `sortable`, `numeric`, `filled`, `separator`); T161 renames
  them. The Rust column writes predicates already (`is_disabled(true)`).

Items 1 to 14 below quote the code as it was written for T148; where the structure changed the
code, the change is above.

## TSX

### 1. One idea, several spellings: selection and row identity

The sidebar, the table, the list and the template list all show rows chosen from data, and each
spells the same things differently.

```tsx
<Sidebar sections={SECTIONS} selected={selected} onSelect={setSelected} />            // one id
<Table rows={rows} rowKey={(d) => d.id} selected={keys} onSelectionChange={setKeys} /> // ids, a function
<List items={items} selected={ids} onSelectionChange={setIds} />                       // ids, an `id` field
<TemplateList items={MESSAGES} keyField="id" ... />                                    // a field's name
```

- The data is `sections`, `rows` or `items`; the key is a field `id`, a function `rowKey`, or a
  name `keyField`; the selection event is `onSelect` (a string) or `onSelectionChange` (an array).
- `List` wants string ids, so data from SQLite is mapped (`id: String(n.id)`; the small app).

Proposed: one vocabulary for every collection: `items`, `itemKey` (a field name or a function),
`selected` / `onSelectedChange` with `selectionMode="single"` giving a string and `"multiple"` an
array; keys of any string or number.

### 2. Visible labels are the caller's, and some text is written twice

```tsx
<Text $weight="medium">Email</Text>
<TextInput label="Email" value={email} onChange={setEmail} />     // `label`: the accessible name only
<Switch checked={on} onChange={setOn}>Play sounds</Switch>         // children: the visible label
<Button onPress={save}>Save</Button>                                // children: the label
<IconButton icon={share} label="Share" />                           // `label`: required
<Tooltip label="Share"><IconButton icon={share} label="Share" /></Tooltip>
```

- A text field and a select have no visible label: the app writes one and repeats it as `label`.
- The visible label is `children` on Switch, Checkbox and Button, but `label` names the control
  on IconButton, and also exists (as the accessible name) on Switch and Checkbox.
- A tooltip repeats its icon button's label; the icon button's own comment says its label "is its
  tooltip (tranche 2)", which is not built yet.

Proposed: fields and selects take a visible `label` with a `labelPlacement` (above, before, none
with an accessible name); IconButton shows its `label` as its tooltip, so `Tooltip` is for
anything else.

### 3. Validation is a boolean and the message is the app's

```tsx
<TextInput label="Email" value={email} onChange={setEmail} invalid={invalid} />
{invalid ? <Text $tone="danger">An email address needs an @.</Text> : null}
```

The field turns red; the message, its place, its color and its announcement are the app's.
`invalidRing` ("accent" or "danger") is a pending choice that sits in the props.

Proposed: `error?: string` on fields: drawn under the field, announced with it, and `invalid` when
set.

### 4. Size comes from a wrapper for some controls and a prop for others

```tsx
<view className="w-48"><SearchField variant="light" /></view>     // no width, no className
<Select label="Size" options={SIZES} width={160} />                // a number
<view className="w-96 h-44"><Table ... framed /></view>            // takes className, but fills its parent
<view className="w-56 h-72 bg-chrome"><Sidebar ... /></view>       // and the sidebar's background is the caller's
```

Proposed: every component takes `className` (its outer box), and a sidebar draws its own
background.

### 5. A menu button is a render prop

```tsx
<Menu label="Edit" entries={EDIT} onAction={setChosen} trigger={(props) => <Button {...props}>Edit</Button>} />
```

The props it hands over (`onPress`, `open`, `popup`, `testID`) must all be spread. The menu's
accessible name and the button's label are written separately.

Proposed: `<MenuButton label="Edit" entries={EDIT} onAction={...} />` for the common case (with
`variant`, `size`, `icon`), keeping `trigger` for an unusual one. (Menus are in flight in T141;
this note does not touch them.)

### 6. Two spellings of a variant: `$size` and `size`

```tsx
<Column $gap="3" $align="start">                 // a styled component's variants: `$`, string digits
  <Button variant="primary" size="small">Save</Button>   // a control's props: no `$`
  <Text $tone="secondary">Saved {count} times</Text>
</Column>
```

A developer learns which components are styled components (Row, Column, Text, ButtonGroup) and
which are controls, because the former take `$`-props. `$gap="1.5"` is a string. In Rust a variant
cannot be named `1.5` or `3` (see R1).

Proposed: the library's layout components take plain props (`gap={3}`, `align="start"`), keeping
`$` for an app's own styled components; or every component's variants are `$`-props.

### 7. Text has three spellings

`<Text $tone="secondary">` (the component), `<text className="text-xs text-secondary">` (the
element), and `tiwi.text` components of the app's own (the template list's rows). The examples
use the component where they can; the template list's examples, here and in `docs/lists.md`,
declare their own. Proposed: say in the library's README that `Text` is the one to use for
ordinary text, and use it in the docs.

### 8. Overlays: rendered while open, or opened by a prop

```tsx
{open ? <Dialog title="Delete File?" description="“Report” will be deleted." onConfirm={...} onCancel={() => setOpen(false)} /> : null}
```

A dialog is rendered while open; a menu and a select open themselves; a tooltip opens itself; a
popover is rendered while open and anchored by a test id string (`anchor="share-button"`), which
mixes test ids into behavior. Proposed: `open` / `onOpenChange` on Dialog and Popover, and an
anchor given as a ref.

### 9. Props for previews sit beside the real ones

`forceState`, `defaultOpen`, `defaultSubmenu`, `defaultAt`, `showGlyphs`, `revealChevrons`,
`chromePreview`, `invalidRing` are in the props a developer's editor completes, documented as
"Previews only". Proposed: one `preview` prop (or a `<Preview>` context only), out of the main
props.

### 10. Tables: the app sorts, and cells are strings

```tsx
const COLUMNS: TableColumn<Doc>[] = [
  { id: "name", title: "Name", value: (d) => d.name, icon: (d) => (d.kind === "folder" ? folder : fileText), sortable: true },
  { id: "size", title: "Size", value: (d) => (d.kind === "folder" ? "--" : `${d.size} KB`), width: 90, numeric: true, sortable: true },
];
const rows = useMemo(() => { /* sort by sort.column, reverse when descending */ }, [sort]);
```

Every table that sorts writes the same `useMemo`. A column's `value` is the cell's text, so a
column cannot sort by the number it formats. Proposed: an optional `sortValue` per column and
`sortRows` (a helper, or the table sorting when the app gives no `onSort`).

### 11. Live queries: tables by hand, rows unchecked, parameters repeated

```tsx
const notes = useLiveQuery<Note>(
  "SELECT id, title, body FROM notes WHERE ? = 'all' OR folder = ? ORDER BY title",
  [folder, folder],
  ["notes"],
);
```

- The tables the query reads are listed by hand; a missing one is a query that never updates.
- `<Note>` asserts the row's shape; nothing checks it against the query.
- Parameters are positional; named ones (`:folder`) would not repeat.

Proposed: the tables read from the SQL (SQLite can report them); named parameters.

### 12. Template rows: the record is a stand-in

```tsx
row={(m) => (
  <MessageRow aria-label={m.subject} onPress={() => setOpened(m.id)}>
    {when(m.unread, <Dot />)}
    <From $unread={m.unread}>{m.from}</From>
  </MessageRow>
)}
```

`m` is a stand-in for any record: `when(...)` replaces `&&`, a field given to a variant with
several values needs `f.kind.is("folder", "file")`, and a handler reads the real record only if it
reads it before it returns. A mistake is an error at the first render, not a type error. This is
the price of rows that scroll without JavaScript (D81), and the lists document says so; the
examples show it is learnable but not obvious.

### 13. Windows: the title twice, and the unified layout's wrappers

```tsx
<WindowFrame title="Notes" layout="unified" toolbar={<Toolbar><ToolbarTitle title="Notes" /></Toolbar>}>
  <view className="flex flex-row w-full h-full">
    <view className="w-48 shrink-0"><Sidebar ... /></view>
    <WindowContent>...</WindowContent>
  </view>
</WindowFrame>
```

With a toolbar the window's title is written twice (the frame's accessible name and the
toolbar's title); the unified layout needs the app to lay out the sidebar and the content card
itself. Proposed: `ToolbarTitle` defaults to the window's title; a `sidebar` prop on the frame for
the unified layout.

### 14. Smaller things

- `ButtonGroup` has no `label`, `ToolbarGroup` has one (optional): a group of buttons outside a
  toolbar is not named for assistive technology.
- `Select`'s value is a `string`; `SegmentedControl` and `RadioGroup` are typed by their options
  (`V extends string`). Proposed: `Select<V>` as well.
- Shortcuts are strings (`"Mod+Shift+N"`), checked nowhere at compile time.
- Icons are imported by name from a module of 2,197 exports; the editor finds them, but a
  developer must know Lucide's names. Filled twins are typed (`filled` on an icon without one is a
  type error), which is good.
- A divider at the end of a pane is `border-r`: `border-e` (the start/end form the design asks
  for where direction matters) is refused by the class compiler ("logical borders follow the
  reading direction, which is not mapped"), while padding and margin have `ps-`/`pe-`. The small
  app's list pane hit it.
- `testID` (React Native's spelling) names an element for tests, agents and, through the popover's
  `anchor`, for behavior.

## Rust: what `tiwi!` already makes awkward (compiled today)

- **R1. A variant option cannot be a number.** The library's `Column` has `$gap="1.5"`; in
  `tiwi!` an option is an identifier, so the same component in Rust needs other names (`g1_5`), and
  "the same names in both languages" (spec 13, section 5) breaks for these components.
- **R2. Generated names to learn.** A group `size` on `Card` becomes `CardSize::Compact`; the
  developer must know the pattern `<Component><Group>`.
- **R3. Defaults are spelled differently:** `defaults: { size: regular }` against Tiwi's
  `$defaultVariants: { size: "regular" }`; booleans are `.warning(true)` against `$warning`.
- **R4. A style has nowhere to go.** `Card::new().style()` returns the core's style value; there is
  no element to give it to, and no one-off class (`className`) in Rust.

## Rust: choices the spec does not make

Spec 13, section 5 decides the model (components are functions that re-run, state in small
copyable handles, builder methods rather than a UI macro, the same names as the React interface).
Writing the examples out needed the following choices, which it does not make. Each is how the
proposed examples are written; the alternatives are the ones seen.

1. **Where things are imported from.** Written: one crate with modules, `use kit::prelude::*;`
   (elements, `use_state`, `use_memo`, `tw!`), `use kit::components::{...}`, `use kit::icons;`.
   Alternative: one crate per npm package (`kit_components`, `kit_icons`, `kit_live_query`), which
   mirrors the TypeScript exactly.
2. **What a component is.** Written: a plain function, `fn buttons() -> Element`, with no
   attribute. Alternatives: `#[component]`, which could generate a props builder; a trait on a
   props struct. Props are not shown by the examples (none of them takes any); how a parent
   passes them is open: function arguments, a props struct, or a builder generated by
   `#[component]`.
3. **Required props in `new`, the rest as methods.** Written: `Button::new("Save")`,
   `TextInput::new("Email")`, `Select::new("Size", options)`, `IconButton::new(icon, "Share")`,
   then `.variant(...)`, `.on_press(...)`. A component whose children are only text takes the text
   in `new` (Button, Switch, Checkbox, Text). Alternative: everything as methods
   (`Button::new().label("Save")`), closer to the TSX's props but longer.
4. **Children.** Written: `.child(x)` repeated, and `.children(iter)` for a list; `Option<_>` is a
   child (`.child(invalid.then(|| ...))`), standing for `{cond ? <X/> : null}`. Alternatives: a
   tuple (`.children((a, b, c))`), or an array of `Element`s with `.into()` on each.
5. **The end of a component.** Written: `.into()` to turn the outer builder into an `Element`.
   Alternative: returning `impl IntoElement`, which removes the `.into()`.
6. **State.** Written: `use_state(|| 0)` returns a `Copy` handle with `get()` (a clone),
   `set(v)`, `update(|v| ...)` and `with(|v| ...)` (to read without cloning a string or a vector).
   Spec 13 names `use_state` only.
7. **Derived values without dependency lists.** Written: `use_memo(move || ...)`, recomputed when
   state it read changes, as spec 13 says components re-run. Alternative: an explicit key
   (`use_memo(sort.get(), |sort| ...)`), as React does.
8. **Event handlers.** Written: closures with the value, `on_change(move |text| email.set(text))`,
   `move` on every handler that captures a state handle; names in snake case (`on_press`,
   `on_selection_change`, `aria_label`).
9. **One-off classes.** Written: `.class(tw!("w-72"))`, a macro resolved when compiled, as
   `tiwi!` is. Spec 13 names `tiwi!` (and an older `styled!`) only.
10. **Variant enums of the library's components.** Written: `ColumnGap::G3`, `ColumnGap::G1_5`
    (R1); `TextTone::Secondary`; `ControlSize::Small`.
11. **Icons.** Written: constants, `icons::TRASH`, `icons::FILE_TEXT` (Rust's style for constants).
    Alternative: lower case (`icons::trash`) to match the TypeScript names, with the lint allowed.
12. **The menu's trigger.** Written as in TSX, a closure: `.trigger(|props| Button::new("Edit").opens(props))`.
    Alternative: the menu takes the button (`.trigger(Button::new("Edit"))`) and sets its props
    itself, which Rust's builders make easy and which would suit the TSX too (item 5).
13. **Template lists.** Written: `#[derive(Record)]` with `#[key]` on the key field; the row
    closure receives `Fields<Message>` (typed stand-ins for the fields), `when(m.unread, Dot::new())`;
    and a press handler receives the pressed record (`on_press(move |m: &Message| ...)`), which
    Rust needs (it cannot read a stand-in after the fact as JavaScript does) and which is simpler
    than the TSX. Styled components of `tiwi!` are element builders here (`MessageRow::new().child(...)`),
    which `tiwi!` does not do today (R4).
14. **Live queries.** Written: `use_live_query::<Note>(sql, params![...], &["notes"])` with
    `#[derive(Row)]` on the row type. Alternative: a query macro checked against the schema when
    compiled, which would fix item 11 of the TSX list for Rust.
15. **Running an app.** Written: `fn main() { kit::run(notes_app); }`. How the window that
    `kit::run` opens relates to `WindowFrame` (our frame, drawn inside the canvas today) is not
    designed for either language.
16. **Elements.** Written: functions in lower case, `view()` and `text()`, as the TSX's
    intrinsic `<view>` and `<text>`.
17. **Numbers.** Written: points as `f32` (`.width(640.0)`), as the core's style values are.
18. **The three parts in Rust.** Written: the same separators as the TSX (`//`, `// Style.`,
    `//`), a `tiwi!` block as the Style section, and `tiwi!` in the prelude rather than imported.
19. **Props.** Written: a struct named after the component with `pub` fields, booleans as
    predicates (`is_on`, `is_disabled`), an absent value as `Option<_>`, a handler as
    `Callback<bool>`; the component is a function taking the struct by value and destructuring it
    on its first line (`let SettingRowProps { title, .. } = props;`), as the TSX does.
20. **Booleans on the library's builders.** Written: predicates, `.is_disabled(true)`,
    `.is_checked(on)`, `.is_destructive(true)`, ahead of the TSX's rename.
21. **A Tiwi component as an element.** Written: `Layout::new().child(…)`: the struct `tiwi!`
    generates is also the element, with its variants as methods (`From::new().unread(m.is_unread)`).
    Today it only has `style()`.

## What the examples could not show

- Selectable and copyable code: a code view's text is not selectable, because a colored line is
  several text elements and the framework's selection does not cross elements (one element can be
  made selectable with `select-text`). Copying goes through the code view's Copy button, which the
  canvas wires to the platform's own command (`pbcopy`, `wl-copy`), because the framework has no
  clipboard service yet. Both are gaps of the framework, not of the page.
- A cheap code view: with no runs of differently colored text inside one text element, a colored
  line is a row of text elements, so a page with four code views is a thousand elements or more.
  The first version (a styled component per run) took the canvas's switch to the Table and lists
  page to 131 ms on the workflow's runner, over the 100 ms budget (run 50236262439); plain
  elements per run and one example per page brought it back (T148). Rich text (runs in one
  element, spec 13, section 3) would make it one element per line and give selection across a
  line.
- Rust's live results: nothing in Rust can render, so only the styling example compares the two
  languages, by style (`crates/kit-macros/tests/ts_equality.rs`), not by element tree.
