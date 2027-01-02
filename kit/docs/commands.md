# Commands

How an app on the framework says what it can do, once, and gets its shortcuts, its menu bar,
its context menus and its command buttons from that one declaration (T094). The code is
`packages/commands` (`@rouge-kit/commands`), the controls in `packages/components`
(`CommandButton`, `CommandIconButton`, `CommandMenu`, `CommandContextMenu`, `CommandMenuBar`),
and the core's part in `crates/core` (the `cm` operation, the `commands` request, and
`props::claims_key`). The Files prototype is the first app on it (`apps/prototypes/files`), and
the canvas has a code example page, "Commands", with the TSX and the Rust side by side.

What is decided here is the design as built, as the coordinator approved its outline and as the
owner settled its three open points on 2026-12-22 (D220, at the end). Spec 13 carries what is
decided.

## The model in one paragraph

A **command** is a declaration: a dotted id (`file.newFolder`), a title, and optionally the type of its input. A
**shortcut table** gives every command its keys, per platform. A **handler** is registered by a
hook in a **scope**, with whether it can run now (`isEnabled`) and whether it is checked. Scopes
form a tree that follows the React tree: the window at the root, then whatever the app marks (a
note, a sidebar, a dialog). A **focus scope** is a panel of a window with several: it counts for
keys and the menu bar only while the focus is in it, or was in it last. There is one **registry**
per window. A control runs its command from its own scope up; a key or the menu bar runs it from
outside, where the deepest scope in play with an enabled handler wins. Menus are data: trees of
commands, submenus, separators and roles.

## What a developer writes (TSX)

Three commands, the table, the menus:

```tsx
import { command, defineShortcuts, input, item, separator, submenu, type MenuBarMenu, type MenuItem } from "@rouge-kit/commands";
import { t } from "@rouge-kit/intl";

const NewNote = command("file.newNote", { title: t`New Note` });
const ToggleStar = command("note.toggleStar", { title: t`Star` });
const SetColor = command("note.setColor", { title: t`Color`, input: input<{ readonly color: string }>() });

// Every command has an entry, or the type checker names the one missing.
const KEYMAP = defineShortcuts([NewNote, ToggleStar, SetColor], {
  "file.newNote": "Mod+N",
  "note.toggleStar": { default: "Mod+Shift+S", mac: "Mod+Ctrl+S" },
  "note.setColor": "none",          // it takes an input: a key cannot give one
});
// Alternates, when a command has more than one key, are an optional third argument:
// defineShortcuts(commands, table, { "file.open": "Mod+Down" }).

const COLORS: MenuItem[] = [
  item(SetColor, { input: { color: "red" }, title: t`Red` }),
  item(SetColor, { input: { color: "blue" }, title: t`Blue` }),
];
const MENUS: MenuBarMenu[] = [
  { title: t`File`, items: [item(NewNote)] },
  { title: t`Note`, items: [item(ToggleStar), separator, submenu(t`Color`, COLORS)] },
];
```

A window, a scope, handlers, a command button, a menu, a menu bar and a context menu:

```tsx
export const Notes: FC = () => {
  const registry = useCommandRegistry(KEYMAP, MENUS);
  return (
    <CommandWindow registry={registry}>
      <CommandMenuBar registry={registry} testID="bar" title={(m) => <Button>{m.title}</Button>} />
      <NoteView />
    </CommandWindow>
  );
};

const NoteView: FC = () => {
  const [isStarred, setStarred] = useState(false);
  useCommandHandler(NewNote, () => addNote());                 // the window's scope
  return (
    <CommandScope name="note">
      <StarHandler isStarred={isStarred} onStar={() => setStarred((s) => !s)} />
      <CommandButton command={NewNote} />
      <CommandIconButton command={ToggleStar} icon={star} />
      <CommandMenu label="Color" items={COLORS} trigger={<Button>Color</Button>} />
      <CommandContextMenu label="Note" items={[item(ToggleStar), submenu("Color", COLORS)]}>
        <NoteBody />
      </CommandContextMenu>
    </CommandScope>
  );
};

const StarHandler: FC<StarHandlerProps> = props => {
  const { isStarred, onStar } = props;
  useCommandHandler(ToggleStar, onStar, { isChecked: isStarred });  // the note's scope
  return null;
};
```

A menu about the rows of a table inside takes a function, called with their keys
([lists.md](lists.md), "A menu for the rows"): `items={(rows) => [item(Remove, { input: rows })]}`.

A control of one's own reads a command through one hook: `useCommand(c)` gives `title`,
`shortcut` (in the notation, for `Shortcut` and tooltips), `isEnabled`, `isChecked` and
`invoke(input?)`, all as seen from the control's scope. The complete, running version is the
canvas page (`apps/canvas/examples/tsx/noteCommands.tsx`).

The names, in one place:

