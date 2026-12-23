# The emoji picker (a study and a proposal)

Task T616, its design stage.

The owner, 2026-12-22: "Now that we have our emoji font, we can also start building an emoji
picker."

The owner, the same day: "The goal will be for it to work in all text fields. From our apps of
course, but also 3rd party apps."

Status: design only. Nothing in the library, the shell or the compositor changes with this note.
The prototype is in the canvas, under Prototypes/Emoji picker
(`kit/apps/prototypes/emoji-picker/`), over made-up data.

The emoji font is not chosen yet (T131). Nothing here depends on which font wins: the picker
draws text, and the font draws the emoji.

## Short answers

- **What it is.** One picker for the whole system: a shell surface of ours, opened at the caret
  of whatever text field has the keyboard. It is not a control inside each app.
- **How it opens.** Control-Command-Space (on our keyboards Ctrl+Super+Space), as on the Mac,
  and an Edit menu item, Emoji & Symbols. The compositor owns the key.
- **What it looks like.** A panel of 337 by 429 points under the caret's line: search at the
  top, a grid of 8 emoji a row, the selected emoji's name at the foot, the categories at the
  very bottom.
- **Search.** The search field has the keyboard as soon as the panel opens. Each keystroke
  searches names and keywords, in the person's languages, in under half a millisecond at the
  full set (measured: section 3.2).
- **Keys.** Arrows move the selection, Return inserts, Escape clears the search and then closes.
  Option-Return opens the selected emoji's skin tones.
- **After an insert.** The panel closes and the field has the keyboard again, as the owner settled
  (section 6).
- **Recents.** "Frequently Used" comes first, ranked by how often and how lately each emoji was
  used, and kept in the picker's database (D501).
- **To other toolkits' apps.** Our compositor learns the text-input protocol. The picker hands
  the chosen emoji to the compositor, which commits it into the focused field. That is new
  surface toward clients, so it needs a security design and two outside reviews before any of it
  is built (section 4).
- **The data.** Names and keywords in every language come from a data set the owner chooses
  (section 5). The prototype uses none.

## 1. How other systems do it

Each claim is marked:

- **[doc]**: read in the maker's public documentation for this note.
- **[recollection]**: my memory of the behaviour, not re-read. Treat it as a lead to check, not
  as a fact.

Nothing was copied from any system: no code, data, layout measurements or artwork.

### 1.1 macOS: the Character Viewer, compact form

- **Opening.** Edit > Emoji & Symbols in an app's menu bar; Control-Command-Space; and, on
  keyboards that have it, Fn or the Globe key (Fn-E on recent systems). [doc]
- **Where it appears.** In its compact form, a small panel near the insertion point. A button
  expands it into the full Character Viewer window. [doc] The panel opens just under the line
  being typed and flips above when there is no room below. [recollection]
- **Focus.** The compact panel's search field takes typing at once. The app's window stays key:
  its title bar does not dim. [recollection]
- **Search.** You type "a word or phrase", or a code point. [doc] Results replace the grid as
  you type, in one list without section headers. [recollection]
- **Empty search.** The categories in order, with frequently used emoji first. [doc for the
  frequently-used section; recollection for the order]
- **Categories.** Buttons along the bottom of the compact panel; pressing one scrolls the grid
  to it. [doc]
- **Skin tones.** Click and hold an emoji to choose a variant. [doc] The chosen tone is
  remembered for that emoji and shown in the grid afterwards. [recollection]
- **Recents.** A Frequently Used section, with a command to clear it, and favourites in the
  expanded viewer. [doc]
- **Keys.** The arrows move a selection in the grid while the search field keeps typing; Return
  inserts the selection; Escape closes. [recollection]
- **After an insert.** A click inserts, and the compact panel closes. In the expanded viewer it
  takes a double-click, and the window stays open. [doc for the double-click; recollection for
  the compact panel closing]
- **Inline suggestions.** Recent systems offer emoji for a typed word, in the text suggestions.
  [doc]
- **Size.** The viewer offers Small, Medium and Large. [doc]
- **No text field.** The shortcut does nothing, or opens the full viewer. [recollection]

### 1.2 Windows 11: the emoji panel

- **Opening.** Windows key + period, or Windows key + semicolon: "Open emoji panel." [doc]
  During text entry, "press Windows key + . (period). The emoji keyboard appears." [doc]
