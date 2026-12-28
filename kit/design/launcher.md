# The quick launcher: how others do it, and three candidates

Status: **a proposal, nothing decided** (task T143, first item; written 2026-12-18). The launcher opened by one key, which finds an app and starts it, also finds files through the index service and does arithmetic and unit conversion (D174, D175). This page reads how the main systems and the well-known launchers do it, proposes three forms with one behavior, says how the speed will be measured and held, and ends with a recommendation and a question for the owner. The candidates are live in the canvas under Prototypes / Desktop ("Desktop: quick launcher (compare)" and the entries after it), built in `kit/apps/prototypes/launcher/`.

What binds it, from decisions already made:

- **Speed first** (the owner, D174: "Spotlight these days on mac is extremely slow, we'll have to design the whole thing for speed speed speed from the ground up."). Targets in numbers, measured in every build; a source that cannot answer within the target does not hold up the list.
- **The list on screen when a key is pressed is the list the key acts on** (the owner, through D175: "There's nothing worse to go down to the 2nd result, press enter, and have an async result that changes the list and opens a different thing than what was on screen when pressed"). A late result never changes what Return opens and never reorders rows under a selection the user has moved.
- **Apps first,** then files through the index service (T144: a numbered query answered within 10 ms at worst; one or two characters show apps and recent files first; hidden files never), then arithmetic and unit conversion.
- **The form is open** (the owner: "Haven't decided yet if we'll go more for a spotlight type thing, or more of a gnome type UI."; Q168). The GNOME form, where the app grid and the search are one surface, is the app grid's task (T204); its overview hosts the field, the results and the keys built here.
- **No entrance or exit motion; frame-perfect first** (D62 as refined): the panel appears whole in its first frame. **Behavior follows the classic macOS guidelines** (D63). **Hover is a general principle, not a ban** (the owner, 2026-12-18, refining D62: "No-hover is not a 100% rule. More of a general design principle."): each use of hover is decided and named (below, "Hover").

## 1. How others do it

Sources are the systems' own documentation and source code where it exists (GNOME Shell's `search.js` and `searchController.js`, KRunner's `RunCommand.qml` and `runnermanager.cpp`, rofi's and fuzzel's default configurations, Microsoft's documentation of the Run dialog and PowerToys, the manuals of Alfred, Raycast and LaunchBar), and reviews where it does not. Apple publishes almost no figures for Spotlight; its sizes are measured by others and marked as estimates. Nothing was measured on a machine for this page.