| Piece | Where | What it is |
| --- | --- | --- |
| `command(id, {title, input?})` | `command.ts` | A declaration. The id is lower case and dotted, at least two parts, each starting lower case and holding only letters and digits, camelCase inside a part (`file.newFolder`; D220, "Ids" below). The type checker refuses another spelling, and `command()` throws when the module loads, with the right spelling in its message; an empty title throws too. |
| `input<T>()` | `command.ts` | Types a command's input; nothing at run time. |
| `defineShortcuts(commands, table, alternates?)` | `shortcuts.ts` | The keymap. The table is a full record of the ids (the types require every command), the alternates, optional, a partial one. A command with an input must have `"none"` in both. It throws on a key given to a command with an input, on a duplicate or unknown id, a missing entry, a stroke it cannot read. |
| `STANDARD_COMMANDS`, `STANDARD_SHORTCUTS`, `STANDARD_ALTERNATES` | `standard.ts` | Undo, Redo, Cut, Copy, Paste, Select All, Back, Forward, Settings, Hide, Quit, Close Window, Minimize, Zoom, with the platforms' keys; spread into an app's table. Back and Forward are the mouse's buttons too ("The mouse's back and forward buttons"). Also Quick Look (`ShowQuickLook`, Space), which an app with a list of files handles in the list's scope, and its dismissal (`CloseQuickLook`, Escape), and Previous Page and Next Page (`PreviousPage`, `NextPage`, Page Up and Page Down), which the `QuickLook` component handles itself: a window that shows one needs the three in its table. |
| `useCommandRegistry(keymap, menus?)` | `hooks.ts` | The window's registry, made once. |
| `CommandWindow` | `commandWindow.tsx` | Puts the registry in context, sends it the window's keys while `isActive`, and publishes it to the core. |
| `CommandScope` | `commandScope.tsx` | A scope; `isDisabled` takes it and what is under it out of play, `isModal` makes it the only part of the window that commands reach, `isFocusScope` makes it a panel that keys and the menu bar reach only while it is current ("Focus scopes"). |
| `Find`, `Reload`, `ZoomIn`, `ZoomOut`, `ActualSize`, `ZoomToFit`, `ToggleSidebar`; `SHARED_SHORTCUTS`, `SHARED_ALTERNATES` | `standard.ts` | Commands that many apps have and not every app ("Shared commands", below). |
| `useCommandHandler(c, run, {isEnabled?, isChecked?, title?, isHidden?})` | `hooks.ts` | A handler in the nearest scope, for as long as the component is mounted. |
| `useCommand(c)` | `hooks.ts` | What a control needs. |
| `item`, `submenu`, `separator`, `role` | `menu.ts` | Menu trees. A role is named as an id's part is, in camelCase: `role("selectAll")`. |

## Shared commands

One definition each for what many apps have and not every app (T3165). An app that has one declares
it from the package and takes its key from `SHARED_SHORTCUTS`, one entry at a time. They are in
neither `STANDARD_COMMANDS` nor `STANDARD_SHORTCUTS`, so an app that spreads those gets none of their
keys; a table that names a command the app did not declare throws. No menu role names them.

| Command | Title | Key (`Mod` is Command or Control) |
| --- | --- | --- |
| `Find` (`edit.find`) | Find | `Mod+F` |
| `Reload` (`view.reload`) | Reload | `Mod+R` |
| `ZoomIn` (`view.zoomIn`) | Zoom In | `Mod++`, and `Mod+=` (`SHARED_ALTERNATES`) |
| `ZoomOut` (`view.zoomOut`) | Zoom Out | `Mod+-` |
| `ActualSize` (`view.actualSize`) | Actual Size | `Mod+0` |
| `ZoomToFit` (`view.zoomToFit`) | Zoom to Fit | none shared: the app binds it (Preview, `Mod+9`), as elsewhere `Mod+9` is the ninth tab |
| `ToggleSidebar` (`view.toggleSidebar`) | Show Sidebar | `Ctrl+Mod+S` with Command (`mac`), `Alt+Mod+S` with Control. Command-Option-S is the screen reader's switch (D478), which no app hears |

```ts
const KEYMAP = defineShortcuts([Find, Reload, ToggleSidebar], {
  "edit.find": SHARED_SHORTCUTS["edit.find"],
  "view.reload": SHARED_SHORTCUTS["view.reload"],
  "view.toggleSidebar": SHARED_SHORTCUTS["view.toggleSidebar"],
});
useCommandHandler(ToggleSidebar, toggle, { title: isShown ? t`Hide Sidebar` : t`Show Sidebar` });
```

**A title that follows a state** is its handler's `title`: the menu bar, `useCommand` and the
published document show it. A menu item's own `title` goes before it. Show Sidebar and Hide Sidebar
are one command so, and an app whose column is something else gives its own words (Show Note List).

## The notation

There is one shortcut notation and one parser in the framework: `parseStroke` in
`packages/commands/src/notation.ts`. The `Shortcut` component, the menus' `shortcut` field, the
tables and the `keys` prop all use it. `Mod` is the platform's command modifier: Command on macOS
and on our desktop, Control on Windows and Linux. `Ctrl` is Control on every platform, `Alt` is
Option, `Meta` is Command where `Mod` is, and elsewhere the Windows or Super key (it never matches there today). Keys are
named `A`–`Z`, digits, punctuation (`[`, `/`, `Mod++` for the plus key), `Up`, `Down`, `Left`,
`Right`, `Enter`, `Escape`, `Tab`, `Backspace`, `Delete`, `Home`, `End`, `PageUp`, `PageDown`,
`Space`, `F1`–`F24`. A stroke can also be written as an object, `{ key, modifiers, on, doesRepeat,
isPhysical }`, read through the same parser. A key held down acts again each time it repeats, a
chord too (`Mod+Z` goes on undoing), unless its stroke says `doesRepeat: false`. A sequence
(`Mod+K Mod+S`) is shown by `Shortcut` but cannot be bound (below, "Left out").
`shortcutOfKeys` writes the keys as another app's menu names them (`Control`, `Super`, `plus`) in this notation, to be
shown; one it does not know is `undefined`, and that row has no shortcut.