- **Search.** "Keep typing to search through the available emojis." [doc] So typing goes to the
  panel and not to the app, though the pages do not say where focus sits.
- **Tabs.** Emoji by default; also Symbols, GIFs and Kaomoji. [doc]
- **Where it appears.** Near the caret, flipping above or below to fit. [recollection]
- **Skin tones.** One tone chosen in the panel applies to every emoji that has tones.
  [recollection]
- **Recents.** A most-recently-used row. [recollection]
- **Keys.** Arrows move, Return inserts, Escape closes; Tab moves between the panel's parts.
  [recollection]
- **After an insert.** The panel stays open until Escape or a click outside. [recollection]
- **How it inserts.** Through the system's text services, as an input method would.
  [recollection, unverified in any page read]
- **No text field.** The panel is for "text entry"; without a field nothing is shown.
  [doc says "during text entry"; the rest is recollection]

The pages read do not describe focus, the keys inside the panel, the insertion or the case with
no field.

### 1.3 GNOME: GTK's emoji chooser

- **Opening.** Control-period or Control-semicolon in a GTK text field. The field's
  `insert-emoji` signal opens it, and its context menu has an Insert Emoji item. [doc] GNOME's
  help names Control-semicolon. [doc]
- **Where it appears.** A popover from the field, pointing at the caret. [doc for a popover]
- **Search.** A search entry at the top, which takes typing. Return picks the first result. [doc]
- **Categories.** Sections with buttons; Control-N and Control-P move between sections. [doc]
- **Skin tones.** Press and hold, or a right-click, opens the variants. [recollection]
- **Recents.** A recent section first. [recollection]
- **Fields.** A field can show an emoji icon that opens the chooser (`show-emoji-icon`). [doc]
- **Reach.** It is part of each GTK app, not of the system: apps of other toolkits do not get
  it. GNOME's release notes read for this note mention no system-wide picker. [doc]
- **Input-method route.** An input-method framework common on GNOME has its own emoji entry
  (Control-Shift-E), reaching any app that uses it. Some setups bind Super-period to it.
  [recollection]

### 1.4 iPhone: the emoji keyboard

- **Opening.** The emoji key on the keyboard (a globe or a face) swaps the keyboard for an emoji
  keyboard. [doc]
- **Where it appears.** In place of the keyboard, at the screen's foot; the text field keeps its
  caret. [doc]
- **Search.** A search field above the emoji keyboard. [recollection]
- **Categories.** Icons along the bottom. [recollection]
- **Skin tones.** Touch and hold an emoji, then drag to a variant. [doc]
- **Recents.** A Frequently Used page first. [recollection]
- **Suggestions.** Emoji are offered above the keyboard for a typed word. [doc]
- **After an insert.** The emoji keyboard stays until you switch back. [recollection]

### 1.5 What they share, and where they differ

Shared:

- A key chord and a menu item open it.
- It appears at the caret.
- Typing searches at once.
- Categories sit along an edge.
- Recent emoji come first.
- A held press opens the skin tones.

Where they differ, which is where our choices are:

- **After an insert.** It closes on the Mac's compact panel; it stays open on Windows and the
  phone.
- **The skin tone.** One tone for every emoji (Windows), or a tone remembered for each
  (the Mac).
- **Reach.** A system piece (the Mac, Windows, the phone), or a control inside one toolkit
  (GTK).

## 2. The proposal

The prototype shows each choice. Its entries' titles are in section 7.

### 2.1 Layout and size

- **A panel of 337 by 429 points**, with rounded corners and the menu's shadow, in the menu's
  material. It is a transient panel, like a menu, not a window: it has no title bar.
- **From the top:** the search field; the grid; a foot line with the selected emoji, its name
  and a default-tone button; the category bar.
- **The grid: 8 emoji a row in 40-point cells**, the emoji drawn at 28 points. Settled by the
  owner, 2026-12-23, from a comparison of 8, 9 and 10: "Density: 8 a row, 40 pt."
- **One size of box for the emoji.** The owner, 2026-12-23: "There's a scale of controls problem. At
  least the emojis and their boxes and the categories should be the same size I think." So every
  emoji of the panel is in a cell of the grid, 40 points with 28-point content, under the grid's
  columns: the grid's, the selected emoji at the foot, the default-tone button and the six tones.
  - The category buttons were tried at that size too, and went back (section 2.3).
