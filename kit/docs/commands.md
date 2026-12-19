# Commands

How an app on the framework says what it can do, once, and gets its shortcuts, its menu bar,
its context menus and its command buttons from that one declaration (T094). The code is
`packages/commands` (`@rouge-kit/commands`), the controls in `packages/components`
(`CommandButton`, `CommandIconButton`, `CommandMenu`, `CommandContextMenu`, `CommandMenuBar`),
and the core's part in `crates/core` (the `cm` operation, the `commands` request, and
`props::claims_key`). The Files prototype is the first app on it (`apps/prototypes/files`), and
the canvas has a code example page, "Commands", with the TSX and the Rust side by side.

What is decided here is the design as built and as the coordinator approved its outline; the
choices left to the owner are at the end. Spec 13 carries what is decided.

## The model in one paragraph

A **command** is a declaration: a dotted id, a title, and optionally the type of its input. A
**shortcut table** gives every command its keys, per platform. A **handler** is registered by a
hook in a **scope**, with whether it can run now (`isEnabled`) and whether it is checked. Scopes
form a tree that follows the React tree: the window at the root, then whatever the app marks (a
note, a sidebar, a dialog). There is one **registry** per window. A control runs its command from
its own scope up; a key or the menu bar runs it from outside, where the deepest active scope with
an enabled handler wins. Menus are data: trees of commands, submenus, separators and roles.

## What a developer writes (TSX)

Three commands, the table, the menus:

```tsx
import { command, defineShortcuts, input, item, separator, submenu, type MenuBarMenu, type MenuItem } from "@rouge-kit/commands";

const NewNote = command("file.new-note", { title: "New Note" });
const ToggleStar = command("note.toggle-star", { title: "Star" });
const SetColor = command("note.set-color", { title: "Color", input: input<{ readonly color: string }>() });

// Every command has an entry, or the type checker names the one missing.
const KEYMAP = defineShortcuts([NewNote, ToggleStar, SetColor], {
  "file.new-note": "Mod+N",
  "note.toggle-star": { default: "Mod+Shift+S", mac: "Mod+Ctrl+S" },
  "note.set-color": "none",          // it takes an input: a key cannot give one
});
// Alternates, when a command has more than one key, are an optional third argument:
// defineShortcuts(commands, table, { "file.open": "Mod+Down" }).

const COLORS: MenuItem[] = [
  item(SetColor, { input: { color: "red" }, title: "Red" }),
  item(SetColor, { input: { color: "blue" }, title: "Blue" }),
];
const MENUS: MenuBarMenu[] = [
  { title: "File", items: [item(NewNote)] },
  { title: "Note", items: [item(ToggleStar), separator, submenu("Color", COLORS)] },
];
```

A window, a scope, handlers, a command button, a menu, a menu bar and a context menu:

