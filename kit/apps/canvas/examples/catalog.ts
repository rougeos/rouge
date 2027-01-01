// The code examples, as data: what each page shows and where its code lives. The pages
// (examples.canvas.tsx) and the test (apps/canvas/test/examples.test.mjs) both read it.
//
// The TSX of an example is always its own file in tsx/, the same file the live result is
// rendered from. The Rust is in one of three states, each labeled on the page:
// - compiled: a file the workflow builds (`cargo test -p kit-macros` builds its examples/);
// - proposed: spec 13's design written out (rust-proposed/*.rs.txt): no crate compiles it,
//   because the interface it is written against does not exist;
// - none: not designed; `missing` says what spec 13 lacks for it.

export type RustState = "compiled" | "proposed" | "none";

export interface ExampleInfo {
  id: string;
  title: string;
  /** One sentence: what the example shows. */
  says: string;
  /** The TSX file, under tsx/. */
  tsx: string;
  rust: RustState;
  /** The Rust file: under crates/kit-macros/examples/ when compiled, rust-proposed/ when proposed. */
  rustFile?: string;
  /** When `rust` is "none": what is missing. */
  missing?: string;
  /** A short note under the example (when to use it, a caveat). */
  aside?: string;
  /** What Rust lacks, beyond the runtime itself, before this example can be compiled and run (the overview's gap table). */
  needs: string;
}

export interface PageInfo {
  id: string;
  title: string;
  examples: ExampleInfo[];
}