- **The search field is a little smaller**, 32 points high, and its sides are those of the grid's
  outer cells. The owner, the same day: "The input can remain a little smaller, but I'd like to
  try with its sides aligned with the selected emoji bounding boxes."
- **The foot line names the selection.** This is how a person learns what an emoji is called,
  and the word to search for next time. A screen reader gets the same name from the cell.
- **Section headers** ("Frequently Used", "Smileys and Feelings") in the grid's own scroll, not
  fixed, each as high as a row of emoji. Search results have no header.
  - Why as high: a template list counts the rows it has not built yet at one height. With lower
    headers, a pressed category landed 12 points off for each header above it.
- **Emoji are drawn fully opaque.** An emoji takes its text's opacity, which is 90% in the
  system's text color; the picker gives it a solid color.
- **The grid fades toward its top only**, as it scrolls (the library's `scroll-fade`); at the
  bottom its rows are cut by the foot's line. The owner, 2026-12-23: "Should scrollfade the
  list.", then: "Let's have the scrollfade only at the top." A selection moved by the arrows stops
  clear of the fade.

### 2.2 Search

The owner's standing wish, elsewhere: "great, fast search".

- **Focus.** The search field has the keyboard as soon as the panel opens. Typing searches
  without a click, as on every system studied.
- **What it matches.** Each emoji's name and keywords, in the person's language, and in English
  as well where the person's language is not English. An emoji's own character also matches,
  so that pasting one finds it.
- **How words match.** Folded: case, accents and punctuation are ignored ("jack o" finds the
  jack-o'-lantern). Every typed word must match the start of a word of the name or a keyword;
  a word of 3 or more letters may also match inside a name ("ball" finds basketball).
  - Scripts written without spaces (Chinese, Japanese, Thai and others) match anywhere in the
    name: there are no word starts to rely on.
- **Ranking.** Best first:
  1. the name is the query;
  2. the name starts with it;
  3. a whole word of the name;
  4. the start of a word of the name;
  5. a whole keyword, then the start of one;
  6. inside a name.
  - What the person uses often is lifted, by a little more than a name's start is worth, but
    never past a whole word of the name. So "heart" gives the red heart they use before the heart
    hands they never did. A keyword match never jumps ahead of a name.
  - Among equals, the catalog's order.
- **Speed.** Measured at 3,813 emoji (every emoji the platform's Unicode tables list, the tones
  as emoji of their own, with made-up names): median 0.24 ms per keystroke, search and grid
  together, 95th percentile 0.46 ms. The index is built in under 4 ms when the panel first
  opens. No work is left to a later frame.
- **Empty search.** Frequently Used, then every category in order.
- **Nothing found.** "No Emoji Found" in the grid, and "Try another word" at the foot.
- **Codes.** A search such as "U+1F44D" finds that code point. Left out of the prototype; cheap
  to add.

### 2.3 Categories

- **Nine categories plus Frequently Used:** Smileys and Feelings; People and Gestures; Animals
  and Nature; Food and Drink; Activities; Travel and Places; Objects; Symbols; Flags. The names
  are ours; the grouping will follow the chosen data set.
- **A bar of ten icon buttons**, one per category, with their names as labels: icons of 16 points in
  28-point buttons, the first and the last centered under the grid's outer columns.
  - The first version had 12 in 20: "Category icons are too small." The third had the emoji's
    40-point boxes, and eight buttons, since ten did not fit. The owner, 2026-12-23: "Ok I was
    wrong about the category sizes. Revert to a smaller size."
- **Pressing one** clears the search and scrolls the grid so that its header is at the top, just
  under the fade. The button marked is the selected emoji's category. Following the category in
  view as the grid scrolls is not in the prototype: when it was written, the list did not report
  its scroll. It does now (section 8).
- **Where the bar sits** is an owner question. A compare entry shows the foot, as on the Mac and
  the phone, or under the search. I propose the foot: it keeps the search next to the grid it
  filters, and it is where the Mac puts it.

### 2.4 Skin tones

Two mechanisms, together. The three ways were compared: each alone, and both. The owner, 2026-12-23,
on the picker, which has both: "Skin tone choice looks good."

- **A default tone** for every emoji that has tones, set from the button at the panel's foot.
- **A tone for each emoji**, chosen from its variants: Option-Return on the selection, or a
  press with Option. The choice is remembered for that emoji.
- **Together:** the default applies until a person picks a tone for one emoji, and
  that choice then wins for that emoji.
  - This covers the person who wants one tone everywhere, and the person whose family, for
    example, have different tones.
- **What is drawn.** The grid draws each emoji in the tone it will insert, so what you see is
  what you get.
- **Left out of a first version:**
  - press and hold to open the variants: a template list has no held press today;
  - a tone for each person of an emoji with two people: the variants row offers one tone for
    both. The full form needs a choice for each person, which is a later round.

### 2.5 Recents ("Frequently Used")

- **Two rows of the grid**, the 16 emoji most used, by frecency: how often, with each use
  counting half as much after 14 days.
- **Each keeps its place.** The owner, 2026-12-23: "The order of frequently used should not change
  as we select emojis."
  - While the picker is open, an insert moves nothing.
  - At the next opening, an emoji still among the 16 is where it was. One that came in takes the
    place of one that fell out. So the order is not a ranking, and the hand can learn it.
- **Kept in the picker's own database** (D501), so the panel comes back as the person left it.
  Four tables: uses (each emoji's count and last use), places (where each frequently used one
  is), tones (the tone chosen for each emoji) and settings (the default tone).
- **One list for the person,** whatever app they insert into. The picker is the system's; an app
  never reads it.
- **A command to clear it**, in the picker's settings. Left out of the prototype.

### 2.6 The keyboard, from the first key to the insert

| Key | What it does |
| --- | --- |
| Control-Command-Space | Opens the picker at the caret, the search field focused. Pressed again, it closes. |
| Typing | Searches. The first result is selected. |
| Arrows | Move the selection. Left and right follow the reading order, swapped in a right-to-left language; up and down keep the column. |
| Page Up, Page Down | Move a page of rows. |
| Home, End | Stay in the search field (they move its caret). |
| Return | Inserts the selection, then closes (section 6). |
| Option-Return | Opens the selection's skin tones; Left and Right choose; Return inserts. |
| Escape | Clears the search if there is one; otherwise closes, inserting nothing. |
| Tab | Moves to the category bar, then the foot's button, then back to the search. |

The pointer:

- A click inserts.
- A click outside closes the panel, inserting nothing, and the click goes on to where it landed.

The focus goes back to the field when the panel closes, whichever way it closed.

### 2.7 Where it opens

- **Under the caret's line,** its leading edge at the caret, 6 points below the line.
- **Above the line** when the screen has no room below.
- **Slid along** the screen's edge when it would cross a side; never covering the caret's line.
- **The screen, not the window.** The edges are the screen's: the picker is a shell surface and
  may extend past the app's window. The canvas shows this with an overlay, which can only flip
  and slide inside its own window.
- **No caret known.** When the field gives no caret rectangle, the picker opens under the
  focused window's top centre.
- **No text field focused.** The key does nothing: no picker opens and nothing is copied. A
  later version could open it to copy an emoji (an owner question, section 6).

### 2.8 How it closes

- after an insert (section 6);
- Escape, with an empty search;
- a click outside;
- the key pressed again;
- the focus moving to another window or field: the picker never inserts into a field other than
  the one it opened for.

### 2.9 Motion

- **Opening:** a short fade with a slight scale from the caret, as a menu opens.
- **Closing:** a short fade.
- **With reduced motion:** neither. The panel appears and disappears at once.
- **Scrolling** to a category is immediate with reduced motion, and a short glide otherwise (the
  prototype jumps).
- **The foot:** a new selection shows at once. A cross-fade with a blur was tried at the owner's
  request; the owner, 2026-12-23: "The crossfadeblur is distracting. Let's go back to instant."

### 2.10 Accessibility

- **The panel** is a dialog named "Emoji".
- **The search field** is named "Search Emoji".
- **The grid** is a grid named after its content ("Emoji" or "Search Results"). Each cell is a
  grid cell named after its emoji ("Thumbs up"), and the selected one is marked selected.
- **The selection** moves as the arrows move it, and a screen reader follows it while the search
  field keeps the keyboard.
- **Each category button** is named after its category and marked checked when the selected
  emoji is in it.
- **The tones row** is a radio group named "Tone", each choice named after its tone ("Medium",
  "Dark").
- **Contrast.** No colour carries meaning alone: the selected cell is a filled square behind the
  emoji.
- **Size.** The picker follows the system's text size: a larger text size gives larger cells
  and fewer columns at the same panel width.

### 2.11 Right-to-left and localization

- **Right-to-left.** In a right-to-left language the panel is mirrored: the grid fills from the
  right, Left and Right follow the reading order, and the panel's leading edge is at the caret.
  The emoji themselves are not mirrored.
- **Localization from the start.** Every word of the panel is localized (`<Tr>`, `` t`…` ``,
  `select`).
- **Names and keywords** come from the data set in every language it covers, with English as
  well, since many people search in English whatever their language.

### 2.12 The grid's list, and what the library lacks

**The list.** The grid is a template list (`TemplateList`; `kit/docs/lists.md` sets out the two
kinds).

- Neither kind draws a grid, so each row of the grid is one record of the list, carrying its
  cells (8), and a header is a record of its own.
- Why a template list:
  - it scrolls on its own thread whatever the app's JavaScript is doing;
  - a new search replaces its records at once;
  - only the rows near the view are built, from one template, while drawing: 12 to 18 of the 486
    rows at the full count, read in the running canvas. The other emoji are plain data (a
    character and a name).
- What it costs: a row cannot hold a component of its own, so a cell's look comes from fields of
  its record.

**What the library lacks**, found while building the prototype. Section 8 states each with its
smallest example; each becomes a task of area `kit` when the design is right.

### 2.13 What a first version leaves out

- symbols other than emoji (arrows, mathematical signs, other scripts): the Mac's expanded
  Character Viewer;
- GIFs, stickers, kaomoji;
- favourites beyond Frequently Used;
- emoji suggestions for a typed word, in the text field;
- a tone for each person of an emoji with two people;
- press and hold, until the list has a held press;
- the emoji's code point and the search for it;
- a picker with no text field, to copy an emoji.

## 3. The prototype

### 3.1 What it shows

- **Data.** About 370 emoji, each with a name and keywords written by hand for this prototype,
  in English, and a database of past uses.
- **The full count.** An entry runs over every emoji the platform's Unicode tables list (3,813),
  with names made up by a generator, and measures its own search.
- **Insert.** In the message field entries, the picker inserts and the field gets the keyboard
  back.

### 3.2 Measured

- **Where.** In Node on the owner's Mac (`apps/prototypes/test/emojiSearchBench.mjs`), over 3,813
  emoji, 3,984 keystrokes.
- **Search and the grid's rows together, per keystroke:** median 0.24 ms, 95th percentile
  0.46 ms, worst 2.7 ms.
- **First open:** the index in 3.7 ms, every row of the full grid in 2.0 ms.
- These were measured with 9 emoji a row. At 8 a row (486 rows) the figures on a quiet machine are
  still to be taken. On a busy one, six pairs of runs taking turns to go first showed no steady
  difference: 8 a row was faster in three and slower in three, all medians between 0.6 and 1.1 ms.
- The full count's entry repeats the measure inside the canvas and prints it under the panel.

- **To measure when the real picker is built: its opening,** to the first frame with the page's emoji
  drawn, against a bound of its own. With the emoji font's sharper filter (T131) the first page's
  66 emoji come to about 42 ms, by arithmetic. If the opening misses its frame, drawing the page's
  emoji ahead of it is the first thing to try.

### 3.3 The emoji drawn, and pictures

- **Live,** the canvas draws the emoji with the font the platform falls back to: on a Mac the
  system's own, on Linux whatever emoji font the machine has, if any (often none, and the cells
  are then empty boxes).
- **In a picture** (`kit-canvas snapshot`, which the checks run over every prototype) and on a CI
  runner, each emoji is a stand-in instead: the first letter of its name in a circle, with its
  tone's number. So no maker's emoji artwork can enter a reference picture, a check's picture or
  a commit.
  - The prototypes are pictured by the checks for comparison only; nothing of theirs is stored as
    a reference.
  - The first-frame check renders the prototypes live and uploads a frame that fails with the
    logs. The stand-ins also cover it, through the runner's CI variable (not yet seen on a
    runner).