An entry's form decides its platforms: a string or a list is every platform; `{ default, mac }`
splits them; `"none"` is no key, and it is still an entry, so a command is never forgotten.

## Ids

A command's id is lower case and dotted, with camelCase inside a part (D220; the owner, on
2026-12-22: "lower case dotted is fine, but let's use camelCase for the other parts
file.newFolder"): `file.newFolder`, `go.enclosingFolder`, `edit.selectAll`, `window.bringAllToFront`.

- At least two parts. The first is the menu or area (`file`, `edit`, `view`, `go`, `window`,
  `help`, `app`), the rest name the command.
- Each part starts with a lower-case letter and holds only letters and digits: no hyphen, no
  underscore, no space.
- The type checker refuses another spelling where it can see the id (a string written in the
  call): its error names the rule. `command()` refuses it when the module loads, and its message
  gives the spelling to write: `kit: commands: "file.new-folder" is not a command id (D220: …):
  write "file.newFolder"`. An id the types cannot see (built at run time) is left to that check.
- A menu role is named the same way: `role("selectAll")`. A menu item's value keeps its own
  title after the id, in lower case with hyphens (`go.place:documents`), as checks read it.

## Scopes and handlers

- **The app.** Commands that have one implementation for the whole app (Quit, Settings, New
  Window, About) are declared like any other. Today their handlers are registered in each window's
  registry by the app's root component, which is enough for a one-window app. On macOS these must
  work with no window open: they belong in an app registry that lives with the process, not with a
  window, and that the shell's menu bar falls back to when no window of the app is key. That
  registry is not built (no app has more than one window yet); the types leave room for it
  (a handler has no window in its signature, and an id says nothing of where it is handled).
- **The window.** The registry's root scope is the window's. A handler registered directly under
  `CommandWindow` is the window's.
- **A part.** `CommandScope` marks a part: a note, a list. A scope can be disabled (no
  command reaches it or its descendants) or modal (while it is mounted and active, only it and
  what is under it are reached, by a key, a menu or a control inside it; the latest modal scope
  wins). "A dialog", below.
- **A search field.** `SearchField findCommand={Find}` handles the app's Find: the keyboard goes to
  the field with its words selected. It is off while the field is not drawn or is disabled; give no
  `findCommand` where it must not run for now. An app that hides its field handles Find itself and
  shows the field first.
- **A panel.** `CommandScope isFocusScope` marks a panel of a window with several, each of which
  can have the focus (a sidebar and a list, two lists side by side). Below.
- **A window that is not the key window.** Its registry keeps its handlers and keeps publishing its
  state (its menus are still right if the shell shows them), but it receives no keys:
  `CommandWindow` listens only while `isActive`, and the shell sends a key only to the key window.
  Its controls still run their commands on a click, as a control in a background window does on
  macOS.

## A dialog

An open `<Dialog>` takes the window's commands (T3058). It is a modal scope by itself, so an app
marks nothing and turns nothing off.

- **Off while it is open:** every command handled outside it, by key, by the menu bar (the desktop's
  too) and by a control. Their items and the buttons behind are drawn disabled. Close Window is one
  of them: its key and item do nothing where the app has no handler of its own.
- **What runs:** handlers registered by what is inside the dialog (`useCommandHandler` in a component
  that is one of its children). A handler in the component that renders the `<Dialog>` is outside it.
- **Not the window's,** so they go on: Quit (Command-Q too), Hide, Minimize and Zoom.
- **Its fields** keep Undo, Redo, Cut, Copy, Paste and Select All, by their keys and from the Edit
  menu, also where the app handles one of them itself.
- **As it confirms** the dialog is still open. `onConfirm` calls the work itself; `invoke()` of a
  command handled behind the dialog runs nothing.
- **Two dialogs:** the later one's commands only; as it goes, the first one's again.
- **Where it is rendered counts.** A `<Dialog>` outside its window's `<CommandWindow>` takes
  nothing: render it inside.

Checked by `dialog-commands.*` (`packages/components/test/dialog_commands.py`) and the registry's
tests. A `Popover`, a menu and `QuickLook` are not modal scopes.

## Focus scopes

The owner asked for them with the throw (D220, 2026-12-22): "Do we have a scope system to help
with that? (Same multi panel each with possible focus that [the reference app] has)". Two panels
of one window can each handle the same command (Delete, Select All, Copy), and the one the
person is working in runs it, from a key or from the menu bar, as in a native window with several
panels.