export const PAGES: PageInfo[] = [
  {
    id: "button", title: "Button", examples: [{
      id: "button", title: "Buttons: variants, sizes and a press handler",
      says: "The three variants, a disabled button with an icon, the three control sizes, and a press that counts.",
      tsx: "buttons.tsx", rust: "proposed", rustFile: "buttons.rs.txt", needs: "Button, ButtonGroup; a Column an app's tiwi! can extend; the icon set",
    }],
  },
  {
    id: "text-field", title: "Text field", examples: [{
      id: "text-field", title: "A controlled text field with a label and validation",
      says: "The field's text lives in state. Add gives the keyboard to a field whose value cannot be used, and the field says why.",
      tsx: "emailField.tsx", rust: "proposed", rustFile: "email_field.rs.txt", needs: "text input and its change event; TextInput; giving a field the keyboard by its ref",
    }],
  },
  {
    id: "select", title: "Select", examples: [{
      id: "select", title: "A select with options",
      says: "A pop-up button that chooses one of three sizes, its value in state.",
      tsx: "sizeSelect.tsx", rust: "proposed", rustFile: "size_select.rs.txt", needs: "Select (the popup list)",
    }],
  },
  {
    id: "menus", title: "Menus", examples: [{
      id: "menus", title: "A menu button and a context menu",
      says: "One list of entries (icons, shortcuts, separators, a submenu, a destructive item) used by a menu button and by a context menu on an area.",
      tsx: "editMenus.tsx", rust: "proposed", rustFile: "edit_menus.rs.txt", needs: "Menu, ContextMenu, MenuEntry; overlays; the icon set",
    }],
  },
  {
    id: "commands", title: "Commands", examples: [{
      id: "commands", title: "Commands, their shortcuts, a menu bar and a context menu",
      says: "Three commands declared once, with a shortcut table, a scope with its handlers, a command button and icon button, a menu, a menu bar and a context menu all built from them (kit/docs/commands.md).",
      tsx: "noteCommands.tsx", rust: "proposed", rustFile: "commands.rs.txt", needs: "the commands interface (command, the shortcut table as a macro, scopes, handlers as hooks), the command controls; menus and overlays",
    }],
  },
  {
    // A page of its own, not a second example on Commands: a page shows each example's whole
    // TSX and Rust, and the two on one page took 7.6 frames to switch to (canvas.switch, budget 6).
    id: "focus-scopes", title: "Focus scopes", examples: [{
      id: "focus-scopes", title: "Two panels, each with its own Delete and Select All",
      says: "Two lists side by side, each a focus scope with its own handlers of one Delete and one Select All; a key or the menu bar above runs the panel that has the focus, or had it last, and the first panel takes the focus as the window opens (D220, kit/docs/commands.md, \"Focus scopes\").",
      aside: "Click a row of either list, then press Delete (Command-Delete on a Mac) or choose Edit > Select All: only that list changes. In the canvas the first list does not take the focus by itself (an entry is a preview), so the menu acts on no panel until a click.",
      tsx: "panelCommands.tsx", rust: "proposed", rustFile: "panel_commands.rs.txt", needs: "the commands interface with focus scopes (CommandScope's is_focus_scope), List and its should_auto_focus; menus and overlays",
    }],
  },
  {
    id: "toggles", title: "Switch and checkbox", examples: [{
      id: "toggles", title: "A switch and a checkbox bound to state",
      says: "Two settings, each a boolean in state, with their labels as part of the click target.",
      tsx: "notifications.tsx", rust: "proposed", rustFile: "notifications.rs.txt", needs: "Switch, Checkbox",
    }],
  },
  {
    id: "segmented", title: "Segmented control", examples: [{
      id: "segmented", title: "A segmented control",
      says: "Three choices with icons; the value is typed by its options.",
      tsx: "layoutPicker.tsx", rust: "proposed", rustFile: "layout_picker.rs.txt", needs: "SegmentedControl; the icon set",
    }],
  },
  {
    id: "table", title: "Table", examples: [{
      id: "table", title: "A table with rows from data, sorting and a selection",
      says: "Columns declared once; the app sorts the rows when a header asks; the selection is a list of row keys in state.",
      tsx: "documents.tsx", rust: "proposed", rustFile: "documents.rs.txt", needs: "Table and its columns; use_memo",
    }],
  },
  {
    id: "long-list", title: "Long lists", examples: [{
      id: "template-list", title: "A long list: the template list",
      says: "Ten thousand rows written once as a template; the core builds the visible ones while drawing, so scrolling never waits for JavaScript.",
      tsx: "inbox.tsx", rust: "proposed", rustFile: "inbox.rs.txt", needs: "TemplateList with typed field placeholders (a derive), when()",
      aside: "Which list: plain children for a few dozen rows or fewer (a menu, a settings pane); the template list for long lists of records shown the same way (mail, files, messages; List, Table and Sidebar are built on it); VirtualList when a row needs its own state or hooks, an event other than a press, or a structure that changes with its data (kit/docs/lists.md).",
    }],
  },
  {
    id: "sidebar", title: "Sidebar", examples: [{
      id: "sidebar", title: "A sidebar with sections and a selection",
      says: "Two sections, a badge, a row with children that discloses, and the selected row in state.",
      tsx: "mailSidebar.tsx", rust: "proposed", rustFile: "mail_sidebar.rs.txt", needs: "Sidebar and its sections; the icon set",
    }],
  },
  {
    id: "window", title: "Window and toolbar", examples: [{
      id: "window", title: "A window with a toolbar",
      says: "Our window frame with a toolbar: a sidebar button, the title and subtitle, a group of actions and a search field.",
      tsx: "filesWindow.tsx", rust: "proposed", rustFile: "files_window.rs.txt", needs: "WindowFrame, Toolbar and its parts, SearchField",
    }],
  },
  {
    id: "dialog", title: "Dialog", examples: [{
      id: "dialog", title: "A dialog opened from a button",
      says: "A confirmation of a chosen action that loses something: rendered while open; Return and Escape press its buttons. Its title is a fixed phrase on one line, the file's name is in the description, and its buttons are large, as every control in a dialog is.",
      tsx: "deleteConfirmation.tsx", rust: "proposed", rustFile: "delete_confirmation.rs.txt", needs: "Dialog; modal overlays",
    }],
  },
  {
    id: "tooltip", title: "Tooltip", examples: [{
      id: "tooltip", title: "Tooltips",
      says: "A tooltip on an icon button, and one below its control with a shortcut.",
      tsx: "tooltips.tsx", rust: "proposed", rustFile: "tooltips.rs.txt", needs: "Tooltip; overlays",
    }],
  },
  {
    id: "animated-number", title: "Animated number", examples: [{
      id: "animated-number", title: "A countdown whose digits roll",
      says: "Seconds left as a clock (m:ss), rolling down as they change, with steady width so the text does not shift; the timer wakes when the shown second changes, timed from a deadline.",
      tsx: "countdown.tsx", rust: "proposed", rustFile: "countdown.rs.txt", needs: "AnimatedNumber and its format; use_effect with a timer",
    }],
  },
  {
    id: "styling", title: "Styling", examples: [{
      id: "styling", title: "A styled component with variants, tokens and a dark-mode difference",
      says: "A card declared once as a Tiwi component: our surface, line and ink tokens, a size group, a boolean variant, and dark: classes; then used with its variants.",
      tsx: "cards.tsx", rust: "compiled", rustFile: "cards.rs", needs: "elements to give the style to (it is compiled and matches the TypeScript today)",
      aside: "This Rust is the one example built whole: tiwi! is the part of the Rust interface that exists, so its Style section is compiled and each style is checked against the TypeScript's (crates/kit-macros/tests/ts_equality.rs). It stops at the style: there are no elements yet to give it to. The Style sections of the proposed examples are compiled and checked the same way.",
    }],
  },
  {
    id: "component", title: "How a component is written", examples: [{
      id: "setting-row", title: "A component whole: Props, Style, Component",
      says: "A settings row in the structure every component is written to (kit/docs/component-style.md): its props an interface of readonly fields with predicates for booleans, its look named Tiwi components extending Row and Column, and the component a typed const.",
      tsx: "settingRow.tsx", rust: "proposed", rustFile: "setting_row.rs.txt", needs: "Switch; props passed to a function component (a struct, a callback type)",
      aside: "The library's own components are being converted to this structure (T161); until a small one is, this page shows one written the same way for an app. The live result is the component in a small preview below the shown region of its file.",
    }],
  },
  {
    id: "icon", title: "Icon", examples: [{
      id: "icon", title: "Icons",
      says: "An icon at its control's size and stroke, its filled twin in the accent, and one sized by hand with an accessible name.",
      tsx: "icons.tsx", rust: "proposed", rustFile: "icons.rs.txt", needs: "Icon and the icon set (tiwi! already declares an icon's style)",
      aside: "tiwi! can declare an icon's style today (`Glyph = icon \"size-4 text-secondary\"`); the icon set and the element that draws a glyph do not exist in Rust.",
    }],
  },
  {
    id: "app", title: "A small app", examples: [{
      id: "app", title: "Notes: a window, a sidebar, a list from a live query and a detail pane",
      says: "A whole small app against the canvas's fixture database: the folder chosen in the sidebar filters a live query, and the selected note shows on the right.",
      tsx: "notesApp.tsx", rust: "proposed", rustFile: "notes_app.rs.txt", needs: "live queries (use_live_query, a row derive); a way to run a Rust app (kit::run)",
    }],
  },
];

/** Every example, in page order. */
export const EXAMPLES: ExampleInfo[] = PAGES.flatMap((p) => p.examples);