- **Our own emoji font.** The picker was compared with the Mac's emoji and with Noto 3D, the
  candidate for the system's font (T131), side by side, on the branch only.
  - Noto's artwork, as its maker publishes it, is larger than the Mac's in any text: at 28 points a
    standard face is 31 points wide where the Mac's is 25.75. The owner, 2026-12-23: "Let's have
    the standard faces be the same size as Apple's emojis as reference."
  - It is corrected in the font's own build (T131), so that every app gets it. A standard face is
    then 26 by 25 points against the Mac's 26 by 26; hearts and signs are slightly smaller than the
    Mac's.
- **With real glyphs.** `KIT_EMOJI_GLYPHS=font` draws the real emoji in a picture of one's own,
  kept under the gitignored build folder.

## 4. The system shape (a proposal, for the coordinator)

This section is a proposal only. It names what would be new between the compositor and its
clients, which needs a security design and the two outside reviews before anything is built
(`agents/outside-reviews.md`).

### 4.1 What exists today

- **The compositor** (`desktop/compositor/`, on Smithay) has no text-input, input-method or
  virtual-keyboard protocol, and no XWayland. Shell pieces are layer surfaces, offered only to
  the processes the compositor itself starts from `shell.d` files.
  - Its private protocols are for painting, window shapes and materials.
  - Its shell feed is a one-way line of JSON toward the shell pieces: focus, Caps Lock, and the
    system keys for the piece that asks for them (T555).