| | Where | Width | Before typing | Grouping and order | Keys | Calculation |
| --- | --- | --- | --- | --- | --- | --- |
| **Spotlight, 2005 to 2013** | A menu hanging from a magnifier at the menu bar's far end | about 400 pt (est.) | The field alone | Top Hit first, then categories, the category's name in a column at the start, a few rows each; "Show All" opens a Finder window | Down and Up rows, Command-Down and Up categories, Return opens, Command-Return shows in Finder | Inline, as the top hit |
| **Spotlight, 2014 to 2024** | A floating panel near the top of the middle, which may be dragged and remembers where | 680 pt; 680 by 430 with results (a user's script) | The field alone | The same categories (22, ordered by the user) on the start side, a preview of the selected row on the end side | As above; Space previews | Inline top hit; Return opens Calculator, Command-C copies |
| **Spotlight, 2025 (macOS 26)** | The same place, a narrower bar (about 485 pt, from a screen recording) that fades in over about 140 ms | | The field; Up steps back through recent searches | Category chips under the field; Command-1 to 4 switch to apps, files, actions, clipboard; an app's name then Tab searches inside it; actions take parameters by Tab | Return, Command-R shows the file, holding Command shows its path | Inline |
| **GNOME overview (40 and later)** | The whole screen: typing in the overview fills the field at the top middle and the results replace the workspaces | the screen | The overview itself (workspaces, dash) | One section per provider in the user's order; apps first as one row of icons; other providers at most 5 rows each | Return activates the first result of the first provider; Tab, Down or Right enter the results; Escape clears, then leaves | Only through an app's provider (Calculator) |
| **Windows 11 Start search** | The Start menu, above the taskbar | about 640 to 760 pt | Recent searches, top apps | Filter tabs; a large Best Match, then sections; a preview on the end side; web results mixed in | Arrows, Return | Inline, from the web side |
| **Windows Run box (Win-R)** | A small dialog at the bottom start | about 400 pt | The last command, selected | A history drop-down | Return runs; Control-Shift-Return as administrator | None |
| **PowerToys Run, Command Palette** | A bar in the middle | about 700 pt | Run: nothing; the Palette: pinned and recent items | Plugins by prefix (`=`, `%%`, `>`); a setting to "wait for slower plugin results before selecting the top item", "at the risk of jumpiness" | Alt-1 to 9 run the n-th row; Control-Return the second action; Control-K the actions | `=` or a bare expression, inline |
| **KDE KRunner (Plasma 5, 6)** | A bar dropped from the top edge's middle (the default in 5), or floating in the middle | 25 grid units, about 450 pt | Nothing; Down shows the history (50 kept, 20 shown) | By runner, by relevance and by use; calculator and converter rows usually first | Up and Down rows; Return runs; Shift-Return the second action; Tab goes between controls, not rows; Escape hides | Inline row, first |
| **ChromeOS launcher (2022 and later)** | A panel at the screen's bottom start, over the shelf | about 500 pt (est.) | About five suggested apps and sites, then the app grid | Categories with a best match first | Arrows, Return | Answer cards (math, weather, definitions) |
| **Alfred** | The top of the middle | about 560 to 700 pt (by theme) | Nothing | 9 rows by default ("to be as fast as possible"), learns what is picked for a text | Command-1 to 9 open the row with that number (shown on each row); Command-Return reveals; Right shows actions; Escape back, then hides | Inline; Return copies |
| **Raycast** | The middle | about 750 pt (est.), about 8 rows | Favorites, suggestions, recent items, today's events | Alias, then alias prefix, then a fuzzy title match, then keywords; frecency breaks ties | Return the first action, Command-Return the second, Command-K the actions, Command-Up and Down sections; Escape clears, then closes | An answer card first; Return copies |
| **LaunchBar** | A bar near the top | | Nothing | Abbreviations that adapt to what is opened | Holding the last key opens without Return; Right or Space browses into a folder | Typing a digit switches to the calculator |
| **rofi, fuzzel, wofi** | The middle | fuzzel: 30 characters, 15 lines | Everything, unfiltered | rofi: input order, not ranked (stable, by design); a fixed number of lines so the height never changes | Arrows, Return; Shift- and Control-Return alternatives | None |
| **Albert, Ulauncher** | The top of the middle | configurable | Nothing | Ranked; fallbacks when nothing matches | Alt-1 to 9 (Ulauncher, shown on rows); Alt shows a row's actions (Albert) | Inline |

### What is slow or jumpy, and why

- **Late providers that take the first place.** GNOME computes the default result again every time any provider reports, so a provider higher in the order that answers late takes the highlight (GNOME Shell issue 104: Return opens something other than what was highlighted; issue 7076: a slow search launches an unexpected app). Spotlight's recent versions mix local, Siri and web sources and re-rank as each arrives; users report the top hit not being preselected, web suggestions pushing local apps down, and in a 2026 beta the typed text vanishing while results updated. This is the failure the owner described.
- **Waiting for everyone.** A GNOME user reports about one second before anything shows, apps held back by slower providers; GNOME also waits 150 ms after the first change before it searches at all. Windows 11's Start search waits on its web side: seconds, up to 10 to 15 s in reports, and an outage of the web service in April 2026 left it empty.
- **Throttling as a cure.** KRunner sends new matches to the interface at most every 250 ms, keeps an empty list off the screen for 250 ms so that it does not flicker, and shows its busy sign only after 500 ms. Steady, but a quarter of a second behind the keys.
- **Depending on an index's health.** Spotlight on macOS 26 froze or stayed empty while indexing; Raycast replaced Spotlight's index with its own for this reason.
- **The steady ones.** rofi and fuzzel never change height (a fixed number of lines) and rofi does not even sort; Win-R shows its history at once (a median of 94 ms to show the dialog, Microsoft's measurement). They are stable because they never reorder; the cost is ranking.

### What each gets right and wrong

- **Spotlight (all three):** right: one key, the middle of the screen, the categories on one side and the preview on the other (2014), Command-Down to the next category, Command-Return to reveal; wrong: sources that re-rank late, a first row that is sometimes not selected, web results in a local search, a launcher that is only as healthy as its index.
- **GNOME:** right: a hard cap of five rows a provider, the order of providers in the user's hands, Return that forces a search still waiting; wrong: the default result moves as providers arrive, a 150 ms delay before the first search, and the whole screen taken for a lookup.
- **Windows:** right: the Run box, minimal and measured; PowerToys saying the trade-off out loud in its settings; wrong: Start's web side sets its speed and moves local results.
- **KRunner:** right: history in the empty field, calculator and converter as plain rows; wrong: a quarter of a second of throttling, Tab that skips the results, bugs in its floating placement.
- **ChromeOS:** right: a panel that leaves the windows visible; answer cards; wrong: results fetched from the network.
- **Alfred, Raycast, LaunchBar:** right: a fixed, small number of visible rows, Command-number on the row it names, what the user picks becoming the ranking, Escape that clears before it closes; wrong: Raycast's weight (350 to 450 MB), LaunchBar's model takes learning.
- **rofi, fuzzel:** right: a height that never changes, an order that never moves; wrong: no ranking.

### What our candidates take

- From classic Spotlight: one key, the categories, Command-Down and Up between them, Command-Return to show a file, and B's form (the menu from the bar, its column of category names).
- From Spotlight 2014: A's form, the preview beside the results, and a panel that keeps one size once it has results.
- From KRunner and Alfred: C's place (under the middle of the bar), computed answers as ordinary rows, Escape that clears and then closes.
- From GNOME: a cap per source, and a fixed order of sources (ours: apps, files, computed).
- From rofi and the Run box: steadiness first; late rows are added under, never above.
- From PowerToys: naming the trade-off. Ours is not a setting: the first picture waits for no one, and what comes late goes below.

## 2. The candidates

Each is the same behavior and the same results list in a different form, on the material (`bg-material` over `backdrop-material`, a line-1 hairline) with the floating panel's shadow, over the desktop prototype's 1440 by 900 screen.

| | A: a panel in the middle | B: from the bar's search item | C: a bar under the menu bar |
| --- | --- | --- | --- |
| After | Spotlight 2014 to 2024 | Spotlight 2005 to 2013 | KRunner's default, Alfred's place |
| Where | Centered, its top 180 pt down (a fifth of the screen) | Hanging from a magnifier after the clock, at the bar's end | Under the middle of the bar, attached to it |
| Width | 680 pt | 440 pt | 640 pt |
| Field | 56 pt, 22 pt text | 40 pt, 16 pt text | 48 pt, 18 pt text |
| Rows | 32 pt, a 22 pt app tile, one line, the detail at the end | 24 pt, a 16 pt tile, one line; the section's name in a 92 pt column at the start | 44 pt, a 30 pt tile, two lines (the name, then the kind or the folder) |
| Sections | A 28 pt title over each | The start column | A 28 pt title over each |
| Height | The field alone; with results, a fixed 409 pt (results 352 pt beside a preview) | Grows with the rows to 417 pt | Grows with the rows to 441 pt |
| Preview | The selected row: its icon at 64 pt, its name, kind, folder and size; a calculation's answer large | None | None |
| Opened by | The key | The key, or the magnifier | The key |

Shared by all three:

- **Before anything is typed: the field alone** (recommended), or, as a knob, the six apps opened last with nothing selected, so that Return on an empty field opens nothing by accident.
- **One character finds apps only;** files from two characters (D175). At most 8 apps and 30 files; past 30, one last row "Show All N in Files". Apps come first, then files, then a computed answer, so that Return always opens the app that is found.
- **Ranking within a source:** the whole name, then the start of the name, then the start of a word, then the initials ("ss" finds System Settings), then the text anywhere, then another word for the app ("browser" finds Web). Equal matches by how often the app was opened, or how recently the file changed. No learning yet; that is a later question.
- **Keys:** the field keeps the focus throughout. Down and Up move the selection (no wrap); Tab and Shift-Tab, or Command-Down and Up, go to the next or previous section's first row; Return opens; Command-Return shows a file in Files; Return on a calculation or a conversion copies the answer; Escape clears the text, and on an empty field closes. A press on a row opens it.
- **"No Results"** is said only when every source has answered: during the wait for a late source, nothing is shown under the field, so that no message is contradicted by a row a moment later.
- **The selection** is the accent, as a menu's highlighted row; the first row is selected as soon as there is text.

### Hover

Decided per case, as the owner's refinement asks. **The result rows do not change under the pointer, and the pointer does not move the selection.** Reasons: the launcher is a keyboard tool first, and its selection is what Return will open, so it must have one owner; the panel appears wherever the pointer happens to rest (A and C appear over the middle of the screen, where it often is), and a row that took the selection from a resting pointer would be the very change of target the late-answer rule forbids. A press still opens the row under it. The one candidate where tracking the pointer would be natural is B, which looks like a menu; if the owner wants it there, it would track only a pointer that moves after the panel has appeared, as a menu does, never one that was already resting. The prototype has no hover at all. (The library's template list also has no hover event for a row: building it would mean a React list, or adding the event.)

### The rule on late answers, as built

`useLauncher.ts` holds it, and the entry "Desktop: quick launcher, a late answer (compare)" shows it frame by frame, with what it forbids beside it.

1. **Every answer is numbered** by the query it answers. A source's answer joins the list only if its number is the current one; an older one is dropped.
2. **Late rows are added only under the rows shown.** Sources come in a fixed order (computed, apps, files), and a late source is placed after the earlier ones. A late row is never a "top hit".
3. **The selection is a row, not a place.** A late answer cannot slide another row under it; a list that had nothing selected (nothing to open) selects its first row when rows arrive.
4. **The keys act on the list on screen.** The key handler reads the answer and the selection from the last commit (a layout effect), not from a newer state not yet drawn; what is opened is named by the answer's number and the row's place in it, as the index's protocol asks (`Open {seq, index}`).

The knob "Files arrive: 150 ms later" in the first entry delays the files' answer to fifteen times the index's worst case, so the rule can be tried by hand: type "re", press Down twice, wait, press Return: the third row you saw opens. The behavior check proves the same (below).

## 3. Speed

**What is measured.** Two times, from the key's event as the compositor delivers it to the first frame presented that shows its effect:

1. **Open:** the launcher's key to the first frame with the panel and its focused field.
2. **Each key:** a typed character to the first frame whose results are the new query's (and the same for Backspace, the arrows and Escape).

Each as a median and a 95th percentile over a scripted run (a 40-key session over a catalog of 300 apps and an index of one million files), on the reference machine and on the slowest one we support, in every build of the shell; a run that misses a target fails, as the framework's frame checks do.

**Proposed targets.**

| | Target, median | 95th percentile | Why |
| --- | --- | --- | --- |
| Open | 1 frame (≤ 16.7 ms at 60 Hz) | 2 frames | The panel is resident: opening shows a surface already built, with the catalog of apps already in memory. Win-R's 94 ms median is the comparison to beat by far. |
| Each key | 1 frame | 2 frames | Studies put "instant" at about 100 ms from the action and the threshold of noticing a change at a few tens of ms (Kaaresoja et al., 85 ms judged simultaneous with a tap; Deber et al., 55 to 96 ms noticeable on indirect input), and the hardware and compositor already spend 30 to 70 ms of that (measured keyboard-to-screen latency of ordinary machines, Dan Luu). What is ours to spend is the frame after the key: the results must be in it. |
| Files in the first picture | within 10 ms of the key | | D175: the index answers within 10 ms at worst, so the launcher waits for it up to that deadline before drawing; past the deadline, files come in a later frame, under the apps. |

**How the prototype keeps a keystroke cheap.**

- **The sources are synchronous and small** where they can be: the computed answers are a pure function of the text (`compute.ts`, microseconds); the apps are ranked from an array in memory (40 here; a few hundred on a real system is still well under a millisecond). Nothing waits for a timer: there is no "input smoothing" delay as GNOME's 150 ms or KRunner's 250 ms.
- **The results are a template list** (`docs/lists.md`): the row is written once and the core builds rows from records while drawing, so a keystroke runs no row component. Each result is one object for the whole session (`catalog.ts`), and the list keeps a row's record while its result and its selection are the same, so only the rows that changed cross to the core. Moving the selection changes two records.
- **The list is bounded:** at most 8 apps and 30 files and one more row; the core builds only the rows in view and two views either side.
- **Nothing animates,** so a keystroke costs one layout and one frame.

**Numbers.** None yet. The canvas's control interface reports the reconciler's commit time (`status`, `stats`) and the delay from a pointer's input to its frame during a drag (`drags`), but not from a key to its frame; the prototypes' behavior tests read the tree, not when it was drawn. What would be needed: the drag delay's record applied to key events (each key's input time, the commit that answered it and the frame that presented it, as `drags` does for pointer moves), or the typing bench's frame recording (`tests/bench/typing_frames.py`) with the launcher's results list as a watched node. Either is a small change to existing tools; it was not built here, as the brief asked.

