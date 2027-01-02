# @rouge-kit/components

The component library (specs/13-app-framework.md, section 8): native controls in our look
(`kit/design/`), written with Tiwi-style components on the kit's elements, behaving as the classic
macOS guidelines say (D63). Every component has a `*.canvas.tsx` file next to it showing each
variant, size and state, in light and dark. Everything is exported from `src/index.ts`.

## Components

| Component | File | Notes |
| --- | --- | --- |
| Row, Column, Text | `row.tsx`, `column.tsx`, `text.tsx` | Row and Column are `flex`, a direction and `min-w-0`, extended with `tiwi(Row)`; Text is 13 / 18 primary ink by default; the ladder, ink roles, truncation |
| Section, SectionRow, SectionRows | `section.tsx`, `sectionRow.tsx`, `sectionRows.tsx` | A titled group of rows for settings and forms, with a note under it. A row has a label, a line under it, a picture, and a value or a control; with `onPress` it opens something and is pressed as a whole. No row is told its place; a component that returns several rows returns them in `SectionRows`. A group as long as the person's own data is not drawn this way yet (T279) |
| Link | `link.tsx` | A pressable run inside a sentence: a text element inside a text element is a run of one paragraph, which wraps and truncates as one text (`kit/docs/proposals/inline-text.md`); primary, underlined, no change under the pointer, the focus ring from the keyboard around each line |
| Icon | `icon.tsx` | Draws an icon of `@rouge-kit/icons` at the size and stroke its control sets (`IconContext`); `isFilled` only for icons with a twin (a type error otherwise) |
| AppIcon, `useAppIcons` | `appIcon.tsx` (its shapes: `appIconPicture.tsx`, which a Table's rows draw too, through `useRowAppIcons.ts`; the picture: `useAppIcon.ts`; its stand-in `appIconStandIn.tsx`; the veil `appIconVeil.tsx`), `useAppIcons.ts`; over the app's one store, `app-icons.ts` | The one control that draws an app's icon (T869, T2330; [design/app-icons.md](../../design/app-icons.md#where-an-icon-is-shown)): `<AppIcon icon size isNotResponding label>`. Every icon has our tile's shape and shadow, whoever made it: a full square is scaled into the tile, a picture opaque over all of it is cut to it, any other is shown whole on a plain tile (T2392). `icon` is the file that `apps.names` of `@rouge-kit/system` gives, or a picture of `decodeAppIcon(pixels)` for an app with icons of its own (a store). Decoded by the base's confined helper, two at a time; places of nearly one size share a picture, and what nothing shows is kept up to 16 MiB. `readAppIconsAhead(icons, size, scale)` has many read before anything shows them (T972). `useAppIcons(ids, icons, size)` gives the same pictures by id, for a place that draws a picture itself. A Table names a row's app by its column's `app`, and draws the icon as `<AppIcon>` does (T2337). `@rouge-kit/components/app-icons` is `decodeAppIcon` without the controls, for a controller that reads pictures. A canvas shows our apps' icons with `@rouge-kit/components/canvas-icons` |
| FolderIcon, FileIcon, `drawnIcons` | `fileIcon.tsx`, `folderIcon.tsx` (its drawing: `folder-drawing.ts`, in the tones of the accent the person chose: `folder-colors.ts`), `drawn-icons.ts` | The one control that draws a folder (T1907; [design/folder-icons.md](../../design/folder-icons.md)): `<FolderIcon kind size progress isSelected label>`. `size` is `AppIcon`'s. `kind` is `documents`, `downloads` or `projects`, left out for any other folder; `progress`, 0 to 1, shows a download's bar. `drawnIcons.folder`, `.documents`, `.downloads` and `.projects` are the same drawings as values: the `icon` of a row of Table or List or of an item of IconGrid is a sign or one of these (T2386; `useDrawnIcons.ts`). It has the kinds of file too (T1128; `file-drawing.ts`, [design/file-icons.md](../../design/file-icons.md)): `.text`, `.pdf`, `.image`, `.video`, `.audio`, `.sheet`, `.slides`, `.code`, `.archive`, and `.file` for any other. `<FileIcon kind size label>` is a file's, the same size beside it (T774). A menu's row takes one as its `icon` |
| EnvironmentIcon, `environmentColorName` | `environmentIcon.tsx`, `environmentColorName.ts` | A development environment's icon (T2952): the Terminal's prompt on a tile of the environment's color, `<EnvironmentIcon color size label>`. `color` is the word `@rouge-kit/system/environments` gives (red, orange, yellow, green, teal, blue, purple, pink) or undefined; with none, or another word, the tile is the Terminal's graphite. `size` is `small` (20), `medium` (28) or `large` (40). `label` is the environment's name where nothing beside the icon says it. `environmentColorName(color)` is the color's translated name, for a picker. The tiles are fixed colors, the same in light and dark ([design/app-icons.md](../../design/app-icons.md)) |
| Button, IconButton, ButtonGroup, ToolbarGroup, JoinedButtons | `button.tsx`, `iconButton.tsx`, `buttonGroup.tsx`, `toolbarGroup.tsx`, `joinedButtons.tsx` (a joined member: `joinedMember.tsx`) | The shared pressable behavior is `usePressable` (`usePressable.ts`), which every pressable control calls: it merges what a parent gives through `PressableContext` (a menu, for its trigger) with the control's own props (D212) |
| Pressable | `pressable.tsx` | An element that presses in a look of its own (`tiwi(Pressable)`), for app code: it takes what a parent gives as every control does (D212); `isPressed` makes it a toggle that reports pressed when on (its look from a `$` variant) |
| Draggable | `draggable.tsx` | The element that anything the user drags starts from (`tiwi(Draggable)`): placed by the app, drawn at the pointer by the interface thread within its `constraints`, with a `handle` given by ref ([docs/drags.md](../../docs/drags.md); D233) |
| Tabs | `tabs.tsx` | A window's tabs on a light track, each closable, with a New button (T2814): `<Tabs label tabs selected onSelect onClose onNew />`; `onSelect(id, by)` says `"arrow"` or `"press"`. A tab is `{ id, title, icon?, leading?, trailing?, description? }`: `leading` and `trailing` are the app's own UI at its ends, the end one giving way to the close button under the pointer, and `description` says both for a screen reader. At least 100 pt wide, then the row scrolls |
| Switch, Checkbox, RadioGroup, SegmentedControl | `switch.tsx`, `checkbox.tsx`, `radioGroup.tsx`, `segmentedControl.tsx` | The checkbox, radio group and segmented control are ours (the reference has none) |
| TextInput, TextArea | `textInput.tsx`, `textArea.tsx` | Focus shown by the border; Escape stops at the field; spelling `off`, `check` or `correct` (D216; correct marks as check does until its rule exists): a text area corrects by default, a text input checks, a search field is off, a secure field always off (T317) |
| DocumentEditor, `readDocument`, `plainDocument` | `documentEditor.tsx`, `readDocument.ts` | A whole document (a note) in one text field with no box: the first line is the title; bullets, numbers and tasks start as they are typed; Tab types a tab or nests an item, Control-Tab leaves (T791). Its value is one string, the editor's own: an app keeps it as it is and reads it with `readDocument`, and makes one from plain text with `plainDocument`. `place` and `onPlaceChange` open a document where the person left it |
| PasswordInput | `passwordInput.tsx` | A password that the app never has (D248): `usePassword()` gives a handle that says whether something was typed (`isEmpty`) and whether two fields hold the same (`repeats`, `isSame`). Emptied by `clear()`, when it leaves, and after five minutes without a key |
| SearchField | `searchField.tsx` | A text input with the magnifier and a clear button; Escape clears |
| Menu, MenuBar, ContextMenu, Select | `menu.tsx`, `menuBar.tsx`, `contextMenu.tsx`, `select.tsx` (their list: `menuList.tsx`) | One popup list for all three: items, separators, group labels, checked items, submenus with the pointer's safe triangle, typing to select. A menu's trigger is a pressable control given as an element (`trigger={<Button>Edit</Button>}`), and a menu bar's title one returned by `title={(m) => …}`, which takes the press that opens the menu, its open state and its key from the menu by itself (`PressableContext`, `usePressable.ts`). A menu bar whose menus are another program's knows them by `id`, and has `entries` undefined for one that is asked for as it opens (`onOpenChange`; T2369). A menu bar with `isDisabled` takes no press and keeps none of its menus open (T662). A ContextMenu opens at the pointer, or with `side="top"` over its children, and `onOpenChange` says when (T780). A Menu opens below its trigger, or with `over` over another element, in its middle (T774) |
| Tooltip, Popover, Dialog | `tooltip.tsx`, `popover.tsx`, `dialog.tsx` | On the core's overlay layer (`kit/docs/overlays.md`). Controls in a dialog are large, in a popover regular; a dialog's title is a fixed phrase on one line, the variable part in its description (T286). A tooltip waits for the pointer to rest; `isImmediate` shows it at once, for the name of an icon with no text by it (T780). A popover with `isPanel` is the desktop's own: on the material, with a window's corners and no room of its own at its edges, for a toolbar with a list under it (T774) |
| CutTextTooltip | `cutTextTooltip.tsx` (the panel, shared with Tooltip: `tooltipPanel.tsx`) | Around a list, a table or a grid: the whole of a text drawn cut, in a tooltip, while the pointer rests on it (T861). One for all the texts inside, rows that no React component draws included; the renderer is asked only once the pointer has rested. A table's column with `cut: "middle"` and a list with `titleCut="middle"` have it. It has its content's size: the layout is the same with it and without it (T957). Around content that fills its room and scrolls, give it `grow min-h-0`, as those two do |
| QuickLook | `quickLook.tsx` (what it shows of one item: `quickLookContent.tsx`; the file read: `useQuickLookPicture.ts`) | A file shown over the window it is chosen in (T102, `kit/docs/proposals/quick-look.md`). Rendered while shown; the caller keeps the selection, and the panel never takes the keyboard. The thumbnail shows at once and the file's picture once it is decoded; a picture that comes late, for an item no longer shown or a panel dismissed, goes nowhere. Without `onOpen` it has no Open button, as in a file chooser. A canvas entry gives its own pictures with `fake(useQuickLookPicture, …)` |
| ZoomView | `zoomView.tsx` | A picture, a page or a map that is zoomed with two fingers or Control and the wheel, and panned in any direction (T1118; [docs/zoom.md](../../docs/zoom.md)): one child, laid out once at `contentSize`; `zoom` is `"fit"` or a scale, `zoomTo` on its ref animates to another, `target` says where it is going, and `onSettled` tells the app once it is at rest |
| Slider | `slider.tsx` | A range control: the core's adjust and track events |
| PlaybackBar | `playbackBar.tsx` | How far a song or a video has played; a press goes to a place ([below](#playbackbar)) |
| EmptyState | `emptyState.tsx` | A pane with nothing in it (T951): a `title` (written as a Mac writes titles, "This Folder Is Empty"), and where they help an `icon`, a `description` of one sentence and up to two Buttons as children, side by side, the last one primary. `isLoading` while the answer is not known: nothing for 0.3 s, then the spinner, never the texts. It fills its pane and centers; in a table it is the `emptyContent`, and so in a List and an IconGrid (`emptyContent.tsx` is what the three share: the content stands inside the control, which keeps the keyboard; while it is shown the control claims no keys, and a button that goes gives it the focus). One quiet style, also where something failed. It has no words of its own. A screen reader reads it as a status named by the title and described by the sentence |
| AnimatedNumber | `animatedNumber.tsx` (its formatting and cells: `number-cells.ts`) | A number whose changed digits roll when its value changes (D201: the one lively piece agreed): `value`, a `format` (a number with fixed decimals, a prefix or suffix; a currency; a clock in seconds, `m:ss` to `hh:mm:ss`), the `locale`, the roll's `direction` (by the value, or always up or down), `hasSteadyWidth` (tabular figures, for a clock), `blurFade` (how much a digit blurs as it fades: by the text's size, the default, two thirds of the font size within 2 and 12 pt; by the digit's box; a radius in points; or none), `isClipped` (the roll seen only inside the line; off: digits roll and blur beyond it, over what is around it), `whileRolling` (a place whose digit changes again while it rolls: `queue`, the default, rolls on to the latest digit 120 ms into the roll before it, so every change shown rolls; `retarget` shows the new digit on the one rolling in), `isLive` (announced as a status; off), and Text's size, tone and weight (inherited when absent). Digits are text elements keyed by their place from the end and a count of rolls, in a row: a changed digit leaves on the core's roll (`exit-children-roll-*` on the row, since only the change knows its direction) and the new one enters on it (`enter-roll-*`), each blurring as it fades (`blur-fade-text`), the blur trailing the fade (`blur-trail-3`); the leaving digit is gone at three quarters of its way, the entering one shows from 30% of its own. Each place rolls on its own; places and the row's width move on `spring-settle`, so neighbors in the same row slide; a box around it follows only when given the same spring (docs/protocol.md, "Motion", "Following a size that animates"; T532). The queue's wait is the app's time, counted from the commit, while the renderer starts a roll on its next frame: where frames come slower than about every 20 ms, a burst of changes faster than the wait shows digits that are mostly mid-roll. The first render draws the value at rest; reduced motion keeps a short fade, with no travel and no blur. Read by assistive technology as one element named by the text |
| CrossFade | `crossFade.tsx` | Content that changes in place with a blur cross-fade (T318, in a design round): the old leaves where it stood, blurring as it fades, while the new arrives sharpening. A text is keyed by itself, an element by `contentKey`. `align` (start, center, end in a box wider than the content), `resize` (the box takes the new size on `motion-resize`, the default, or at once), `duration` (200, 250 or 300 ms), `blurFade` (by size, a radius in points, or none), `isLive`, `label`. A change during a cross-fade waits for it to end and then goes to the latest (the one behaviour, chosen by the owner in T342). The first render draws the content at rest; reduced motion keeps a short fade with no blur. A text longer than the room it is given fades at its end: the box, its layer and the text shrink (T547). What is beside it in the same row follows its size on its spring, which does not pass the new size; a box around it follows only when given the same spring (`motion-resize`), as the motion rule says (docs/protocol.md, "Motion", "Following a size that animates"; T532). Not possible today: a cross-fade as a button's label, since a button's label is a text and a view inside a text is not drawn (an app that needs it asks for it as a task of area `kit`) |
| Toolbar, ToolbarTitle, ToolbarSpace | `toolbar.tsx` | Controls inside a toolbar are one size up and dim in an inactive window (`toolbar-context.ts`) |
| WindowHeader, NavigationButtons | `windowHeader.tsx`, `navigationButtons.tsx` | A window's header, in `WindowFrame`'s `header` in place of `toolbar`: the buttons after the window's controls, the title centered on the window, the buttons at the end and the search field (T545). `NavigationButtons` is Back and Forward joined, run by the standard `Back` and `Forward` commands |
| (no export) | `material-context.ts` | Set by the window frame on its unified chrome: buttons, icon buttons, joined buttons and the segmented control there take the material look (T185); the content card, popovers and dialogs set it back |
| Sidebar | `sidebar.tsx` | A source list on the template list: sections, disclosure, the keyboard of an outline view |
| Table | `table.tsx` | Columns, sortable headers, selection as AppKit's table view keeps it, a cell edited in its row (`edit`), on the template list. With `selected` given, here and in List, an `onSelectionChange` that throws leaves the selection, its cursor and its anchor as they were |
| IconGrid | `iconGrid.tsx` | Items as large icons (a sign, or one of `drawnIcons`) or pictures over their names, in lines that hold as many as fit, right in the first frame and in each frame of a resize; in a room narrower than one item, the item stands at the start and is cut at the grid's edge; selection, `reveal` and `contentKey` as the table's; on the template list with an item's width, so only the items near the view are built; `emptyContent` as the table's; an item can be an app (`app`, its icon or the plate, which wins over `picture`) and one that is not there now (`isAbsent`), and `description` is what a screen reader hears after its name (T3248) |
| List | `list.tsx` | The table's single-column sibling: icon, title, subtitle, accessory; a person's row with initials and a count. `emptyContent` as the table's |
| SplitView | `splitView.tsx` (its arithmetic: `split-widths.ts`) | Panels side by side with a divider to drag between each two, and a sidebar before them, in a window of the unified layout (T822). When the window's width changes, a pane keeps its `width` or its `share`, and exactly one says neither and takes what is left. The app is told a pane's new size once, at the release, and keeps it. A pane that `isCollapsible` is hidden past half of its least width, with a double press or Return on its divider, or by the app |
| WindowFit | `windowFit.tsx` | What a window takes its height from (`<Window size>` with `height: "content"`) |
| WindowFrame, WindowContent | `windowFrame.tsx`, `windowContent.tsx` | Our window frame and the unified layout (window management is previewed in the canvas) |
| Shortcut | `shortcut.tsx` | Key caps or text, in the platform's notation (the one notation, `@rouge-kit/commands`) |
| CommandButton, CommandIconButton | `commandButton.tsx`, `commandIconButton.tsx` | A button that runs a command: its title, its shortcut, disabled while it cannot run ([commands](../../docs/commands.md)) |
| MenuRow, `useMenuRowStop` | `menuRow.tsx`, `menu-row.ts` | Menus side by side that one key walks along, as in the desktop's menu bar: Left and Right go from the open one to the next as it is seen (T1790). It draws nothing |
| MenuGroup | `menuGroup.tsx`, `menu-group.ts` | Menus that follow the pointer among themselves, as one menu bar's titles do: with one open, the pointer on another's trigger or title opens that one, also with a press held. A Menu and a MenuBar inside take part by themselves; what stands outside is opened by a press. It draws nothing (T3007) |
| CommandMenu, CommandContextMenu, CommandMenuBar | `commandMenu.tsx`, `commandContextMenu.tsx`, `commandMenuBar.tsx` | Menu, ContextMenu and MenuBar drawn from a tree of commands (`command-menu.ts`); an item that cannot run is disabled, never hidden |
| CodeView | `codeView.tsx` | Source text in the monospace font, colored by our own tokenizer for TSX and Rust (`syntax.ts`) with the `syntax-*` tokens; a header with a badge, a note and a Copy button when the caller gives `onCopy`; long lines scroll sideways. Its text is not selectable (a colored line is several text elements) |

Shared parts: `preview.tsx` (`<Preview>` and forced states, below), `scale.ts` (control sizes,
their metrics, and the size a control takes where it is given none), `focus.ts` (the one focus ring), `selection.ts` and `selectable.ts` (the selection,
keys and type-select a list and a table share). The library's own words are messages, each a `t`
at its use (D75, D95; `kit/docs/component-style.md`, "Text").

Some entry files measure or compare rather than show a component: `Contrast`, `Focus`,
`Foundations`, `Perf`, `Scale`, `Shadows` (`*.canvas.tsx`).

## States

No control changes on hover (D63). A press changes the fill (and the ink where the design says
so), never the size or the position. Keyboard focus shows a 2 px ring that follows the control's
corners; open looks pressed; disabled fades to 40%.

## A part of a window in the other appearance

Every component follows the window's light or dark appearance. A part of a window can take the
other one: `appearance="dark"` (or `"light"`) on any element draws it and everything in it, the
popovers and menus opened from inside included, as in that appearance (`kit/docs/protocol.md`,
the `appearance` prop; the innermost that says wins). It is for content on a surface that does
not change with the appearance, such as the desktop's column on black, where switches, sliders
and buttons keep their dark look in a light window (T225).

## Forced states, for previews

Pressed, keyboard focus and open come from input. A preview may force them: wrap it in
`<Preview>` and pass `forceState={["press"]}` (or `"focus"`, `"open"`) to a control. Outside a
`<Preview>` the prop is ignored. Underneath, it is one host prop, `force` (`kit/docs/protocol.md`),
which any tool can set on an element.

## Tests

Run from `kit/`. The workflow runs all but the last group (`kit/docs/ci.md`).

- **Unit tests** (`tools/yarn workspace @rouge-kit/components run test`): `test/shortcut.test.mjs` (shortcut
  notation), `test/selection.test.mjs` (the selection against sequences measured on AppKit),
  `test/spelling.test.mjs` (American spelling in every exported name), `test/style-rules.test.mjs`
  (static rules over the components' and apps' styles), `test/syntax.test.mjs` (the code view's
  tokenizer), `test/number-cells.test.mjs` (the animated number's formatting, cells and roll).
- **Behaviour** (`test/behaviour.sh`, Linux, headless; `--list` names its parts, `--only` picks
  some): real pointer and keyboard input, read back through the inspect interface. The parts:
  `main`, `menus24`, `desktop`, `tables` (`test/behaviour.py`, with `interrupted.py`,
  `rings.py`, `chevron.py`, `spacepress.py`), `settled` (`settled.py`: popups open and close with
  no frame between), `lists` (`lists.py`: lists change in one frame), `caret`
  (`caret_height.py`), `inline-text` (`inline_text.py`: links pressed and focused, the
  accessibility tree of a paragraph, a refused run's warning), `animated-number`
  (`animated_number.py`: rolls frame by frame, clipping, the settled picture against one drawn
  from nothing, steady width, bursts that leave nothing behind, reduced motion), `blur` (`blur.py`), and the prototypes' `prototypes` and
  `prototypes-settled` (`kit/apps/prototypes/test`). The test apps are in `test/app/`. In the
  workflow the parts are spread over shards: each part is a file in `test/parts/` that declares
  its shard.
- **Pictures** (`test/snapshots.sh`, in a session): every entry of this package, the prototypes
  and the Tasks app at scales 1 and 2, then the checks on the pictures: `checks.mjs` (optical
  centering of labels and icons, focus rings, and nothing reaching outside the stage except what
  a scroll view or a declared viewport holds beyond its edges: a node whose test id starts with
  `viewport-`, `VIEWPORT_PREFIX`, which only the desktop prototypes' `ScreenMask` declares, for a
  strip of a taller screen; a control such a viewport hides wholly is not measured either, and
  the count of those is printed in the summary line; its library is `picture.mjs`;
  `overflow.test.mjs` holds the rule),
  `window-corner.mjs`, `window-shadow.mjs`, `clipped-shadow.mjs`, `toolbar-size.mjs`, `window-layout.mjs`, `blur.mjs`, `code-view.mjs` (the
  code view's syntax colors, at scale 2), `icon-fit.mjs` (icons up to 16 pt on whole pixels at scale 1, and as they
  are at any other: `docs/icons-at-1x.md`), and
  `blur-scroll.mjs` (a blur follows what scrolls under it). `cap-centring.mjs` (labels centered
  by their cap height) runs in the same job.
- **Run by hand**, for measurements and comparisons: `icons-vs-resvg.mjs` (our icons against
  resvg's; given a resvg binary, `snapshots.sh` runs it), `corners-vs-reference.mjs`,
  `shadows-vs-browser.mjs`, `perf.sh`
  (mount time and memory of 500 buttons and 500 switches against plain boxes; `test/perf/`).

## PlaybackBar

A line without a knob for a song or a video: a press or a drag on it asks the player for a place,
once, on release. Use it for playback; a value a person sets is a `Slider`, and work under way is a
`ProgressBar`.

```tsx
<PlaybackBar label={t`Position`} itemKey={file} position={video.position} length={video.duration}
  canSeek times="total" onSeek={video.seek} />
```

- `position` is `{ seconds, at, rate }` (`MediaPosition` of `@rouge-kit/system`; `at` is
  `performance.now()` when it was so), from which the fill moves by itself, or a number of seconds,
  shown as it is. Keep the object until the player says something new.
- The fill moves a screen pixel at a time, without rendering the app; a report up to 1.5 s off is
  taken up gently, a farther one is shown at once. With Reduce Motion it moves once a second.
  Paused, it draws nothing. A minimized or covered window is not told to the bar.
- `length` undefined (not known): the line is empty and takes no press.
- `itemKey` tells one song or file from another: a change ends a hold, and nothing is asked.
- `times="left"` draws the time played and the time left, `times="total"` the time played and the
  length. They follow the pointer; times of an app's own would not. Hours show as `1:05:32`, and
  each keeps the width of its longest text.
- Nothing is filled at 0, and from there the fill's round end is at the place; the line is full only
  at the end.
- Give it a width, or `flex-1`. The line keeps 96 pt: in less room the times give up the space around
  their words, then the one after the line goes, then the time played. The layout does it, so the
  first frame is right. With `times` the bar is as tall as a time, also where both are left out.
- At Play, give a new position at once, without waiting for the player: `seconds` where it stood,
  `at` now, `rate` 1. A player that is still loading is `rate` 0: the bar never guesses.
- `isOnDarkGround` is for a ground that is dark in light and in dark.
- Tab reaches it, unless `isFocusable={false}`. Left and Right go 5 seconds, Page Up and Page Down
  50, Home and End to the ends. A key asks at once.
- A press is taken 8 pt over and under the line and 4 past its ends: leave that room inside anything
  that clips.
- A seek does not play or pause. That stays the player's.