- **System keys** are decided in the compositor's key handling: today the media, volume and
  brightness keys and the console switches. Control-Super-Space and Super-period are free.
- **Our renderer** (Rune) already speaks text-input-v3 on Wayland as a client, and the
  platform's text input client on macOS. So our apps can take committed text from a
  compositor today: a test client, `kit/tests/tools/vinput`, drives it.
- **Related.** D147 (system-wide text input, a decided goal), Q146 (to be designed with
  dictation, D146) and T332 (text-input toward apps, an input method toward an engine, its
  candidate window as a shell surface) are the same machinery. The picker should be built as
  its first user, not beside it.

### 4.2 Proposed shape

- **The key.** The compositor owns Control-Super-Space: a system key, so no app can take it.
  The compositor sends it to the shell piece that hosts the picker, on the existing feed (T555).
  - The Edit menu's Emoji & Symbols item, in our apps, sends the same request to the
    compositor.
  - Not Super-period, which people coming from Windows know: on our desktop it is Command-period,
    which means Cancel on a Mac. The owner is asked (section 6).
- **Who draws it.** A shell piece of ours: a kit app started by the compositor, as the menu
  bar is. It draws the panel as a layer surface and keeps its own database (recents, tones).
- **Where the caret is.** The focused app tells the compositor through text-input-v3: its
  field's caret rectangle, in the app's surface coordinates, at each commit.
  - The compositor turns that rectangle into screen coordinates, clamps it to the app's own
    surface, and hands only that rectangle to the picker.
  - With no text-input from the app, see 4.4.
