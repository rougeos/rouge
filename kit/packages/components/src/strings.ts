// Every string a component shows or announces by itself, with its English default (D75:
// localization is a design goal). Components take each one as a prop that defaults to this table,
// so the translation layer has one place to hook in later; its design is open (Q86). Canvas
// entries and demos keep their own text.
export const strings = {
  /** The window frame's controls (announced; drawn as glyphs). */
  windowControls: "Window Controls",
  close: "Close",
  minimize: "Minimize",
  zoom: "Zoom",
  /** A sidebar or outline row's disclosure button (announced; drawn as a chevron); `{name}` is
   *  the row's label. */
  expand: "Expand {name}",
  collapse: "Collapse {name}",
  /** A search field's name and placeholder. */
  search: "Search",
  /** What an empty list or table shows. */
  noItems: "No Items",
  /** A resizable table column's separator (announced, with its width as a value); `{name}` is
   *  the column's title. */
  columnWidth: "{name} Width",
  /** A field's clear button (announced). */
  clear: "Clear",
  /** A dialog's two buttons, when the caller names neither. */
  ok: "OK",
  cancel: "Cancel",
  /** A code view's copy button, and its label once the text is on the clipboard. */
  copy: "Copy",
  copied: "Copied",
  /** Key names in shortcut hints, where the platform writes them as words. */
  keys: {
    Space: "Space",
    Ctrl: "Ctrl",
    Alt: "Alt",
    Shift: "Shift",
    Super: "Super",
    Esc: "Esc",
    Enter: "Enter",
    Backspace: "Backspace",
    Delete: "Delete",
    Tab: "Tab",
    Home: "Home",
    End: "End",
    PageUp: "Page Up",
    PageDown: "Page Down",
    Insert: "Insert",
  } as Record<string, string>,
};

export type Strings = typeof strings;