## 4. For the overview (T204), and the library

The launcher's parts are separate so that the GNOME kind of overview can host them:

- `useLauncher.ts`: the state, the sources, the keys, and the late-answer rule; no drawing.
- `launcherField.tsx`: the field, which takes the keys before its own editing.
- `launcherResults.tsx`: the results list, a component of its own with no state (the answer, the selection and a press handler in; a design that fixes row size and section style). The overview would add a design of its own (a row of app icons for the apps section, as GNOME does, is the likely one) and keep the rest.

What T204 asked of these parts (its log, 2026-12-18), and where each stands:

1. *The results take the query and answer synchronously, each row from a numbered answer:* `answerFor(seq, text, …)` returns the sources that answer at once for that text, numbered; `LauncherResults` takes the answer's number and sections and draws them; a late source joins through `useLauncher` only under the same number.
2. *The app rows are the grid's records:* a result is `{ id, kind, title, detail, icon, hue }` (`catalog.ts`). The grid's app (an id, a name, an icon, a tint) maps onto it one to one; when the two land together, one catalog of apps should serve both, so that Return opens the same app as a tile or as a row.
3. *Apps only as tiles, or every kind as rows:* the tiles are the grid's; the rows are `LauncherResults`. The overview swaps one for the other under the same field when the text stops being empty, as GNOME does; the field (`LauncherField`) does not move or remount.
4. *The keyboard's place passed in and out:* the selection is an id, held by `useLauncher` and passed to the list; Escape clears, then closes. The focus never leaves the field in these candidates (the arrows move the selection, not the focus), so "Up from the first row back to the field" does not arise: Up on the first row stays there. A grid of tiles that takes the focus itself would hand the keys back the same way.

