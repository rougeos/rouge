# Controls: SwiftUI's inventory against ours

**State: a study** (T177, 2026-12-18), not kept current. What the library has now is in [its
README](../../packages/components/README.md).

T177, 2026-12-18. The owner asked: "Do an inventory of standard SwiftUI controls, and tell me what
we're missing", and named the fancier pieces too ("like the animated numbers (when counting down
a time for example)"). This document lists them so that the owner can choose what gets built. It
has three parts: the standard controls, the fancier pieces, and a recommendation that ends with
the question for the owner.

**Sources.** On Apple's side: the SwiftUI documentation at SDK 27.3, read topic page by topic
page with each symbol's platforms (controls and indicators, menus and commands, lists, tables,
navigation, modal presentations, toolbars, search, text input and output, layout, scroll views,
view groupings, images, drawing and graphics, documents, view styles, animations), the Symbols
framework's effects, and the platform notes for sensory feedback. On ours: the exports of
`packages/components/src/index.ts`, each component's file and canvas entry, `design/inventory.md`,
`design/components.md`, `design/gaps.md`, the prototypes and the Tasks app, the core's style and
motion (`crates/core/src/style.rs`, `motion.rs`, `props.rs`), the backend's mapping
(`crates/backend-rune/src/motion.rs`), the style package's README and utilities, and the
renderer's own source where the core does not reach.

**How to read the columns.**

- **Ours:** **HAVE** with the export's name; **PART** with what is missing; **MISSING**. A piece
  that exists only in a prototype or in the Tasks app is PART at best, and says where.
- **Build:** **S** is about a day of an agent's work; **M** is several days; **L** needs design
  work or a change to the core or the renderer. The reason follows in a few words.
- **Guideline:** what the classic macOS interface guidelines ask for that our version must follow
  (D63). Blank when there is nothing beyond the obvious.