```tsx
<CommandScope name="drafts" isFocusScope className="grow">
  <DraftsHandlers />                       {/* useCommandHandler(Delete, …), (SelectAll, …) */}
  <List label="Drafts" items={drafts} shouldAutoFocus … />
</CommandScope>
<CommandScope name="archive" isFocusScope className="grow">
  <ArchiveHandlers />
  <List label="Archive" items={archive} … />
</CommandScope>
```

- **What it draws.** A focus scope draws one element around its children (a column, with no role)
  to hear the focus: the core's "focus within" event (`onFocusWithin`), never polling, nothing of
  the renderer's. `className` is that element's one adjustment in its parent's layout (`grow`).
  A scope without `isFocusScope` draws nothing, as before. It is fixed for the scope's life.
- **Its group.** A focus scope is grouped with the focus scopes whose nearest enclosing focus
  scope is the same, or the window. Panels inside a panel are a group of their own.
- **The current one.** In a group, the current focus scope is the one the focus is in, or was in
  last: when the focus goes to the toolbar, into a menu, to the menu bar or to nothing, the last
  panel stays current. Before the focus has entered any of a group, none is current.
- **From outside** (a key, the menu bar, the inspect interface), a handler is in play only when
  every focus scope above it is the current one of its group; then the deepest in play wins, as
  for any scope. So two panels that each handle Delete are not a conflict. Two handlers in one
  focus scope, and two plain scopes at one depth, still are.
- **From a control,** the focus does not matter: a button or a context menu in a panel runs that
  panel's command, whichever panel is current (a click on a control in a background window does
  the same).
- **With disabled and modal scopes.** A disabled scope is out of play whatever the focus. If the
  current panel is disabled, none of its group is in play: the focus is there, and its neighbor
  is not chosen instead. A modal scope (a dialog) works as before: only what is inside it is
  reached, wherever in the panels it is rendered, and focus scopes inside a dialog work the same way.
- **The menu bar** is resolved from outside, so when the focus moves to another panel the
  registry changes, and the bar's items (enabled, checked) and the published document follow the
  panel now current. The document's `focus` names the current focus scopes from the window down
  (`["archive"]`).
- **The first panel.** A window names the panel it starts in by giving that panel's list the focus
  at start (`shouldAutoFocus` on `List` or `Table`), as a native window names its first responder;
  until the focus enters a panel, no panel is current. The focus is given as the window is shown,
  so the panel is current one event after the first commit, not in it. A window that opens
  behind another, without the keyboard, takes the focus in itself all the same, so its panel is
  current and its menu is right when it becomes the key window (`commands.inactive-window-panel-current`).
  In the canvas an entry is a preview and its list does not take the focus by itself: the
  Focus scopes page's example acts on no panel until a click.
- **The proof.** The registry's rules in `test/registry.test.mjs`; the canvas's Focus scopes
  page (`apps/canvas/examples/tsx/panelCommands.tsx`) driven with real keys and the menu bar by
  `apps/canvas/test/commands.py` (part `commands`).

## Names that change

One command can do what is next to be done, and its rows say which: Terminal's Command-W is Close
Pane, Close Tab or Close Window. Its handler says the name, `useCommandHandler(Close, run, { title })`,
in every menu, in `useCommand(c).title` and in what is published; an item's own `title` goes first.
Titles are compared as written, so a `t` in the component will do as well as a constant.

`isHidden` leaves the handler's rows out of every menu; its keys still act, and it is listed among the
published commands. It is for one case: another row says the same here, as Close Window does when the
window is all that is left to close. A command that cannot run is drawn disabled and stays (D63). An
item left out keeps its number. A command with one handler keeps its name and stays out while that
handler is out of reach, so that no row comes or goes under a dialog.

## Resolution

From a **control** (`useCommand`, `CommandMenu`, `CommandContextMenu`), the registry walks up from
the control's scope, no further than a modal scope, and takes the first scope that has an enabled handler. A disabled handler
still **claims** the command: the walk stops there, the control is disabled, and nothing further up
runs. So a list that knows "Copy is not possible now" is not overridden by the window's Copy.

From **outside** (a key, the menu bar, the inspect interface), the deepest scope in play with a
handler wins. In play means: not under a disabled scope, not detached, inside the latest modal
scope if there is one, and under no focus scope that is not the current one of its group.

**Two enabled handlers at the same depth** (or two in one scope) is a fault in the app (D220; the
owner: "Yes let's throw in dev"):

- **When it is found.** `CommandWindow` looks for conflicts each time the registry changes, as it
  draws again, which React does once the commit that changed the registry is done: never in the
  middle of a commit. A panel swapped for another in one commit, two handlers whose enabled states
  trade places in one commit (whatever the order of their effects), a list re-keyed and a
  strict-mode double mount are not conflicts (`test/react.test.mjs`).
- **In a development build** it is reported (the inspect document's `errors`), then thrown from
  `CommandWindow`'s render: the app fails at once (or the canvas's entry, under its boundary),
  with a message naming the command and the scopes. A development build is one whose
  `process.env.NODE_ENV` is not `"production"`: the one switch the framework has, which
  `kit-react build` sets for a release (and the style package and the reconciler read).
- **In a release build** it is logged once while it lasts (`console.error`), kept in the inspect
  document's `errors`, nothing runs, and the command is drawn disabled: a person is never stopped
  by it.