- **Who has the keyboard.** The app keeps the keyboard focus, and its window stays key, as on
  the Mac. While the picker is open the compositor routes keys to the picker instead (a
  keyboard grab, as an input method's), and gives them back when it closes.
- **How the emoji reaches the field.**
  - The picker sends its choice to the compositor on a private protocol of ours, offered only
    to the one shell piece.
  - The compositor commits it into the field that was focused when the picker opened: a
    `commit_string` then `done` on that app's text-input.
  - (a) **Our apps** take it through Rune's text-input-v3, already built.
  - (b) **Other toolkits:**
    - GTK 4 and Qt 6 speak text-input-v3 on Wayland and would take it the same way.
    - GTK 3 speaks it on recent releases. [recollection]
    - Chromium-based apps speak it when started with their Wayland text-input switch, and on
      recent releases by default. [recollection]
    - Apps under XWayland need XWayland first (D118), then an X input method bridge. No such
      bridge is designed.
- **Two protocols the picker does not use.** It does not use input-method-v2 or the virtual
  keyboard.
  - input-method-v2 lets one client read and write every field's text. That is more power than
    the picker needs, and the seat would have only one input method, which T332's engine also
    wants.
  - The virtual keyboard can type anything anywhere.
  - A private, narrow protocol keeps the power with the compositor: it alone decides which
    field receives what. If T332's design later puts an input-method-v2 client in the shell, the
    picker can become its user without changing its look.

### 4.3 What is new that a client could learn or receive

- **An app with text-input** receives text it did not type, from the compositor, into the field
  that has its focus. This is the ordinary input-method path. What is new is that our compositor
  sends it at all.
- **An app** tells the compositor its caret rectangle, its content type and, if it wants, its
  surrounding text. The compositor would keep the surrounding text to itself, and send the
  picker only the rectangle.
- **The picker** (a shell piece) receives caret rectangles of the focused app, and the right to
  ask for an insert into it.
- **An app learns that a picker is open** only indirectly: its keys stop coming while the grab
  holds. A key grab by an input method looks the same, so the picker is not singled out.

### 4.4 Fallbacks where a toolkit speaks no text-input

- **None silent.** The key opens the picker, which shows "This app can't receive emoji" and
  offers to copy the chosen emoji to the clipboard, with a notice. Nothing is typed into the app
  behind the person's back.
- **Not proposed:** synthesizing key presses through a changed keymap, or an X test extension
  under XWayland. Either types into whatever has the focus, not into a field. That is the power
  a virtual keyboard has, and the threat questions below exist to avoid it.
- **XWayland, later.** An X input method bridge inside our XWayland setup, when XWayland
  exists.

### 4.5 Threat questions, for the security design

1. **Who may insert into whose field?**
   - Only the compositor, on behalf of the one shell piece it started.
   - Only into the field focused when the picker opened, and only while that field still has the
     focus. If focus moves, the picker closes and nothing is inserted.
   - Can a client that is not the picker reach the private protocol? It must not: offered to the
     shell piece's process only, as layer-shell is today.
2. **What may be inserted?**
   - Only one emoji: a sequence the platform's Unicode tables list as an emoji, at most a few
     dozen bytes, checked by the compositor and not by the picker.
   - Never a newline, a control character or a stretch of text. So a picker that was taken over
     cannot type commands into a terminal.
3. **Fields that must refuse.** A field that says it holds a password, a PIN or sensitive data
   (its content type) receives no insert, and the picker does not open for it.
4. **What may the picker learn?**
   - The caret's rectangle, clamped to the app's surface, and nothing of the field's text,
     content or app identity beyond what the picker needs to draw. The surrounding text stays
     in the compositor.
   - Can a rectangle reveal anything (where a person types in a document)? It is shown on
     screen anyway.
5. **Can a client learn that the picker is open?**
   - Only that its keys paused, as with any input method's grab.
   - Do the timing and the caret rectangle requests give more? To be answered.
6. **Can a client inject through the picker?**
   - Its database is the picker's own and read by no app.
   - An app's name for its field, if it sends one, is never shown as the picker's text.
   - Can an app send a caret rectangle that places the picker over another app's window, to make
     a person click into it? The clamp to the app's own surface answers this. To be confirmed.
7. **Keys.** While the grab holds, no keystroke reaches the app. If the picker hangs, the grab
   must end on a timeout and on Escape handled by the compositor itself.
8. **Recents are private.** They are the person's history of what they wrote: kept in the
   picker's own database only, never in an app's, cleared with a command.

## 5. The data (a proposal; adding any data set is the owner's decision)

Search needs each emoji's name and keywords in every language, and the grouping and order of the
grid. The prototype uses none of the sets below. None is added to the repository with this
note.

The licenses are quoted as their files state them. Whether any of them suits us is not judged
here.

| Data set | Publisher | License, as stated | Size | Changes | Languages |
| --- | --- | --- | --- | --- | --- |
| Emoji test file (`emoji-test.txt`): every emoji, its group, subgroup and order | Unicode, Inc. | "UNICODE LICENSE V3": "Permission is hereby granted, free of charge, to any person obtaining a copy…" | 656 KB (release 18.0) | With each emoji release, about once a year | English names only |
| CLDR annotations: a short name and keywords for each emoji, in each language | Unicode, Inc. (CLDR) | "UNICODE LICENSE V3", SPDX `Unicode-3.0`: "Permission is hereby granted, free of charge, to any person obtaining a copy…" | Not stated; one file a language (in XML, or JSON as `cldr-annotations-full` and `cldr-annotations-derived-full`) | Releases 48 (2025-10), 48.1, 48.2, 49 (2026-10): about yearly, with fixes between | Many languages; the count is not stated on the pages read |
| Emojibase: datasets built from the two above | An independent maintainer | "MIT License": "Permission is hereby granted, free of charge, to any person obtaining a copy…" | Not stated | Follows each emoji release (v18.0.0) | "27 supported languages and growing" |
| gemoji: names, aliases, tags | GitHub, Inc. | "MIT License" (stated on its repository) | Not stated | Not stated | English |
| emoji-data, by an independent maintainer: names, short names, sheets of images | An independent maintainer | "MIT License" for the data; its images carry other licenses | Repository about 10 GB, mostly images | Release 17.0 the latest read | English |
| OpenMoji's data | OpenMoji | "CC BY-SA 4.0", which covers its data folder too | Not stated | Not stated | English, some German |

Notes:

- The first two are where the others come from: Emojibase says its datasets are "built directly
  from the emoji data source files" and localized from CLDR.
- CLDR asks its translators to keep keywords "below 5" an emoji, so its keywords are short.
- CLDR keeps a separate notice on its specification document: "permission must be obtained from
  Unicode, Inc. prior to any…". That is the specification's text, not the data. The data's terms
  are the license above.
- A set's names for the tones, genders and families are built from parts (CLDR's "Component"
  names); the picker would build them the same way.