iPhone-only pieces are left out (the wheel picker and wheel date picker, the navigation-link
picker, the page tab view, the list's grouped styles, hover effects). iPad pieces are kept where
they matter on a desktop with a pointer and a keyboard.

---

## Part 1: the standard controls

### Buttons and links

| Control | What it is | Ours | Build | Guideline |
| --- | --- | --- | --- | --- |
| Button, bordered (`.bordered`) | A labelled action with a shape | HAVE `Button` (`base`) | | Title case; a verb |
| Button, prominent (`.borderedProminent`) | The emphasized action | HAVE `Button variant="primary"`, `isDefault` | | Only the default button is prominent; Return presses it |
| Button, borderless and plain | An action with no shape at rest | HAVE `Button variant="light"` (`isBare`), `IconButton` | | |
| Button, link style (`.link`) | An action that reads as a link | HAVE `Link` (a run inside text) | | |
| Button roles: destructive, cancel | Red text for a destructive action; Escape for cancel | PART: `isCancel` and `IconButton variant="danger"`; no destructive text `Button` | S: one variant | A destructive button is never the default |
| Button sizes (`.controlSize`: mini to extra large) | Five sizes | PART: `small`, `regular`, `large` (scale.ts) | S: extra large exists in the reference's sizes | |
| Toggle button (`.toggleStyle(.button)`) | A button that stays on | PART: `IconButton checked`; no text `Button` that stays on | S | |
| Accessory bar buttons (`.accessoryBar`, `.accessoryBarAction`) | Small toggles in a filter bar (Finder's search scopes) | MISSING | S: a variant of the toggle button | |
| Help button (`HelpLink`) | The round "?" button that opens help | MISSING | S | Bottom corner of dialogs and settings panes |
| Glass buttons (`.glass`, `.glassProminent`) | Buttons on Liquid Glass | MISSING; see Part 2 | L | The owner chose the pre-glass look (D62) |

### Toggles and pickers

| Control | What it is | Ours | Build | Guideline |
| --- | --- | --- | --- | --- |
| Toggle, switch | On and off, taking effect at once | HAVE `Switch` | | A switch for an immediate setting; not mixed with checkboxes in one list (D63) |
| Toggle, checkbox | On, off or mixed | HAVE `Checkbox` (`isMixed`) | | The label is part of the target |
| Picker, menu (pop-up button) | One value from a list, shown on a button | PART `Select`: options are text only (no icons) | S | Opens over the trigger with the chosen row on the label (built) |
| Picker, segmented | One value from a few segments | HAVE `SegmentedControl` | | Selection does not follow focus |
| Picker, radio group (macOS) | One value from a column of radio buttons | PART `RadioGroup`: vertical only; no horizontal layout | S | |
| Picker, inline | The options in place: radio buttons in a form, checked items in a menu | HAVE `RadioGroup`, `Menu` entries with `isChecked` | | |
| Picker, palette | A row of swatches or symbols, one chosen (in a menu or toolbar) | MISSING | M: a grid row inside the popup | |
| Picker, tabs (new in macOS 27) | Segments drawn as tabs | MISSING | S, after the tab view | |
| Picker, pop-up button style | AppKit's pop-up named as a style | HAVE `Select` | | |

### Values and progress

| Control | What it is | Ours | Build | Guideline |
| --- | --- | --- | --- | --- |
| Slider | A value in a range | PART `Slider`: ticks and stops at ticks; no minimum and maximum labels or images, no tick labels, no neutral value (new in macOS 26), no vertical form | S | Ticks below the track; no fill with ticks (built) |
| Stepper | Up and down arrows that change a number | MISSING | S | Beside a number field; held, it repeats |
| Progress, linear, determinate | A bar filled to a share | MISSING | S | Determinate when the length is known |
| Progress, linear, indeterminate | A bar that moves while the length is unknown | MISSING | S: a loop the renderer runs (`loop-*`) | |
| Progress, circular, determinate | A small ring or pie filled to a share | MISSING | S | |
| Progress, circular, indeterminate (spinner) | The spinning wheel | MISSING (inventory: Spinner) | S: `animate-spin` exists | Spinners for short waits only |
| Gauge, linear capacity (`.linearCapacity`, `.accessoryLinearCapacity`) | A bar showing how full something is (a level indicator) | MISSING | S | |
| Gauge, linear with a marker (`.accessoryLinear`) | A track with a marker at the value | MISSING | S | |
| Gauge, circular (`.accessoryCircular`, `.accessoryCircularCapacity`) | An open ring with a marker; a closed ring filled | MISSING; see Part 2 | M: arcs | |

### Dates and colors

| Control | What it is | Ours | Build | Guideline |
| --- | --- | --- | --- | --- |
| Date picker, compact | The date as text; a press opens a calendar | MISSING | M: a popover with a month grid; dates by locale (Q86) | |
| Date picker, field (macOS) | An editable field, one part (day, month, year, hour) at a time | MISSING | M: a field edited part by part with the arrow keys | Up and Down change the part under the caret |
| Date picker, stepper field (macOS) | The field with a stepper beside it | MISSING | S, after the field and the stepper | |
| Date picker, graphical | A month grid; for times, a clock face | MISSING | M | |
| Multiple dates (`MultiDatePicker`, iPad) | Several dates chosen on a month grid | MISSING | M, after the graphical picker | |
| Time picker (`displayedComponents: .hourAndMinute`) | Hours and minutes in the field forms | MISSING | S, with the field | 12 or 24 hours from the locale |
| Color picker | A color well; a press opens the color panel | MISSING | L: a color panel (wheel, sliders, swatches, eyedropper); the eyedropper needs the compositor | |

### Text

| Control | What it is | Ours | Build | Guideline |
| --- | --- | --- | --- | --- |
| Text | Static text | HAVE `Text` | | |
| Selectable text (`.textSelection`) | Text the user can select and copy | PART: `select-text` on one text element; no selection across elements | M: selection across elements in the core | |
| Styled text (Markdown, `AttributedString`) | Bold, italic, links and code inside one paragraph | PART: runs and `Link` (proposals/inline-text.md); the Tasks app's `Markdown.tsx` is its own | M | |
| Label (`LabelStyle`: title and icon, icon only, title only) | An icon with a title, as one piece | MISSING (Button takes `icon`; no standalone label) | S | |
| Text field | One line of text | HAVE `TextInput` | | Focus ring however focus arrived (built) |
| Text field, bordered (new in macOS 27) | The field with a border shape: capsule or rounded | PART `TextInput` (`base`, `light`) | S | |
| Text field with a format | A field that parses and formats numbers, currency, dates | MISSING | M: formatting in the core (Q86) | Reformat on leaving the field, not while typing |
| Text field with suggestions (`.textInputSuggestions`, macOS) | Completions under the field as one types (a combo box) | MISSING (inventory: Combobox) | M: a popup list tied to a field | |
| Secure field | A password field | HAVE `TextInput secure` | | macOS shows a caps-lock mark in the field |
| Text editor | Multi-line plain text | HAVE `TextArea` (`grow`, `minLines`, `maxLines`) | | |
| Text editor, rich text (new in macOS 26) | Editing bold, italic, lists and links | MISSING | L: editable runs in the renderer's editor | Format menu and Command-B, Command-I |
| Find and replace (`.findNavigator`, macOS 26) | Command-F bar over a text editor | MISSING | M | |
| Token field | Names turned into tokens as one types (mail recipients) | MISSING (SwiftUI has it only in search) | M | |

### Menus and commands

| Control | What it is | Ours | Build | Guideline |
| --- | --- | --- | --- | --- |
| Menu (pull-down) | A button that opens a list of actions | HAVE `Menu`: icons, shortcuts, checked and destructive items, groups, separators, submenus | | Ellipsis on an item that asks for more |
| Menu with a primary action | A press runs the action; the arrow opens the menu | MISSING | S: `JoinedButtons` with a `Menu` | |
| Context menu | The menu on a secondary press | HAVE `ContextMenu` | | Every item also elsewhere (menu bar, toolbar) |
| Context menu for a selection (`forSelectionType`) | One menu for the selected rows of a list or table | HAVE for `Table`: `ContextMenu` with `entries` made for the rows (T1670) | S: the same in `List` and `Sidebar` | |
| Menu bar menus (`CommandMenu`, `CommandGroup`) | The app's menus in the menu bar | PART `MenuBar`: draws the menus; no commands service (enabled state, standard Edit and Window items) | L: commands are a framework service | Every command in the menu bar |
| Keyboard shortcuts (`.keyboardShortcut`) | A key combination on a control | PART: `Shortcut` shows them; Return and Escape bound (`isDefault`, `isCancel`); nothing else bound | M, with the commands service | Standard shortcuts keep their meanings |
| Menu bar extra | An app's menu in the system's status area | MISSING | L: the shell's | |

### Lists, tables and outlines

| Control | What it is | Ours | Build | Guideline |
| --- | --- | --- | --- | --- |
| List (plain, inset) | A column of selectable rows | HAVE `List`: icon, title, subtitle, accessory, initials, count; single and multiple selection | | Selection kept as AppKit keeps it (built) |
| List sections | Headers (and footers) over groups of rows | PART: not in `List`; the Tasks app has its own (`tools/tasks/src/taskList.tsx`) | S | |
| List, sidebar style | The source list | HAVE `Sidebar`: sections, disclosure, counts, row actions | | |
| List, bordered, alternating rows (macOS) | A list framed in a page, bands on every other row | PART: `List alternating`; no frame (`Table framed` has one) | S | |
| List rows of any content | Rows the app draws itself | PART: rows are data (`ListItem`); apps build their own on the template list | M: an app-defined row on the template list | |
| Reordering and deleting rows (`onMove`, `onDelete`, `reorderable` new in macOS 27) | Drag to reorder; Delete key removes | MISSING | M: drags within a list; lists do not animate for now | |
| Table | Columns, sorting, selection | PART `Table`: text cells only (one icon in the first column), at most 8 columns fixed for the table's life; no resizing, reordering or hiding of columns; no editable cells | M | Click a header to sort, again to reverse (built) |
| Table column customization | Columns the user resizes, reorders and hides, kept | MISSING | M | |
| Hierarchical table (`DisclosureTableRow`) | Rows that expand in place (Finder's list view) | MISSING | M | Option-click expands all |
| Outline (`OutlineGroup`, list with children) | A tree of rows | PART: `Sidebar` only | M, with the hierarchical table | Right and Left expand and collapse (built in `Sidebar`) |
| Badge (`.badge`) | A count at a row's end | PART: in `List` and `Sidebar` rows; no standalone badge | S | |
| Grid of items (`LazyVGrid`, `LazyHGrid`) | Tiles that wrap (an icon view, a photo grid) | MISSING (the Files prototype's Icons and Gallery views are disabled) | L: a grid form of the template list | |

### Navigation and windows

| Control | What it is | Ours | Build | Guideline |
| --- | --- | --- | --- | --- |
| Split view, two columns (`NavigationSplitView`) | Sidebar and content | HAVE: `SplitView` with a pane that `isSidebar`, in `WindowFrame layout="unified"` (T822) | | View menu and Control-Command-S toggle the sidebar |
| Split view, three columns | Sidebar, list and detail (Mail) | HAVE: `SplitView` with three panes (T822); the Tasks app still lays out its own | | |
| Resizable panes (`HSplitView`, `VSplitView`) | Panes with a divider to drag | PART: `SplitView` divides a width, not a height, and one `SplitView` is a window's whole content (T822) | S to M: the vertical one | Double-click a divider to collapse where it makes sense |
| Arrangement view (new in macOS 27.1) | A primary view with a secondary one overlaid or beside it | MISSING | M | |
| Navigation stack | Push a view, go back | MISSING as a component; the Files prototype keeps its own history | S: back and forward in the toolbar with a history | Command-[ and Command-] |
| Tab view (`TabView`) | Tabs that switch the content | MISSING (a tab list exists only in the old demo app) | M | |
| Tab view, sidebar adaptable | Tabs that become a sidebar | MISSING | M, after the tab view | |
| Tab view, grouped (macOS) | Tabs as one segmented group in the toolbar | MISSING | S, after the tab view | |
| Document and browser tabs | A tab bar of windows' documents; drag to reorder or tear off | MISSING (inventory: Tab bar) | L: tearing a tab into a window needs the window manager | Command-Shift-[ and ] switch tabs |
| Inspector (`.inspector`) | A trailing panel, resizable, shown from the toolbar | MISSING | M | View menu toggle |
| Settings window (`Settings` scene) | An app's preferences, panes switched in its toolbar | MISSING | M: a window kind | Command-comma opens it |
| Window frame and title | The window's chrome | HAVE `WindowFrame`, `WindowContent` | | |
| Navigation title and subtitle | Title and subtitle in the toolbar | HAVE `ToolbarTitle` | | |

### Toolbars and search

| Control | What it is | Ours | Build | Guideline |
| --- | --- | --- | --- | --- |
| Toolbar, items and groups | Controls in the window's toolbar | HAVE `Toolbar`, `ToolbarGroup`, `ToolbarSpace` | | |
| Toolbar placements (principal, navigation, status, confirmation) | Where an item sits | PART: the app orders items by hand | S | |
| Toolbar customization (`toolbar(id:)`) | The user adds, removes and moves items | MISSING | M: a customization sheet and saved state | Customize Toolbar in the View menu |
| Toolbar overflow | Items that do not fit go into a menu | MISSING | S | |
| Toolbar labels (`toolbarLabelStyle`) | Text under or beside the icons | MISSING | S | |
| Search field (`.searchable`) | The toolbar's search | HAVE `SearchField` | | Escape clears (built) |
| Search suggestions | A list under the field while typing | MISSING | M, with the combo box | |
| Search scopes | A scope bar under the toolbar ("This Mac", the folder) | MISSING | S: segmented control or accessory buttons | |
| Search tokens | Filters as tokens in the field | MISSING | M, with the token field | |

### Modal presentations

| Control | What it is | Ours | Build | Guideline |
| --- | --- | --- | --- | --- |
| Alert | A short question that blocks | PART `Dialog`: two buttons (OK, Cancel) only; no icon or severity (`dialogIcon`, `dialogSeverity`), no third button, no "Do not ask again" (`dialogSuppressionToggle`) | S | Up to three buttons, the default at the end; a document's alert is a sheet on its window |
| Confirmation dialog | Several actions, one destructive | PART `Dialog destructive`: two buttons | S, with the alert | Cancel is the default when the action destroys |
| Sheet | A modal panel attached to the window | MISSING (`Dialog` is the nearest) | M | Slides from the toolbar's edge; one per window |
| Popover | Content beside its anchor | PART `Popover`: no arrow pointing at the anchor | S | Points at what it came from; closes on a press outside |
| Help tooltip (`.help`) | A short description on rest | HAVE `Tooltip` | | Appears after a rest; describes, does not name the obvious |
| Presentation sizes and placement | Form, page or fitted sheets; centered or to a side (macOS 27) | MISSING | S, with the sheet | |
| Open and save panels (`fileImporter`, `fileExporter`, `fileMover`) | Choose a file to open, a place to save | MISSING | L: a system file dialog (the shell's) | Command-O, Command-S; Save As with a name field |

### Layout and grouping

| Control | What it is | Ours | Build | Guideline |
| --- | --- | --- | --- | --- |
| Stacks (`HStack`, `VStack`, `ZStack`, `Spacer`) | Rows, columns, layers | HAVE `Row`, `Column`; layers and spacers are classes (`absolute`, `grow`) | | |
| Divider | A hairline between groups | MISSING as a component (menus draw their own) | S | |
| Form, columns (macOS) | Labels in a column aligned to the end, controls aligned on one edge | MISSING | S | Labels end-aligned with a colon; controls left-aligned on one line |
| Form, grouped | Rounded sections of rows, label at the start and control at the end | MISSING | M: the look of a settings pane | |
| Labeled content (`LabeledContent`) | A label with its value or control, aligned in a form | MISSING | S, with the form | |
| Section | A titled group in a form or a list | PART: groups in `Menu`, sections in `Sidebar`; none in forms or `List` | S, with the form | |
| Group box | A titled box around related controls | MISSING | S | |
| Disclosure group | A triangle that shows or hides content | MISSING (inventory: Collapsible); `Sidebar` has its own | S | Points to the end when closed, down when open |
| Control group | Related buttons joined; back and forward | HAVE `JoinedButtons`, `ButtonGroup`, `ToolbarGroup` | | |
| Control group, compact menu | The group folded into one menu | MISSING | S | |
| Grid (`Grid`, `GridRow`) | Static rows and columns that align | MISSING: grid classes not mapped though the renderer has grid layout (design/gaps.md, group B) | S | |
| View that fits (`ViewThatFits`) | The first child that fits the space | MISSING | M: measuring and choosing in the core | |
| Scroll view | Scrolling content | HAVE: the `<scroll>` element (macOS physics, overlay bars, fades, insets) | | Overlay scroll bars (built) |
| Scroll position (`ScrollViewReader`, `scrollPosition`) | Scroll to a row; read the position | PART: `reveal`, `initialScroll` on the lists | S | |

### Images and indicators

| Control | What it is | Ours | Build | Guideline |
| --- | --- | --- | --- | --- |
| Image | A picture from a file or data | MISSING: no image element in the core (design/gaps.md) | M | |
| Async image | A picture loaded from a URL, with a placeholder | MISSING | S, after the image | |
| Symbols (system icons) | Icons with weights, scales, variants and rendering modes | PART `Icon`: our icon set with stroke widths and filled twins; no hierarchical, palette or multicolor rendering | M: layered icons | |
| Content unavailable (`ContentUnavailableView`) | The empty state: icon, title, text, actions; a search variant | PART: built inside the Messages prototype and the Tasks app (`Empty`); not in the library | S | |
| Shapes (`Rectangle`, `Circle`, `Capsule`, `Path`) | Drawn shapes | PART: boxes with corners; paths only as icon glyphs | M: a shape element on the renderer's vector paths | |
| Canvas | Drawing by code | MISSING | L | |

### Documents and sharing

| Control | What it is | Ours | Build | Guideline |
| --- | --- | --- | --- | --- |
| Document app (`DocumentGroup`) | New, open, save, revert, a window per document | MISSING | L: an app model, not a control | Autosave and versions |
| Rename (`RenameButton`, editable row) | Rename in place | MISSING (the Files prototype: "the table has no editable cell yet") | M | Return starts and ends renaming |
| Share (`ShareLink`) | The share menu | MISSING (only the icon, `ShareIcon.canvas.tsx`) | L: a share service | |
| Paste button (`PasteButton`) | Paste without asking for clipboard access | MISSING | L: the clipboard is not a framework service yet | |
| Drag and drop (`draggable`, `dropDestination`) | Drag items within and between apps | PART: drags inside a window (docs/drags.md); nothing between apps; no drop zone (inventory) | L | Drop target highlighted while dragging over |

### Counts

121 rows: **HAVE 25**, **PART 29**, **MISSING 67**. Of the 96 to build: 46 S, 37 M, 13 L.

---

## Part 2: the fancier pieces

What SwiftUI gives beyond plain controls to make an interface feel alive, each against what the
renderer offers. **Renderer** says where the building block is: **core** (our style and props
reach it today), **renderer only** (the renderer has it; the core does not expose it yet), or
**none**.

**Our motion rules, as fixed** (`design/README.md`, D62 and D63): no entrance animations by
default, frame-perfect is the baseline; nothing changes on hover; the pressed state is not
animated; lists do not animate for now; and "animations are added once we have consistent, high
performance, frame perfect UI", until then none is added. So every animated piece below needs the
owner's go-ahead even where it fits the rules' spirit. **Rules** says: **fits** (no exception
needed), **exception** (the owner would list it as allowed motion), or **against** (conflicts
with a rule).

The sketch is the call site in TSX; the Rust twin is named (spec 13's Rust interface is not built;
a component is a function taking its props struct).

### Content transitions

| Piece | What it does | Ours | Build | Renderer | Rules | Written as (Rust twin) |
| --- | --- | --- | --- | --- | --- | --- |
| Numeric text (`.contentTransition(.numericText(countsDown:))`, `.numericText(value:)`) | Digits roll when a number changes; the owner's example, a countdown. Detail below | MISSING | M | renderer only: a roll transition (old glyph out before the new one shows); core: `tabular-nums`, clipping, blur, springs | exception | `<NumberText value={secondsLeft} format={formatDuration} direction="down" />` (`number_text`) |
| Opacity (`.opacity`) | The old content fades as the new fades in | MISSING as a component | S | core: `enter-fade`, `exit-fade` on content keyed by value | exception | `<Crossfade contentKey={status}>…</Crossfade>` (`crossfade`) |
| Interpolate (`.interpolate`) | Glyphs morph in weight, size or color; falls back to opacity | MISSING | L | none for glyphs (the renderer morphs vector paths, not text) | exception | `<Text $transition="interpolate">` (`text`) |
| Symbol replace (`.symbolEffect(.replace)`, magic replace) | One icon swaps for another; magic replace morphs the shared strokes (a slash added) | MISSING | M | renderer only: a blur-and-scale replace transition and path morphing | exception | `<Icon icon={isMuted ? speakerOff : speaker} transition="replace" />` (`icon`) |

#### What SwiftUI's numeric text does

- It applies to text whose characters are mostly digits. Apple calls it a transition "tailored to
  numeric characters that count up or down".
- It plays only inside an animation (`withAnimation`, or `.animation(_:value:)`); without one the
  text changes at once. The animation's spring times it.
- Per character: digits that do not change stay where they are, untouched. Each digit that
  changes leaves and its replacement arrives: the old one moves vertically out of its place and
  the new one comes in from the other side. Both blur and fade while they move.
- Direction: `numericText(value:)` compares the old and new values: rising, the digits roll up;
  falling, they roll down. `numericText(countsDown: true)` fixes it downward, as for a timer.
- Width: SwiftUI does not force equal digit widths. With proportional digits, a change of width
  moves the neighboring digits sideways on the same animation; `.monospacedDigit()` (tabular
  figures) is the common advice, so that only the changed digits move.
- A digit added or removed at the front (9 to 10) enters or leaves the same way, and the text's
  width animates.
- Apple documents the purpose and the need for an animation, not the look. The per-digit move,
  the blur and the direction are as the transition is commonly observed and described; their
  exact distances, blur radius and timing are not published, and were not measured for this
  document (see the end).

### Symbol effects

Our icons are single-layer strokes (`Icon`, `@rouge-kit/icons`); SF Symbols have layers, which
several effects animate one by one. A layer-by-layer effect needs layered icons first.

| Piece | What it does | Ours | Build | Renderer | Rules | Written as (Rust twin) |
| --- | --- | --- | --- | --- | --- | --- |
| Bounce, wiggle (macOS 14, 15) | A short bump or shake on an event (a new message) | MISSING | S whole icon; L by layer | core: springs, offset, scale, rotation; `loop-bounce` | exception | `<Icon icon={bell} effect="bounce" trigger={unread} />` (`icon`) |
| Pulse, breathe (14, 15) | Opacity or scale that pulses while a state lasts (recording) | MISSING | S whole icon | core: `loop-pulse`, `loop-ping` | fits: a loop that shows an ongoing state; stops under reduced motion | `<Icon icon={mic} effect="pulse" isActive={isRecording} />` |
| Rotate (15) | Turns while active (a fan, a sync arrow) | MISSING | S whole icon | core: `animate-spin` | fits, as the spinner | `<Icon icon={sync} effect="rotate" isActive={isSyncing} />` |
| Variable color (14) | Layers light up in turn (Wi-Fi bars searching) | MISSING | L: layered icons | core: loops on each layer | fits: shows waiting | `<Icon icon={wifi} effect="variableColor" isActive />` |
| Scale, appear, disappear (14) | Grows to a held scale; shows or hides with a pop | MISSING | S | core: scale with springs, `enter-scale`, `exit-scale` | exception | `<Icon icon={check} effect="appear" />` |
| Draw on, draw off (macOS 26) | Strokes trace the icon in or out, as by hand | MISSING | M | renderer only: a draw transition that traces strokes from first point to last | exception | `<Icon icon={check} transition="draw" />` |

### Gauges, progress and time

| Piece | What it does | Ours | Build | Renderer | Rules | Written as (Rust twin) |
| --- | --- | --- | --- | --- | --- | --- |
| Gauge, circular (`.accessoryCircular`, `.accessoryCircularCapacity`) | A ring that fills, or an open ring with a marker; value in the middle | MISSING | M: arcs drawn from computed paths | core: icon paths; renderer only: vector shapes | fits | `<Gauge value={0.72} style="ring" label="Battery" />` (`gauge`) |
| Progress with a timer (`ProgressView(timerInterval:)`) | A bar that empties by itself between two dates | MISSING | M: a linear run of a width over a duration; linear curves are build errors today | none: the core takes springs and overshooting curves only | fits: shows time passing | `<ProgressBar endsAt={deadline} />` (`progress_bar`) |
| Live timer text (`Text(timerInterval:)`, `Text(.timer)`) | Text that counts by itself, every second | MISSING | S: an app timer redraws one text | core: a commit a second | fits | `<TimerText endsAt={deadline} />`, or `NumberText` for the roll |
| Timeline view (`TimelineView`) | Redraws on a schedule: every second, every frame, at dates | MISSING | M: a schedule in the core; a frame-by-frame schedule would send a commit a frame from the app | none | fits (no motion by itself) | `<Timeline every={1}>{now => …}</Timeline>` (`timeline`) |

### Choreographed motion

| Piece | What it does | Ours | Build | Renderer | Rules | Written as (Rust twin) |
| --- | --- | --- | --- | --- | --- | --- |
| View transitions (`.transition`: opacity, scale, slide, push, move, blur) | How a view enters and leaves | HAVE as classes: `enter-*`, `exit-*` | nothing to build | core: fade, scale, four slides, push, blur | against for entrances (no entrance animation by default) | `className="enter-fade exit-fade"` on the element |
| Matched geometry (`matchedGeometryEffect`) | One view flies into another's place and size (a selection pill moving between segments) | PART: the `matched` prop; no component uses it | S per use | core: `matched` with its own spring | exception | `<view matched="selection" />` on both ends |
| Navigation zoom (`.navigationTransition(.zoom)`, iOS; `matchedTransitionSource`) | A thumbnail grows into the opened view (Photos) | MISSING | M | core: `matched` | exception | `<PhotoThumb matched={photo.id} />` and the viewer with the same id |
| Phase animator (`PhaseAnimator`) | Steps through phases, each animated, on a trigger or in a loop | MISSING | M | renderer only: phase cycling and staggers (`delay-*` is a build error in the core) | exception | `<Phases phases={["rest", "up", "rest"]} trigger={sent}>…</Phases>` (`phases`) |
| Keyframe animator (`KeyframeAnimator`) | Tracks of keyframes (linear, cubic, spring) per property | MISSING | M | renderer only: keyframe tracks of the same four kinds | exception | `<Keyframes trigger={shake} tracks={shakeTracks}>…</Keyframes>` (`keyframes`) |
| Spring presets (`.smooth`, `.snappy`, `.bouncy`) | Named springs: 0.5 s with bounce 0, 0.15 and 0.3 | PART: `spring-smooth` matches (0.5, 0); ours `spring-snappy` is 0.3 s with 0.1 and `spring-bouncy` 0.55 s with 0.45 | S: align or rename | core: springs with duration and bounce, retargeted with their speed | fits (curves only) | `className="spring-snappy"` |
| Scroll transitions (`.scrollTransition`) | Items fade or scale as they enter and leave the visible area | MISSING | M: a value per item for its place in the view | core: bindings from a scroll offset to opacity, offset, scale, rotation and blur, on the drawing thread | exception (lists do not animate for now) | `<Card bind={scrollPhase("fade")} />` |
| Scroll target behavior (paging, view-aligned) | Scrolling stops on a page or an item's edge | MISSING | M: the glide's end changed in the backend's physics | none | fits: scrolling physics | `<scroll className="snap-items">` |
| Swipe actions (`.swipeActions`; trackpad on macOS) | Two fingers on a row reveal buttons; a full swipe acts | MISSING | M | core: elements that follow a drag on the drawing thread (docs/drags.md) | fits: a spring following the finger | `<List swipeActions={row => [archive, remove]} />` |
| Pull to refresh (`.refreshable`) | Pull past the top to reload; a spinner while it loads | MISSING | M | core: `bounce-always-y`, the scroll offset as a shared value | fits | `<List onRefresh={reload} />` |
| Sensory feedback (`.sensoryFeedback`) | A haptic tap; on the Mac only `alignment` and `levelChange`, through the trackpad | MISSING | L: a platform service; most Linux trackpads have no haptics | none | fits | `useFeedback("alignment")` (`feedback`) |

### Surfaces and placeholders

| Piece | What it does | Ours | Build | Renderer | Rules | Written as (Rust twin) |
| --- | --- | --- | --- | --- | --- | --- |
| Materials (`.ultraThinMaterial` to `.ultraThickMaterial`, `.bar`) | Translucent fills that blur what is behind | PART: one material, `bg-material` with `backdrop-material` (blur and saturation, T061); behind-window vibrancy needs the compositor (design/gaps.md) | M | core: backdrop blur and saturation | fits | `className="bg-material backdrop-material"` |
| Liquid Glass (`.glassEffect`, `GlassEffectContainer`, glass buttons; macOS 26) | Glass with lensing and highlights; nearby shapes merge and morph | MISSING | L: design; the owner chose the pre-glass look (D62) | none for the lensing (the core has backdrop blur) | exception (shapes morph) | `<Glass>…</Glass>` (`glass`) |
| Mesh gradient (`MeshGradient`, macOS 15) | Colors on a grid of points, blended smoothly | MISSING | M | renderer only: radial gradients and a mesh-gradient fill (the core has linear gradients) | fits (static) | `className="bg-mesh-aurora"` or `style={{ mesh: … }}` |
| Redacted placeholder (`.redacted(reason: .placeholder)`) | Text and images drawn as gray bars while data loads | MISSING | M: each text and image draws its bar | core: boxes and fills, nothing new | fits | `<Redacted isRedacted={isLoading}>…</Redacted>` (`redacted`) |
| Shimmer | A light band sweeping over placeholders or loading text | MISSING (design/components.md, section 20) | M | renderer only: a shimmer effect layer; the core lacks a gradient on text (design/gaps.md) | fits: tokens.md allows loops that show waiting; stops under reduced motion | `className="loop-shimmer"` |
| Shader effects (`.colorEffect`, `.distortionEffect`, `.layerEffect`) | Per-pixel effects written by the app | MISSING | L | renderer only: a fixed catalog of effect layers (glow, shimmer, grain, sparkles) | exception | not proposed |
| Custom text rendering (`textRenderer`, macOS 15) | Draws lines and glyphs with effects (text that appears line by line) | MISSING | L | none | exception | not proposed |
| Share previews (`SharePreview`) | The title, image and icon in the share sheet | MISSING | L, with the share service | none | fits | `<ShareButton item={url} title={page.title} />` |

### System views

| Piece | What it does | Ours | Build | Renderer | Rules | Written as (Rust twin) |
| --- | --- | --- | --- | --- | --- | --- |
| Charts (Swift Charts) | Bar, line, area, point, rule and sector marks, axes, legends, selection | MISSING | L: a charting package on a shape element | renderer only: vector paths | fits | `<Chart data={rows} mark="line" x="day" y="total" />` (`chart`) |
| Map (MapKit) | An interactive map with markers | MISSING | L: tiles, a map service | none | fits | `<Map region={r} markers={m} />` |
| Photos picker (PhotosUI) | Pick photos from the library | MISSING | L: a photo library service (the Photos app's) | none | fits | `<PhotosPicker onPick={add} />` |
| Video player (AVKit) | Playback with the system's controls | MISSING | L: decoding to a surface | core: the surface element (pictures from outside the tree) | fits | `<VideoPlayer source={url} />` (`video_player`) |
| Web view (WebKit's `WebView`, macOS 26) | A web page as a view | PART: a prototype (docs/web-view.md) on the surface element | L | core: the surface element | fits | `<WebView url={url} />` (`web_view`) |

### Counts

38 pieces: **HAVE 1** (view transitions, as classes), **PART 4** (matched geometry as a prop,
spring presets, materials, the web view as a prototype), **MISSING 33**; none is a library
component. The building block is reached by **the core today for 19**, by **the renderer alone
for 9** (the core would expose it first), and by **neither for 10**.

---

## Part 3: recommendation

Six groups, each to be said yes or no to. Sizes in agent-days at S = 1, M = 3; an L needs design
first and is counted as at least 5. A group's first app is the planned app that needs it first
(Files, Settings, a web browser, Mail and Calendar, Messages, Photos, Notes, a video player, a
password manager, an app store, and the Tasks app that exists).

| Group | Items | Size | First needed by |
| --- | --- | --- | --- |
| 1. Form controls a settings app needs | Form (columns and grouped), labeled content, sections in forms, group box, divider, disclosure group, stepper, number field (a formatted text field), label, help button, horizontal radio group, toggle button, icons in a select, slider labels and neutral value, the full alert (icon, three buttons, "Do not ask again") and the confirmation dialog, destructive button, the extra-large control size, the bordered text field | 18 S, 2 M: about 24 days | Settings |
| 2. Pickers for dates and colors | Date picker compact, field, stepper field, graphical; time picker; multiple dates; color picker with its panel; palette picker | 2 S, 5 M, 1 L: about 22 days | Mail and Calendar |
| 3. Navigation and presentation | Split view (two and three columns, a divider to drag, collapsing the sidebar), resizable panes, arrangement view, inspector, tab view (and grouped, sidebar-adaptable and the tabs picker), browser tabs, navigation history, sheet with its sizes and placement, popover arrow, settings window, toolbar placements, overflow, labels and customization, menu with a primary action, compact-menu control group, the commands service and keyboard shortcuts | 10 S, 11 M, 2 L: about 53 days | Files, then the web browser (tabs) |
| 4. Data display, lists and search | Progress bars and spinners (four), level gauges (two), empty state, standalone badge, list sections, bordered list, app-drawn rows, reordering, table completion (custom and editable cells, columns resized, reordered, hidden), hierarchical table and outline, item grid, static grid, image and async image, layered icons, shapes, selectable and styled text, combo box, token field, search suggestions, scopes and tokens, find and replace, context menu for a selection, scroll position, view that fits, accessory bar buttons, rename in place | 16 S, 18 M, 1 L: about 75 days | Files (table, outline, grid, rename), Mail (token field, sections) |
| 5. Lively pieces | **Animated number** first; then the cross-fade, symbol effects (bounce, pulse, rotate, appear, replace, draw on and off), circular gauge, timer progress and live timer text, timeline view, matched geometry in the segmented control and sidebar, spring presets aligned with SwiftUI's, placeholders and shimmer, swipe actions, pull to refresh, scroll transitions and snapping, phase and keyframe animation, mesh gradient | 8 S, 16 M: about 56 days | The animated number: a video player's time, the Tasks app's counts, a password manager's one-time code countdown |
| 6. System views and services, later | Charts, map, photos picker, video player, web view, share and its previews, paste button, open and save panels, document apps, drag and drop between apps, rich text editing, canvas drawing, Liquid Glass, haptic feedback, menu bar extras, shaders, custom text rendering, interpolated text, variable-color symbols, materials behind the window | 19 L, 1 M (materials behind the window): 98 days and more, each needing design | Photos, the video player, the web browser, Notes |

Every row of Parts 1 and 2 that is PART or MISSING is in exactly one group. Groups 1 to 4 hold
86 of Part 1's 96; the circular gauge is in group 5 and the other 9 (all L) in group 6. Group 5
holds 24 of Part 2's pieces; group 6 the other 13 that need building (the glass buttons of Part 1
and Liquid Glass of Part 2 are one item there, as are share and its previews).

### The animated number, in full

> **Built** (T283) as `AnimatedNumber` (`packages/components/src/animatedNumber.tsx`; its props
> and how it is built are in `packages/components/README.md`). What changed from this proposal:
> the format is a typed object (a number, a currency, a clock) rather than a function, so the
> component knows which characters are digits; digits are not wrapped in cells, the row clips to
> its line and each digit is keyed by its place and its digit; the direction of a leaving digit
> comes from the row (`exit-children-roll-*`, the core's answer to the question at the end of
> "What the core needs first"); tabular figures are a prop, off by default; the spring is
> `spring-settle`. The text below is the proposal as it was.

`NumberText` shows a number whose changed digits roll, the rest staying still: a countdown, a
count of items, a price, a one-time code's seconds.

**Props.**

```tsx
interface NumberTextProps {
  /** The number shown. */
  readonly value: number;
  /** Turns the value into text: digits and any separators (`12:05`, `1,204`, `-3.5`). */
  readonly format: (value: number) => string;
  /** Which way changed digits roll: by comparing the new value to the old (`byValue`), or
   *  always `up` or `down` (a countdown rolls down, as SwiftUI's `countsDown`). */
  readonly direction: "byValue" | "up" | "down";
  /** Announced by assistive technology after each change, as a status (off: a countdown would
   *  speak every second). */
  readonly isLive?: boolean;
}
```

**Layout.** The formatted text is split into characters. Each character sits in a cell of its
own, in a row; the row has `tabular-nums`, so every digit has the same advance and a cell's width
never changes when its digit does. Cells are keyed by their place counted from the end (the units
digit is always `p0`), so a number that grows a digit adds a cell at the front and keeps the
others where they are. Separators (a colon, a comma, a sign) are cells too and never roll. Each
cell clips what it holds to its own box, so a rolling digit is seen only through its cell, as on
an odometer.

**The transition per digit.** Inside its cell a digit is keyed by its character. When the
character changes, the old element leaves and a new one enters, in the same commit:

- the leaving digit moves out of the cell by its height (upward when rolling up), fading out over
  the first part of the move and blurring a little;
- the entering digit comes in from the other side and stays hidden until about half way, so the
  two never read on top of each other (the renderer's roll transition does exactly this);
- both on one spring, `spring-snappy` proposed, which retargets from where the digits are if the
  value changes again mid-roll;
- a digit whose character did not change has the same key and the same element: it does not move
  or redraw.

```tsx
//
// Props.
//

interface NumberTextProps { … }

//
// Style.
//

const Layout = tiwi(Row)`
  tabular-nums
`;

const Cell = tiwi.view`
  relative
  overflow-hidden
`;

const Digit = tiwi.text`
  spring-snappy

  ${{
    roll: {
      up: `enter-roll-up exit-roll-up`,
      down: `enter-roll-down exit-roll-down`,
    },
  }}
`;

//
// Component.
//

export const NumberText: FC<NumberTextProps> = props => {
  const { value, format, direction, isLive } = props;
  const text = format(value);
  const roll = useRollDirection(value, direction);

  return (
    <Layout role={isLive ? "status" : undefined} aria-label={text}>
      {[...text].map((character, index) => (
        <Cell key={`p${text.length - 1 - index}`} role="none">
          <Digit key={character} $roll={roll}>{character}</Digit>
        </Cell>
      ))}
    </Layout>
  );
};
```

The text's size, weight and color come from the text around it, as for any text. Rust twin:
`number_text`, with `NumberTextProps`. A countdown is the app's one-second timer setting
`value`; the component does the rest.

**What the core needs first** (all small): the roll transition exposed as `enter-roll-up`,
`exit-roll-up`, `enter-roll-down` and `exit-roll-down` (the renderer has it; the core's list of
entrances has the fade, the scale, four slides, the push and the blur); and the direction of the
leaving digit set by the commit that removes it. React removes an element with the props of its
last render, which carried the previous change's direction; so either the core lets an exit take
the direction its parent cell carries now, or the component keeps the old digit for one more
commit with the new direction. To decide when it is built.

**Reduced motion.** Changed digits swap at once, in the frame of the change, with no roll, fade or
blur: the baseline the owner set (frame-perfect, D62). SwiftUI's own behavior under reduced
motion is not documented for this transition.

**What it costs per change.** One render of one small component; nothing for digits that stay.
For each changed digit, two text elements live for the spring's length (about 0.3 s), moved,
faded and blurred on the drawing thread, with no work from the app per frame. A clock ticking
each second changes one digit most seconds, two to four at a minute or an hour. The blur is a
small two-pass blur on a glyph-sized layer while it moves; it can be left out if it shows in the
frame times. Accessibility reads the whole text, not the cells.

**Rules.** The roll is motion that explains a change the user must notice, which the rules allow
only once the owner lists it; it is not an entrance of new content. Answering yes to group 5 is
taken as that listing for the animated number.

---

## The question for the owner

Ready for the inbox:

> Which of these groups of controls should we build, and in what order? Each group is listed with
> its items and size in kit/docs/proposals/controls-inventory.md (Part 3). Choose any number.

Options:

1. Form controls a settings app needs (about 24 days; Settings first)
2. Pickers for dates and colors (about 22 days; Mail and Calendar first)
3. Navigation and presentation: split views, inspector, tabs, sheets, commands (about 53 days; Files and the web browser first)
4. Data display, lists and search: progress, empty states, table and outline completion, grids, images, token field, search suggestions (about 75 days; Files and Mail first)
5. Lively pieces, the animated number first: symbol effects, gauges, timers, matched geometry, shimmer, swipe actions (about 56 days; allows these motions under the no-entrance-animation rule)
6. System views and services, later: charts, map, photos picker, video player, web view, share, file panels (98 days and more; each needs design)
7. All of the standard ones first (groups 1 to 4, about 174 days), the lively and system pieces after
8. None for now

---

## What was not verified

- **Numeric text's look.** Apple documents its purpose and its need for an animation; the
  per-digit roll, the blur, the direction and the unchanged digits are as it is commonly
  observed and described, not measured here. Its exact distance, blur radius and timing would be
  measured on the macOS test machine before building, as the switch and the menus were.
- **The renderer's pieces** (the roll and draw transitions, keyframes, phase cycling, staggers,
  radial and mesh gradients, effect layers) were read in a local copy of our fork's `patched`
  branch, not checked commit for commit against the pin in `kit/Cargo.toml`, and none was run.
- **Sizes** are estimates from reading the code, not from building anything.
- **macOS 27 additions** (the tabs picker style, the bordered text field, the arrangement view,
  reorderable lists, presentation placement) are from the documentation's platform entries; their
  look was not seen.