A command with no handler at all is not enabled, and its item is drawn **disabled, never hidden**
(D63), roles included.

## The field with the focus

Undo, Redo, Cut, Copy, Paste and Select All are a text field's own. While a field has the focus they
are the field's, from a menu as from their keys (T1094). An app registers nothing for it.

- **From the menu bar**, as from a key, the field goes before every handler of the app. So Edit > Copy
  copies what is selected in the field, also where the window or a panel has a Copy of its own.
- **From a menu inside the interface** (`CommandMenu`, `CommandContextMenu`), the walk up from the
  menu's scope comes to the field just before the window's own scope. A list's context menu copies the
  list's rows; a menu in a toolbar edits the field.
- **Enabled** when the field can do it: Undo and Redo with a step to take back or to do again, Cut and
  Copy with something selected, Select All with some text, Paste always, whatever the clipboard holds.
  A secure field gives no Copy and no Cut, and keeps no step to undo. When the field cannot, the item
  is disabled: the app's own handler does not run in its place.
- **A web page** with the focus is such a field too (docs/web-view.md, "Copy, cut and paste"): all six
  are enabled, as what it has selected is not known to the app.
- **The focus.** A menu has it while it is open, and the field the menu opened over keeps its edits.
  The field has the focus again when the menu closes, with its caret and its selection, unless the
  command moved the focus. A press on what opens a menu, or in a submenu, does not take the focus.
- **The caret.** After an edit a multi-line field scrolls to its caret, as after a key. A page around
  the field is not scrolled, which a key does too.
- **Not from a button.** `CommandButton`, `CommandIconButton` and `useCommand` run the app's handlers
  only: a press on a button takes the focus, so the field has it no more.
- **How.** The core tells which field has the focus and what it can do when either changes (`edits`),
  and does an edit when asked (`ed`; [protocol.md](protocol.md)). An app that needs this without the
  commands reads `addFieldListener` of `@rouge-kit/react`.

Checked by `edit-menu.*` (`packages/components/test/edit_menu.py`), on Linux and on macOS.

## A context menu's opening, and an element that takes the press

`CommandContextMenu` has ContextMenu's `onOpenChange`: `true` as the menu opens, `false` as it closes,
and `false` once as it mounts.

An element inside may take a secondary press itself, as a terminal does when its program asked for
the mouse (terminal.md, "A context menu over a terminal"). Then the menus around it are not told of
the press. It says so in the backend, as the press comes up (`signals::take_secondary`,
`crates/backend-rune`), and only for a press it really passed on; the menu key and assistive
technology are no press, and always open the menu.

## Keys

How a key reaches the registry:

1. The renderer gives the key to the focused element first. A focused text field keeps what
   editing needs: printable characters, the editing keys (arrows, Home, End, Backspace, Delete,
   Return, Tab), and the edit chords it implements: Select All, Undo and Redo (`Mod+Z`,
   `Mod+Shift+Z`, and `Mod+Y` outside macOS), Cut, Copy and Paste, and Bold, Italic, Underline in rich
   text. It keeps these also when it can do nothing with them (Copy with nothing selected). Every other
   Command or Control chord goes on. This is the macOS rule (a field's editor answers the keys it
   understands and the rest go to the menu bar), and it is the renderer's own behaviour today; we did
   not change it. Outside macOS, Alt with an arrow is one of the editing keys (it moves by a word), so
   `Alt+Left` goes Back only when no field has the focus.
2. An element with a `keys` prop (a list, a table, a sidebar) claims the keys it names, and **only
   the chords it names** (`Mod+a`, not `a` with any modifiers). Before T094, a focused list took
   its keys with every modifier, so Command-Up in a focused sidebar moved the sidebar's selection
   instead of going to the enclosing folder; `props::claims_key` in the core now decides, and the
   check `files.commands-mod-up-in-sidebar` proves it.
   - **Space** is a case of its own: the renderer keeps it for pressing the focused control, and
     drops it when that element has no press and does not claim it. So a list and a table claim
     Space, give it to type-select while a name is being typed (within a second of its last
     letter), and otherwise hand it on to the window with `passKey`, where it reaches the commands
     (Quick Look). A focused element of an app's own that should let Space through does the same.
   - **Page Up and Page Down** in a list or a table go to the window's commands first, and scroll the
     list when none ran: `passKey` returns whether one did. So a PDF shown over a list turns its pages.
3. What no element used, and the default button did not take (Return; the renderer presses it between
   the two), is the window's `key` event. The element that has the focus is asked of it first
   (`onUnusedKey`): so a list, a table or a sidebar with no row chosen takes Return only where there
   is no default button to press (T3071). From a popup's surface, which has no window-level keys, only a
   Return with no default button in the popup is told, to the element inside the popup that has the focus and no further.
   Otherwise `CommandWindow` gives the key to the registry:
   every binding whose stroke matches and whose command has a handler is collected; one is run and
   the key is consumed; more than one is a `key-conflict` error and nothing runs; none, and the key
   goes on to the app's other listeners.