What the library lacks, built in the prototype's folder for now:

- **A large, borderless query field** that is the top of a panel and hands the arrows, Return, Escape and Tab to its owner: the library's `SearchField` is a toolbar control (20 to 28 pt, a border, Escape that clears and never closes, no way to take the arrows).
- **A results list with sections** whose selection is driven from a field that keeps the focus: `List` takes the focus itself, has no section titles and no large rows.
- **A combobox role, or an active descendant:** the core's roles have neither, so assistive technology hears the field and the list but is not told which row the keyboard is on while the focus stays in the field. Today the rows are options with their names and a selected state.
- **A hover event on a template row,** if hover tracking is wanted (see "Hover").

The parts are hosted by one more candidate, the combined launcher of T219 (the app grid's panel B with this field and these results): `app-grid.md`, section 9. It uses them through optional props that leave the candidates here unchanged: the apps searched (`useLauncher`'s `apps`), the field's `keys`, and the results' fixed `height`.

## 5. Recommendation

**C, the bar under the middle of the menu bar, with the field alone before anything is typed, and the behavior above.** Reasons: it is where the eye already is after a glance at the bar, it never covers the middle of the screen where the work is, it grows only as far as the results need, its two-line rows say what each result is without a preview pane, and it hosts the same parts as the overview, so the owner's open choice between a Spotlight kind and a GNOME kind stays open. A is the better choice if the preview matters (it is the only form that shows a file's details before it is opened); B is the smallest and the most classic, but its rows are menu-sized and its column of category names costs 92 pt of a 440 pt panel.