What I would propose to the owner: the two Unicode sets, taken at a release, pinned like every
input, and brought up to date once a year as a task on the board. Each language's names and
keywords would ship with that language's other text. It is the owner's call, and the license
question is theirs too.

## 6. The owner's questions, in the order I would ask them

The design of the panel is settled. The owner, 2026-12-23, on the fourth iteration: "Ok. That looks
good. Ship it."

Questions 1, 6, 7 and 8 were put to the owner on 2026-12-23, as one question on T876.

1. **The key.** I propose Control-Command-Space, the Mac's, alone. Windows' own, Super-period, is
   Command-period on our desktop, which means Cancel on a Mac.
2. **After an insert:** settled by the owner, 2026-12-23: "closes after an insert."
3. **Density:** settled by the owner, 2026-12-23: "Density: 8 a row, 40 pt."
4. **Skin tones:** settled by the owner, 2026-12-23: "Skin tone choice looks good.", on the picker
   as it is: a default tone, and a tone of its own for any emoji.
5. **Where the categories sit:** at the foot, or under the search? I propose the foot. Not answered
   by name; the picker the owner approved has them there.
6. **No text field focused:** should the key open the picker to copy an emoji, or do nothing?
   I propose nothing, in a first version.
7. **The data set** for names and keywords in every language, and its license (section 5). I
   propose the two Unicode sets. Their license asks that its notice go with the copies or in the
   documentation.