**A web page takes a key first**, and gives back to step 3 what it did not use. It never takes the strokes of
Close Window, Quit and the commands that `CommandWindow` names in `keptFromPages`, and while it does not answer it
leaves Reload, Stop, Back and Forward too: the published document lists both (`kept` and `silent`, each stroke
with the keys it may type and its modifiers, while its command can run). The rules are in
[web-view.md](web-view.md#keys-over-a-page).

**Matching.** A stroke matches when its modifiers match exactly (Shift on a letter must match;
on a character typed with Shift, such as `?` or `{`, Shift is not counted), and its key matches
the key as typed. `Mod` is Command on macOS and Control elsewhere; on macOS, `Ctrl` is the
Control key and is distinct.

**Other layouts.** With `Mod` held, a key that types a character outside ASCII is the US layout's key
in its place, so `Mod+[` works on a German keyboard. On a layout without Latin letters (Russian, Greek,
Hebrew, Arabic; 230 of the system's 594 layouts and variants) every key is, whatever it types, and with Control held too (T1797): `Mod+Q`
is the key in Q's place, which types a semicolon in Greek. What is typed without `Mod` or Control
is never changed, nor what AltGr types. Behaviour `place-keys`. On macOS the system does the same.

**What still reaches commands while a field has focus:** every Command or Control chord the
field does not keep (step 1). So in the search field, `Mod+[` goes Back and `Mod+Shift+N` makes a
new folder; `Mod+C` with text selected copies the text, and with nothing selected does nothing.
Plain keys, Shift and Option with a letter, and the editing keys never reach commands from a field.
The check `files.commands-chord-from-field` proves the `Mod+[` case.

**Consumption.** A key reaches the app's JavaScript on its own thread, after the renderer has
already decided what to do with it, so the registry cannot tell the renderer "not consumed, go on".
Today nothing is lost by that: the renderer does nothing with a key no element took. When a
platform needs it (a key that should reach the system when the app does not use it), the backend
can consume exactly the keys that match a published binding, from the `cm` document, without
asking the app.

## The mouse's back and forward buttons

An app that handles the standard `Back` and `Forward` gets the mouse's two side buttons with them
(T548): `useCommandHandler(Back, …, { isEnabled: canGoBack })` answers `Mod+[`, the menu item, a
button of the app's and the mouse's back button. With `STANDARD_ALTERNATES` in the table, `Alt+Left`
and `Alt+Right` run them too outside macOS.

- The command runs as the button goes down, from outside, as for a key: the deepest scope in play
  wins, and a dialog's scope keeps it from the window behind.
- Where the pointer is in the window does not matter, nor does which element has the focus.
- Nothing runs while another button's press is held (a drag), nor with a menu or a popover open.
- They are not strokes: no entry of the shortcut table names them, and an app cannot give them to
  another command. A window whose table has no `go.back` does nothing with them.
- An app that declares a command of its own with the id `go.back` gets the button too. It should use
  the standard one, and must once it spreads `STANDARD_COMMANDS`: an id is declared once.

A sideways swipe on a touchpad is not one of them yet. On macOS the system's own swipe between pages,
where the person has turned it on for three fingers, comes to an app as these buttons.

Checked by `back-forward.*` in the behaviour suite, and on macOS (`packages/components/test/back_forward.py`).

## Inputs

A command declared with an input (`input: input<{ readonly color: string }>()`) runs only with
one, so its handler gets the input typed and required: `useCommandHandler(SetColor, (to) =>
setColor(to.color))`. The types make every way of running it without one impossible:

- a key: its table entry must be `"none"`, and it may have no alternate (the type of its entry is
  `"none"`; `defineShortcuts` also throws when the module loads);
- a menu: `item(SetColor)` does not type-check; `item(SetColor, { input: { color: "red" }, title:
  "Red" })` does;
- a control: `useCommand(SetColor).invoke()` does not type-check, `invoke({ color: "red" })` does;
  `CommandButton` and `CommandIconButton` take only commands without an input (a button for an
  input command is a control of one's own over `useCommand`);
- a role is never a command with an input.

What gets around the types (plain JavaScript, a cast) is caught at run time: the registry runs
nothing and reports a `missing-input` error, which the inspect report lists.

## Controls and menus

- `CommandButton` and `CommandIconButton` read the command (`useCommand`): their label is its
  title, they are disabled while it cannot run from where they are, the icon button is checked
  when its handler says so, and its tooltip shows the title and the shortcut.
- A control of one's own uses `useCommand` the same way (Files' Back and Forward are two
  `IconButton`s in `JoinedButtons`, each reading its command).
- `CommandMenu` and `CommandContextMenu` take a tree and draw it with `Menu` and `ContextMenu`,
  resolved from their own scope. `CommandMenuBar` draws a registry's menus with `MenuBar`, resolved
  from outside, as keys are. The look of every menu is unchanged; only the entries come from the
  registry (`command-menu.ts`).
- An item's value in a drawn menu is readable: the command's id, with the item's own title when it
  has one (`go.place:downloads`); a submenu's is `menu:<title>`. Checks name rows by it.
- An item that destroys something says so where it is put in the menu, `item(DeleteConversation,
  { isDestructive: true })`, and is drawn in the danger color, as an entry of `Menu` with
  `isDestructive` is. The publication carries it.
- **Roles.** `role("copy")` is the platform's item for an edit or window action (Undo, Redo, Cut,
  Copy, Paste, Select All, Settings, Hide, Quit, Close, Minimize, Zoom). It runs its standard
  command where something handles it: the text field with the focus for the six edits (above), or a
  handler of the app's. Where nothing does, it is drawn disabled (D63). A disabled handler still claims
  a role.
- **Quit and Close Window** do what the platform does (T858): `role("quit")` asks the app to quit and
  `role("close")` closes its window, from a menu, and by their keys where the window's menu bar has the
  role. In an app that runs without a window, `role("quit")` closes its windows and the app stays.
- **Command-Q** asks an app to quit from every ordinary window on our desktop, as on a Mac (T3030), also
  where no menu has the role and with no `<CommandWindow>`; in an app without a window it closes the
  windows (T2754). An app keeps the key for itself by binding it to a command of its own, by giving Quit
  other keys or `"none"`, by handling Quit itself, or with a key listener that says it took it. Never in a
  piece of the desktop, nor in a dialog over another program's window.
- **A menu of the bar that holds only Quit** is not given to the desktop's bar (T3030), which has Quit
  under the app's name. The app declares its menus as before; with one item more the menu is there. In the canvas
  they stay disabled: the window there is the canvas's.

## The platforms

- **macOS.** `Mod` is Command. The menu bar is the system's. Today a kit app on macOS draws its
  menus in the window (as the prototypes do), from the same tree; giving the tree to the system's
  menu bar is the backend's work for D80 and is not built. App commands must work with no window
  open (above).
- **Windows and Linux.** `Mod` is Control; `Meta` never matches. Where `{ default, mac }` differs,
  the default applies (Redo is also `Ctrl+Y`, Settings has no key). The menus are drawn in the
  window, under the title bar.
- **Our desktop** follows the classic macOS guidelines (D63): `Mod` is Command, which is the logo
  key, the macOS entries apply, and Control is a key of its own, as on a Mac. A text field takes the
  Mac's set of keys. An app learns that it is on our desktop from `XDG_CURRENT_DESKTOP` (the value
  `Rouge`), read once by the native module, which tells the renderer and JavaScript
  (`isCommandLogo`), and which is there before an app's modules load.
  An app that declares `kit.hasSettings` has its Settings command and Command-comma open its page in
  the system's Settings where it handles neither and none of its modal scopes is open; the key is
  there only where Command is the shortcut key (D578; `packages/apps/README.md`).
  An app written in Rust sets `WindowSpec::is_command_logo` from
  `is_command_logo`; there is none yet. Option (Alt) with a letter types nothing, as there are no
  characters of Option's own here, and AltGr types as before. Elsewhere on Linux nothing changes. On every platform a letter pressed with the
  logo key types nothing. The shell's global menu bar (D80) draws the key window's menus. The desktop
  prototype does this now for Files and Messages: it makes each app's registry, gives it to its
  window, and draws `CommandMenuBar` from it in the global bar, so the bar, the window's keys and the
  window's own menu row all come from that app's `commands.ts`. For the real shell, each
  window's menus are on the session bus, which answers the desktop's own menu bar and launcher and nobody else
  ([the design](proposals/app-commands-on-the-desktop.md)). An app does nothing for that, and one in a sandbox
  neither: its package asks to see the desktop's reader of menus (D489, T2981).
  The launcher finds the commands in them (T741). An app made with Qt or Electron keeps its menus in its own window for
  now, so the launcher finds that app and none of its commands.