```tsx
export const Notes: FC = () => {
  const registry = useCommandRegistry(KEYMAP, MENUS);
  return (
    <CommandWindow registry={registry}>
      <CommandMenuBar registry={registry} testID="bar" title={(m, props) => <Button {...props}>{m.title}</Button>} />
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
      <CommandMenu label="Color" items={COLORS} trigger={(props) => <Button {...props}>Color</Button>} />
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

A control of one's own reads a command through one hook: `useCommand(c)` gives `title`,
`shortcut` (in the notation, for `Shortcut` and tooltips), `isEnabled`, `isChecked` and
`invoke(input?)`, all as seen from the control's scope. The complete, running version is the
canvas page (`apps/canvas/examples/tsx/noteCommands.tsx`).

The names, in one place:

| Piece | Where | What it is |
| --- | --- | --- |
| `command(id, {title, input?})` | `command.ts` | A declaration. The id is lower case, dotted, at least two parts (`file.new-folder`); a bad id or an empty title throws when the module loads. |
| `input<T>()` | `command.ts` | Types a command's input; nothing at run time. |
| `defineShortcuts(commands, table, alternates?)` | `shortcuts.ts` | The keymap. The table is a full record of the ids (the types require every command), the alternates, optional, a partial one. A command with an input must have `"none"` in both. It throws on a key given to a command with an input, on a duplicate or unknown id, a missing entry, a stroke it cannot read. |
| `STANDARD_COMMANDS`, `STANDARD_SHORTCUTS`, `STANDARD_ALTERNATES` | `standard.ts` | Undo, Redo, Cut, Copy, Paste, Select All, Settings, Hide, Quit, Close Window, Minimize, Zoom, with the platforms' keys; spread into an app's table. |
| `useCommandRegistry(keymap, menus?)` | `hooks.ts` | The window's registry, made once. |
| `CommandWindow` | `commandWindow.tsx` | Puts the registry in context, sends it the window's keys while `isActive`, and publishes it to the core. |
| `CommandScope` | `commandScope.tsx` | A scope; `isDisabled` takes it and what is under it out of play, `isModal` makes it the only part of the window that commands reach. |
| `useCommandHandler(c, run, {isEnabled?, isChecked?})` | `hooks.ts` | A handler in the nearest scope, for as long as the component is mounted. |
| `useCommand(c)` | `hooks.ts` | What a control needs. |
| `item`, `submenu`, `separator`, `role` | `menu.ts` | Menu trees. |

## The notation

There is one shortcut notation and one parser in the framework: `parseStroke` in
`packages/commands/src/notation.ts`. The `Shortcut` component, the menus' `shortcut` field, the
tables and the `keys` prop all use it. `Mod` is the platform's command modifier: Command on macOS
and on our desktop, Control on Windows and Linux. `Ctrl` is Control on every platform, `Alt` is
Option, `Meta` is the Windows or Super key (it never matches outside macOS today). Keys are
named `A`–`Z`, digits, punctuation (`[`, `/`, `Mod++` for the plus key), `Up`, `Down`, `Left`,
`Right`, `Enter`, `Escape`, `Tab`, `Backspace`, `Delete`, `Home`, `End`, `PageUp`, `PageDown`,
`Space`, `F1`–`F24`. A stroke can also be written as an object, `{ key, modifiers, on, doesRepeat,
isPhysical }`, read through the same parser. A sequence (`Mod+K Mod+S`) is shown by `Shortcut` but
cannot be bound (below, "Left out").

An entry's form decides its platforms: a string or a list is every platform; `{ default, mac }`
splits them; `"none"` is no key, and it is still an entry, so a command is never forgotten.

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
- **A part.** `CommandScope` marks a part: a note, a list, a dialog. A scope can be disabled (no
  command reaches it or its descendants) or modal (while it is mounted and active, only it and
  what is under it are reached; the latest modal scope wins). The focused part is a scope the app
  enables from focus (Files does not need it yet); a core event "focus within this node" would let
  `CommandScope` follow focus by itself, and is proposed, not built.
- **A window that is not the key window.** Its registry keeps its handlers and keeps publishing its
  state (its menus are still right if the shell shows them), but it receives no keys:
  `CommandWindow` listens only while `isActive`, and the shell sends a key only to the key window.
  Its controls still run their commands on a click, as a control in a background window does on
  macOS.

## Resolution

From a **control** (`useCommand`, `CommandMenu`, `CommandContextMenu`), the registry walks up from
the control's scope and takes the first scope that has an enabled handler. A disabled handler
still **claims** the command: the walk stops there, the control is disabled, and nothing further up
runs. So a list that knows "Copy is not possible now" is not overridden by the window's Copy.

From **outside** (a key, the menu bar, the inspect interface), the deepest reachable scope with a
handler wins. Reachable means: not under a disabled scope, not detached, and inside the latest
modal scope if there is one.

**Two enabled handlers at the same depth** (or two in one scope) is a fault in the app: nothing
runs, and the registry reports a `conflict` error. Today it logs it (`console.error`), keeps it in
the inspect document's `errors`, and the command shows as not enabled. Whether it should throw in
a development build is the owner's choice below.

A command with no handler at all is not enabled, and its item is drawn **disabled, never hidden**
(D63), roles included.

## Keys

How a key reaches the registry:

1. The renderer gives the key to the focused element first. A focused text field keeps what
   editing needs: printable characters, the editing keys (arrows, Home, End, Backspace, Delete,
   Return, Tab), and the edit chords it implements: Select All, Undo and Redo (`Mod+Z`,
   `Mod+Shift+Z`, and `Mod+Y` outside macOS), Cut and Copy when there is a selection, Paste, and
   Bold, Italic, Underline in rich text. Every other Command or Control chord goes on. This is the
   macOS rule (a field's editor answers the keys it understands and the rest go to the menu bar),
   and it is the renderer's own behaviour today; we did not change it.
2. An element with a `keys` prop (a list, a table, a sidebar) claims the keys it names, and **only
   the chords it names** (`Mod+a`, not `a` with any modifiers). Before T094, a focused list took
   its keys with every modifier, so Command-Up in a focused sidebar moved the sidebar's selection
   instead of going to the enclosing folder; `props::claims_key` in the core now decides, and the
   check `files.commands-mod-up-in-sidebar` proves it.
3. What no element used is the window's `key` event. `CommandWindow` gives it to the registry:
   every binding whose stroke matches and whose command has a handler is collected; one is run and
   the key is consumed; more than one is a `key-conflict` error and nothing runs; none, and the key
   goes on to the app's other listeners.

**Matching.** A stroke matches when its modifiers match exactly (Shift on a letter must match;
on a character typed with Shift, such as `?` or `{`, Shift is not counted), and its key matches
the key as typed or, with Command held, the key on the US layout (so `Mod+[` works whatever the
layout makes of it). `Mod` is Command on macOS and Control elsewhere; on macOS, `Ctrl` is the
Control key and is distinct.

**What still reaches commands while a field has focus:** every Command or Control chord the
field does not keep (step 1). So in the search field, `Mod+[` goes Back and `Mod+Shift+N` makes a
new folder; `Mod+C` with text selected copies the text, and with nothing selected goes to the window's
Copy. Plain keys, Shift and Option with a letter, and the editing keys never reach commands from
a field. The check `files.commands-chord-from-field` proves the `Mod+[` case.

**Consumption.** A key reaches the app's JavaScript on its own thread, after the renderer has
already decided what to do with it, so the registry cannot tell the renderer "not consumed, go on".
Today nothing is lost by that: the renderer does nothing with a key no element took. When a
platform needs it (a key that should reach the system when the app does not use it), the backend
can consume exactly the keys that match a published binding, from the `cm` document, without
asking the app.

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
- **Roles.** `role("copy")` is the platform's item for an edit or window action (Undo, Redo, Cut,
  Copy, Paste, Select All, Settings, Hide, Quit, Close, Minimize, Zoom). It runs its standard
  command where something handles it. Where nothing does, the role stands in: it is drawn disabled
  in our menus (D63), and its key still reaches a focused field, which handles the edit chords
  itself (step 1). A disabled handler still claims a role. A role cannot yet ask the focused field
  to copy from a menu click: that needs an `edit` request in the protocol ("Left out").

## The platforms

- **macOS.** `Mod` is Command. The menu bar is the system's. Today a kit app on macOS draws its
  menus in the window (as the prototypes do), from the same tree; giving the tree to the system's
  menu bar is the backend's work for D80 and is not built. App commands must work with no window
  open (above).
- **Windows and Linux.** `Mod` is Control; `Meta` never matches. Where `{ default, mac }` differs,
  the default applies (Redo is also `Ctrl+Y`, Settings has no key). The menus are drawn in the
  window, under the title bar (T083's fallback).
- **Our desktop** follows the classic macOS guidelines (D63): `Mod` is Command, the macOS entries
  apply, and the shell's global menu bar (D80) draws the key window's menus. The desktop prototype
  does this now for Files: it makes Files' registry, gives it to the window, and draws
  `CommandMenuBar` from it in the global bar, so the bar, the window's keys and the window's own
  menu row all come from `files/commands.ts`. The real shell will read the same `cm` document from
  the core instead of sharing a JavaScript object.

## The global menu bar (D80) and the fallback (T083)

The registry publishes a document to the core in the same batch as the commit that changed it
(`native.publishCommands`, the `cm` operation). It holds the menus as drawn, with each item's
state. That document is what the shell's menu bar will read (D80), and what a window without a
global bar draws in the window (T083). The shell runs an item by its value; the request for that
is the next step of D80 and is not built (the desktop prototype calls the registry directly).

## What the inspect interface reports

`{"op":"commands"}` answers the window's last published document (or `null`):

```json
{
  "platform": "other",
  "commands": [
    { "id": "file.new-folder", "title": "New Folder", "shortcuts": ["Shift+Mod+N"],
      "isEnabled": true, "isClaimed": true, "handlers": 1, "hasConflict": false }
  ],
  "menus": [ { "title": "File", "items": [ … resolved items … ] } ],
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
static NEW_NOTE: Command = command("file.new-note", "New Note");
static TOGGLE_STAR: Command = command("note.toggle-star", "Star");
static SET_COLOR: Command<Color> = command("note.set-color", "Color").input::<Color>();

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
- **Repeat.** The event does not say whether a key is a repeat, so `doesRepeat: false` cannot be
  honoured (every press counts). It needs the repeat bit in the `key` event.
- **Physical keys.** `isPhysical` is accepted and not used: with Command held the key already
  arrives as the US physical character; without it, it arrives as typed. It needs the physical key
  code in the event.
- **Sequences** (`Mod+K Mod+S`): shown, not bound. It needs a pending-stroke state in the registry.
- **Roles that run the field's own action from a menu click** (Copy in the menu while a field has
  focus): an `edit` request to the core.
- **An app registry** for commands with no window (above), and the **multi-window** routing of
  keys and the menu bar between registries.
- **Focus-bound scopes** without the app's help: a core "focus within" event.
- **Localized titles**: titles go through `titleOf()`, the one place D95's `t` will be applied.
- **The agent interface** to an app's commands (listing and running them from outside): the
  inspect report is its read half; the run half is not built.
- **Customized shortcuts** (a user's own table): the keymap is one object, so it can be replaced,
  but nothing reads a user's table.

## The owner's choices

1. **What a developer writes.** Is this the shape you want?
   - (a) As built: `command("file.new-folder", { title: "New Folder" })`, `defineShortcuts(commands,
     table, alternates)` with the table a record keyed by id, `useCommandHandler(c, run, { isEnabled
     })`, `useCommand(c)`, `<CommandScope name>`, and in Rust a `shortcuts!` macro.
   - (b) Shortcuts beside the declaration: `command("file.new-folder", { title, shortcut: "Mod+Shift+N"
     })`, with the completeness check moved to a test.
   - (c) As (a), with the handler hook named `useCommandHandler` kept but the control hook renamed
     `useCommandState`.
2. **Two enabled handlers at one depth in a release build.**
   - (a) Recommended: in development builds throw (the app fails at once, where the mistake is);
     in a release build log it, run nothing, and show the command disabled, so a user is never
     stopped by it.
   - (b) Log it everywhere (as built today).
   - (c) Throw everywhere.
3. **The ids' form.**
   - (a) As built: lower case, dotted, a group then a name, hyphens inside a part (`file.new-folder`,
     `go.enclosing-folder`, `edit.select-all`).
   - (b) Reverse-DNS with the app's id in front (`org.example.files.new-folder`), so commands of
     several apps can share one namespace in the shell.
   - (c) camelCase parts (`file.newFolder`).

Not this design's choice: a menu's trigger and a menu bar's title are render props whose props are
spread onto a button (`trigger={(props) => <Button {...props}>Color</Button>}`), which the
component rules forbid. The command menus inherit it from `Menu` and `MenuBar` as they are; it is
one of T161's open points (a hook such as `useMenuTrigger()` is the alternative), and the command
menus will follow that answer.