8. **Apps that speak no text-input,** X11 apps among them: I propose that the picker opens, says
   so, and copies the chosen emoji (section 4.4).

## 7. The canvas entries

Under Prototypes/Emoji picker:

- Emoji picker
- Emoji picker: a search, "heart"
- Emoji picker: nothing found
- Emoji picker: at the caret in a message field
- Emoji picker: at a caret near the window's foot
- Emoji picker: skin tones
- Emoji picker: where the categories sit (compare)
- Emoji picker: every emoji, made-up names

## 8. What the library lacks

**A held press in a template list** (T872).
- Smallest example: a `TemplateList` row with `<Cell onPress={…} onLongPress={…}>`, a press held
  for 500 ms calling the second and not the first.
- Blocks: press and hold for an emoji's skin tones (today only Option-press and Option-Return).

**A text field's caret rectangle, and an insert at the caret** (T873).
- Smallest example: `native.caretRect(input)` returning the caret's rectangle in the window,
  and `native.insertText(input, "👍")` inserting at the caret, replacing the selection, as typing
  would (one undo step).
- Blocks: the picker inside our own apps' canvas entries, which today stand a hidden copy of the
  text in for the caret and append what they insert. In the system both come through the
  compositor (section 4), so this is for the canvas and for an in-app fallback only.

**A row shown at a list's top** (T874).
- Smallest example: `native.show(list, { top: "h:food" })` putting that record at the list's
  start, clear of its fade (today a row can only be centered, or brought into view).
- Blocks: nothing. The prototype works the offset out from its rows' heights, which every list with
  sections would have to repeat, and which is right only when every row has the list's one height
  (section 2.1).

**The caret beside the insertion point** (T821).
- Every field draws its caret from the insertion point to the right, so in an empty field it
  covers the placeholder's first letter.

**No longer missing: a scroll position from a template list.** `TemplateList` has
`onVisibleRange` since T642: the indexes of the rows in view, at most once a frame. It should be
enough for the category bar to follow the category in view, since the picker's rows all have one
height. Not tried yet.