- **The person's choice on our desktop** (D257): Command, which is the default, or Control, said by
  the settings portal (`com.rougeos.desktop.keyboard`, `shortcut-key`: `command` or `control`; any
  other word changes nothing). The renderer's portal worker reads and follows it, so a start waits
  for nothing: until the answer, the key is Command. A change holds while the app runs: keys, `Shortcut`,
  menu rows, the published list and `isCommandLogo` all say the new one (`useIsCommandLogo`, or
  `subscribeCommandLogo` outside a component). A string that an app formatted once and kept, at the
  top of a module or in state, stays as it was: format a shortcut as it is drawn, or draw
  `Shortcut`. A portal that answers the first read after more than 10 s is heard at the next change
  only. A portal that goes and comes back is followed again, but a change made while it was
  gone is heard only at the next one, as for light and dark.

## The global menu bar (D80), and a window without one

The registry publishes a document to the core in the same batch as the commit that changed it
(`native.publishCommands`, the `cm` operation). It holds the menus as drawn, with each item's
state. That document is what the shell's menu bar reads (D80), and what a window without a
global bar draws in the window.

**Each menu, submenu, separator and item has a number** in that document. It keeps it while its window is
there, whatever its title, its state or the language, and no number is given twice while the app runs. So a
press on a menu read long ago runs the same item or nothing.

The bar of our desktop shows the menus of the window in front after its app's name (T2369). It has their titles, and
asks for what is in one as the person opens it, so an app's `isEnabled` and `isChecked` are drawn as they are then, and
as they change while it is open. An item that is chosen runs in the window that it was shown for, once that has the
keyboard again, or nowhere. An app does nothing for it but give its menus to `useCommandRegistry`.

