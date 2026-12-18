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
      tsx: "button.tsx", rust: "proposed", rustFile: "button.rs.txt", needs: "Button, ButtonGroup, Column, Text; the icon set",
    }],
  },
  {
    id: "text-field", title: "Text field", examples: [{
      id: "text-field", title: "A controlled text field with a label and validation",
      says: "The field's text lives in state; an invalid value turns the field red and shows a message under it.",
      tsx: "text-field.tsx", rust: "proposed", rustFile: "text-field.rs.txt", needs: "text input and its change event; TextInput",
    }],
  },
  {
    id: "select", title: "Select", examples: [{
      id: "select", title: "A select with options",
      says: "A pop-up button that chooses one of three sizes, its value in state.",
      tsx: "select.tsx", rust: "proposed", rustFile: "select.rs.txt", needs: "Select (the popup list)",
    }],
  },
  {
    id: "menus", title: "Menus", examples: [{
      id: "menus", title: "A menu button and a context menu",
      says: "One list of entries (icons, shortcuts, separators, a submenu, a destructive item) used by a menu button and by a context menu on an area.",
      tsx: "menus.tsx", rust: "proposed", rustFile: "menus.rs.txt", needs: "Menu, ContextMenu, MenuEntry; overlays; the icon set",
    }],
  },
  {
    id: "toggles", title: "Switch and checkbox", examples: [{
      id: "toggles", title: "A switch and a checkbox bound to state",
      says: "Two settings, each a boolean in state, with their labels as part of the click target.",
      tsx: "toggles.tsx", rust: "proposed", rustFile: "toggles.rs.txt", needs: "Switch, Checkbox",
    }],
  },
  {
    id: "segmented", title: "Segmented control", examples: [{
      id: "segmented", title: "A segmented control",
      says: "Three choices with icons; the value is typed by its options.",
      tsx: "segmented.tsx", rust: "proposed", rustFile: "segmented.rs.txt", needs: "SegmentedControl; the icon set",
    }],
  },
  {
    id: "table", title: "Table", examples: [{
      id: "table", title: "A table with rows from data, sorting and a selection",
      says: "Columns declared once; the app sorts the rows when a header asks; the selection is a list of row keys in state.",
      tsx: "table.tsx", rust: "proposed", rustFile: "table.rs.txt", needs: "Table and its columns; use_memo",
    }],
  },
  {
    id: "long-list", title: "Long lists", examples: [{
      id: "template-list", title: "A long list: the template list",
      says: "Ten thousand rows written once as a template; the core builds the visible ones while drawing, so scrolling never waits for JavaScript.",
      tsx: "template-list.tsx", rust: "proposed", rustFile: "template-list.rs.txt", needs: "TemplateList with typed field placeholders (a derive), when()",
      aside: "Which list: plain children for a few dozen rows or fewer (a menu, a settings pane); the template list for long lists of records shown the same way (mail, files, messages; List, Table and Sidebar are built on it); VirtualList when a row needs its own state or hooks, an event other than a press, or a structure that changes with its data (kit/docs/lists.md).",
    }],
  },
  {
    id: "sidebar", title: "Sidebar", examples: [{
      id: "sidebar", title: "A sidebar with sections and a selection",
      says: "Two sections, a badge, a row with children that discloses, and the selected row in state.",
      tsx: "sidebar.tsx", rust: "proposed", rustFile: "sidebar.rs.txt", needs: "Sidebar and its sections; the icon set",
    }],
  },
  {
    id: "window", title: "Window and toolbar", examples: [{
      id: "window", title: "A window with a toolbar",
      says: "Our window frame with a toolbar: a sidebar button, the title and subtitle, a group of actions and a search field.",
      tsx: "window.tsx", rust: "proposed", rustFile: "window.rs.txt", needs: "WindowFrame, Toolbar and its parts, SearchField",
    }],
  },
  {
    id: "dialog", title: "Dialog", examples: [{
      id: "dialog", title: "A dialog opened from a button",
      says: "A destructive confirmation: rendered while open; Return and Escape press its buttons.",
      tsx: "dialog.tsx", rust: "proposed", rustFile: "dialog.rs.txt", needs: "Dialog; modal overlays",
    }],
  },
  {
    id: "tooltip", title: "Tooltip", examples: [{
      id: "tooltip", title: "Tooltips",
      says: "A tooltip on an icon button, and one below its control with a shortcut.",
      tsx: "tooltip.tsx", rust: "proposed", rustFile: "tooltip.rs.txt", needs: "Tooltip; overlays",
    }],
  },
  {
    id: "styling", title: "Styling", examples: [{
      id: "styling", title: "A styled component with variants, tokens and a dark-mode difference",
      says: "A card declared once with classes: our surface, line and ink tokens, a size group, a boolean variant, and dark: classes; then used with its variants and a one-off class.",
      tsx: "styling.tsx", rust: "compiled", rustFile: "styling.rs", needs: "elements to give the style to (it is compiled and matches the TypeScript today)",
      aside: "The Rust is the one part of the Rust interface that exists: tiwi! declares the same components, resolved when the crate is compiled, and a test checks that each gives the same style as the TypeScript (crates/kit-macros/tests/ts_equality.rs). It stops at the style: there are no elements yet to give it to.",
    }],
  },
  {
    id: "icon", title: "Icon", examples: [{
      id: "icon", title: "Icons",
      says: "An icon at its control's size and stroke, its filled twin in the accent, and one sized by hand with an accessible name.",
      tsx: "icon.tsx", rust: "proposed", rustFile: "icon.rs.txt", needs: "Icon and the icon set (tiwi! already declares an icon's style)",
      aside: "tiwi! can declare an icon's style today (`Glyph = icon \"size-4 text-secondary\"`); the icon set and the element that draws a glyph do not exist in Rust.",
    }],
  },
  {
    id: "app", title: "A small app", examples: [{
      id: "app", title: "Notes: a window, a sidebar, a list from a live query and a detail pane",
      says: "A whole small app against the canvas's fixture database: the folder chosen in the sidebar filters a live query, and the selected note shows on the right.",
      tsx: "app.tsx", rust: "proposed", rustFile: "app.rs.txt", needs: "live queries (use_live_query, a row derive); a way to run a Rust app (kit::run)",
    }],
  },
];

/** Every example, in page order. */
export const EXAMPLES: ExampleInfo[] = PAGES.flatMap((p) => p.examples);