## 6. The proposed question for the owner

To be asked by the kit coordinator after looking at the entries, not by this page's author.

> The quick launcher: which form? Compare them live in the canvas, "Desktop: quick launcher (compare)" (type, use the arrows, Return, Escape; the "Files arrive: 150 ms later" knob shows that a late result never changes what Return opens), and the cases in the entries after it. All three behave the same: apps first, then files, calculations and conversions as rows; one key opens it; no motion; nothing changes under the pointer. The research is kit/design/launcher.md.
>
> 1. **C: a bar under the middle of the menu bar (recommended).** 640 pt, attached to the bar, grows with its results; two-line rows.
> 2. **A: a panel in the middle, as Spotlight 2014 to 2024.** 680 pt, results beside a preview of the selected row; a fixed size once there are results.
> 3. **B: a menu from a search item at the bar's end, as Spotlight before 2014.** 440 pt, compact rows, the category names in a column.
> 4. **None of these: the GNOME kind,** search and the app grid in one full-screen overview (T204's candidates); these parts go inside it.

Smaller questions that follow the choice, in order of weight: what the empty field shows (nothing, recommended, or the recent apps); whether the rows of B (if chosen) track a moving pointer as a menu does; whether Command-1 to 9 open the n-th row (Alfred, PowerToys) with the numbers drawn on the rows; whether the launcher remembers the last text when it opens again (Spotlight does; the prototype starts empty).

## 7. Found on the way

- An input's `autoFocus` does not move the focus to a field mounted after the window's first frame; the launcher's field focuses itself in a layout effect (`native.focus`), so it has the focus in the frame it appears in.
- With the desktop prototype's Messages window behind, the field taking the focus in the entry's first frame made the Messages thread lay out again a few frames later (the first-frame check, reproduced four times out of four; gone when the field does not take the focus). The live entry shows the Files window alone behind it; the cause is for the Messages prototype or the core to find.

## 8. Not checked

- No other system was run or measured for this page; sizes marked "est." are estimates from reviews and recordings.
- The prototype's keystroke-to-frame time (section 3, "Numbers").
- Assistive technology was not run against the prototype; the roles and names are checked in the tree by the behavior check.
- The canvas's pictures are at scale 1 and 2 in light and dark through the workflow's pictures job; a real display's blur behind the panel is the compositor's (T061, Q96).