The core runs an item by its number, with the `menuitem` event ([protocol.md](protocol.md)). `CommandWindow`
hears it and the registry runs the item as its key would (`runMenuItem`): from outside any scope, and nothing
where it is disabled, behind a dialog or gone. The desktop's bar and launcher send it over the session bus
([the design](proposals/app-commands-on-the-desktop.md)), and so does the inspect interface's `menuitem` request; the
desktop prototype calls the registry directly.

## What the inspect interface reports

`{"op":"commands"}` answers the window's last published document (or `null`), in an app of several
windows that of the one named with `"surface"`, or else of the one used last:

```json
{
  "platform": "other",
  "focus": ["archive"],
  "commands": [
    { "id": "file.newFolder", "title": "New Folder", "shortcuts": ["Shift+Mod+N"],
      "isEnabled": true, "isClaimed": true, "handlers": 1, "hasConflict": false }
  ],
  "menus": [ { "number": 1, "title": "File", "items": [ { "number": 2, … a resolved item … } ] } ],
  "errors": [ { "kind": "conflict", "id": "edit.copy", "message": "…" } ]
}
```

So a check or an agent can ask which command a shortcut runs, whether it can run, and press it,
without reading the code: `files.commands-inspect-then-press` does exactly that.

## Rust

What exists today in the Rust interface is `tiwi!` (in `crates/kit-macros`) and the core
(`crates/core`): the tree, the protocol, the inspect interface, and now `claims_key` and the
`commands` document. There is no Rust runtime yet: no components, state, hooks, windows or menus
(`crates/kit` is a README). So everything in the Rust example below and on the canvas page is
**proposed**, except its `tiwi!` block, which the workflow compiles and compares with the TSX's.

```rust
static NEW_NOTE: Command = command("file.newNote", "New Note");
static TOGGLE_STAR: Command = command("note.toggleStar", "Star");
static SET_COLOR: Command<Color> = command("note.setColor", "Color").input::<Color>();

fn keymap() -> Keymap {
    shortcuts![                                   // a macro: a missing command fails the build
        NEW_NOTE => "Mod+N",
        TOGGLE_STAR => { default: "Mod+Shift+S", mac: "Mod+Ctrl+S" },
        SET_COLOR => none,
    ]
}

fn note() -> Element {
    use_command_handler(&TOGGLE_STAR, move |_| star()).is_checked(is_starred);
    CommandScope::new("note")
        .child(CommandButton::new(&NEW_NOTE))
        .child(CommandContextMenu::new("Note", vec![item(&TOGGLE_STAR)]).child(body()))
        .into()
}
```

The full proposed file is `apps/canvas/examples/rust-proposed/commands.rs.txt`. The registry's
rules are plain data and logic, so the plan is to move them into the core (Rust) when the Rust
runtime exists, with the TSX package calling it, rather than to write them twice.

## Left out, and what each would take

- **Key-up bindings.** The window's `key` event is sent on key down only; a key-up binding never
  matches. It needs a key-up event from the backend (the renderer has it) and a flag in the event.
- **Physical keys.** `isPhysical` is accepted and not used: the key arrives as typed, but for what
  "Other layouts" says above. It needs the physical key code in the event.
- **Sequences** (`Mod+K Mod+S`): shown, not bound. It needs a pending-stroke state in the registry.
- **Copy of text selected outside a field** (`select-text`) from a menu: its key copies it,
  the menu's Copy does not know of it. The core would tell of that selection as it does of a field.
- **A text field's own context menu** on Linux: an app puts a `CommandContextMenu` around the field.
- **An app registry** for commands with no window (above), and the **multi-window** routing of
  keys and the menu bar between registries.
- **The agent interface** to an app's commands (listing and running them from outside): the
  inspect report is its read half; the run half is not built.
- **Customized shortcuts** (a user's own table): the keymap is one object, so it can be replaced,
  but nothing reads a user's table.

## The owner's choices (D220)

The owner answered the three open points on 2026-12-22, in the Tasks app: "1. Shortcuts separate
from declarations: yes. 2. Yes let's throw in dev. Do we have a scope system to help with that?
(Same multi panel each with possible focus that [the reference app] has). 3. lower case dotted is
fine, but let's use camelCase for the other parts file.newFolder." The record is
[decisions/D220](../../decisions/D220-the-command-system-shortcuts-apart-conflicts-throw-in-development-camelcase-ids.md).

1. **Shortcuts in one table apart from the declarations**, keyed by id, the type checker naming a
   command with no entry: as built ("What a developer writes").
2. **Two enabled handlers at one depth throw in a development build**; in a release they are
   logged, nothing runs and the command is drawn disabled ("Resolution"). The scope system the
   owner asked about is the focus scope ("Focus scopes"), built with it, so that two panels
   handling one command are not a conflict.
3. **Ids are lower case and dotted, with camelCase inside a part**: `file.newFolder` ("Ids"). The
   menu roles follow the same spelling (`role("selectAll")`), so that every name a developer
   writes in the command system has one rule (the coordinator, 2026-12-22).

A command menu's trigger and a command menu bar's titles are written as `Menu`'s and `MenuBar`'s:
an ordinary button, which takes the press that opens the menu from the menu by itself through the
pressable context (`trigger={<Button>Color</Button>}`; D212, docs/component-style.md, "Props").
