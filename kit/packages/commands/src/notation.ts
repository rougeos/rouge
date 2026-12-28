// The shortcut notation, the one in the framework: a shortcut written portably ("Mod+Shift+K",
// "Mod+K Mod+S" for two strokes), read by `parseStroke` (the shortcut table, the Shortcut
// component, menus) and written in the platform's own notation by `formatShortcut` (⇧⌘K on
// macOS and on our desktop, Ctrl+Shift+K elsewhere). Mod is Command there and Ctrl elsewhere. It moved here from
// the component library (T094), which imports it, so that the table and the hints read one text.
import { t, type Msg, type Text } from "@rouge-kit/intl";
import { isCommandLogo } from "@rouge-kit/react/platform";

//
// Types.
//

/** Whose conventions: macOS's, which our desktop follows (D63), or everyone else's (Windows and
 *  Linux outside our desktop). */
export type Platform = "mac" | "other";

/** Mod is the platform's shortcut modifier: Command on macOS, Control elsewhere. Ctrl is Control
 *  on every platform (on macOS a different key from Mod). Meta is Command on macOS and the Super
 *  key elsewhere. */
export type Modifier = "mod" | "shift" | "alt" | "ctrl" | "meta";

/** One key with its modifiers. */
export interface Stroke {
  /** A character, lower case (`n`, `[`, `/`), or a key as our key events name it (`ArrowUp`,
   *  `Enter`, `Escape`, `Backspace`, `Delete`, `Tab`, `Home`, `End`, `PageUp`, `PageDown`, `F5`,
   *  ` ` for Space). */
  readonly key: string;
  readonly modifiers: readonly Modifier[];
  /** The key names a place on the keyboard (its place on a US layout) instead of the character
   *  it types: for shortcuts chosen by position. */
  readonly isPhysical?: boolean;
  /** When the stroke acts: as the key goes down (the default) or as it comes up. */
  readonly on?: "down" | "up";
  /** Whether a held key, repeating, acts again. Default: true (a held arrow keeps moving, a held
   *  Command-Z goes on undoing). */
  readonly doesRepeat?: boolean;
}

//
// Constants.
//

/** Key names written as words, where the platform writes them so: messages, with the context
 *  "key" (D75, D95). */
export const KEY_WORDS: Record<string, Msg> = {
  Space: t({ context: "key" })`Space`,
  Ctrl: t({ context: "key" })`Ctrl`,
  Alt: t({ context: "key" })`Alt`,
  Shift: t({ context: "key" })`Shift`,
  Super: t({ context: "key" })`Super`,
  Esc: t({ context: "key" })`Esc`,
  Enter: t({ context: "key" })`Enter`,
  Backspace: t({ context: "key" })`Backspace`,
  Delete: t({ context: "key" })`Delete`,
  Tab: t({ context: "key" })`Tab`,
  Home: t({ context: "key" })`Home`,
  End: t({ context: "key" })`End`,
  PageUp: t({ context: "key" })`Page Up`,
  PageDown: t({ context: "key" })`Page Down`,
  Insert: t({ context: "key" })`Insert`,
};

const MODIFIERS: Record<string, Modifier> = { Mod: "mod", Shift: "shift", Alt: "alt", Ctrl: "ctrl", Meta: "meta" };
export const MODIFIER_NAMES: Record<Modifier, string> = { ctrl: "Ctrl", alt: "Alt", shift: "Shift", mod: "Mod", meta: "Meta" };
// The notation's order of modifiers, which is macOS's.
const ORDER: Modifier[] = ["ctrl", "alt", "shift", "mod", "meta"];

// The notation's key names, and what our key events call each (docs/protocol.md, `key`).
const KEYS: Record<string, string> = {
  Up: "ArrowUp", Down: "ArrowDown", Left: "ArrowLeft", Right: "ArrowRight",
  Enter: "Enter", Return: "Enter", Escape: "Escape", Tab: "Tab", Backspace: "Backspace", Delete: "Delete",
  Home: "Home", End: "End", PageUp: "PageUp", PageDown: "PageDown", Insert: "Insert", Space: " ",
};
// What menus of other programs call them (`com.canonical.dbusmenu`), where it is not the same.
const MENU_MODIFIERS = new Map([["Control", "Ctrl"], ["Alt", "Alt"], ["Shift", "Shift"], ["Super", "Meta"]]);
const MENU_KEYS = new Map([["plus", "+"], ["minus", "-"], ["Esc", "Escape"], ["Del", "Delete"], ["Ins", "Insert"], ["PgUp", "PageUp"], ["PgDown", "PageDown"]]);
const NAMES: Record<string, string> = Object.fromEntries(Object.entries(KEYS).filter(([n]) => n !== "Return").map(([n, k]) => [k, n]));

// Symbols are the same in every language; key names written as words come from KEY_WORDS.
const K = KEY_WORDS;
const MAC: Record<string, Text> = { Ctrl: "⌃", Alt: "⌥", Shift: "⇧", Mod: "⌘", Meta: "⌘", Enter: "↩", Escape: "⎋", Backspace: "⌫", Delete: "⌦", Tab: "⇥", Up: "↑", Down: "↓", Left: "←", Right: "→", Space: K.Space! };
const OTHER: Record<string, Text> = { Ctrl: K.Ctrl!, Mod: K.Ctrl!, Alt: K.Alt!, Shift: K.Shift!, Meta: K.Super!, Escape: K.Esc!, Space: K.Space!, Enter: K.Enter!, Backspace: K.Backspace!, Delete: K.Delete!, Tab: K.Tab!, Up: "↑", Down: "↓", Left: "←", Right: "→" };

/** The platform whose keys the app takes. */
export function currentPlatform(): Platform {
  return (globalThis as any).process?.platform === "darwin" || isCommandLogo() ? "mac" : "other";
}

/** One stroke from its text ("Mod+Shift+N", "Alt+Up", "Mod++" for the plus key). Throws on a
 *  modifier or key it does not know, and on more than one stroke. */
export function parseStroke(text: string): Stroke {
  const stroke = text.trim();
  if (!stroke || /\s/.test(stroke)) {
    throw new Error(`kit: shortcuts: "${text}" is not one stroke`);
  }
  const parts = stroke.endsWith("++") ? [...stroke.slice(0, -2).split("+"), "+"] : stroke.split("+");
  const name = parts.pop()!;
  const modifiers = parts.map((p) => {
    const m = MODIFIERS[p];
    if (!m) {
      throw new Error(`kit: shortcuts: "${p}" in "${text}" is not a modifier (Mod, Shift, Alt, Ctrl, Meta)`);
    }
    return m;
  });
  return { key: keyOf(name, text), modifiers: ORDER.filter((m) => modifiers.includes(m)) };
}

function keyOf(name: string, text: string): string {
  if (KEYS[name]) {
    return KEYS[name]!;
  }
  if (/^F([1-9]|1[0-9]|2[0-4])$/.test(name)) {
    return name;
  }
  if (!isOneCharacter(name)) {
    throw new Error(`kit: shortcuts: "${name}" in "${text}" is not a key: one character, F1 to F24, or one of ${Object.keys(KEYS).join(", ")}`);
  }
  return name.toLowerCase();
}

const isOneCharacter = (text: string): boolean => [...text].length === 1;

/** The stroke written in the notation ("Shift+Mod+N"). */
export function strokeText(s: Stroke): string {
  const capital = s.key.toUpperCase();
  const key = NAMES[s.key] ?? (isOneCharacter(capital) ? capital : s.key);
  return [...ORDER.filter((m) => s.modifiers.includes(m)).map((m) => MODIFIER_NAMES[m]), key].join("+");
}

/** A shortcut in a menu of another program, in the notation: from the names of its keys, the modifiers first
 *  (`["Control", "Shift", "S"]`). Undefined for one that the notation has no name for, and for none. Whatever
 *  that program says, `formatShortcut` does not throw on what this gives. */
export function shortcutOfKeys(keys: readonly string[]): string | undefined {
  const modifiers = keys.slice(0, -1).map((key) => MENU_MODIFIERS.get(key));
  const said = keys.at(-1) ?? "";
  const key = MENU_KEYS.get(said) ?? said;
  // (The capital of ß is two letters, and so is the small one of İ: what is written of such a key is no key.)
  const isKept = !isOneCharacter(key) || (isOneCharacter(key.toUpperCase()) && isOneCharacter(key.toLowerCase()));
  if (modifiers.includes(undefined) || !isKept) {
    return undefined;
  }
  try {
    return strokeText(parseStroke([...modifiers, key].join("+")));
  } catch {
    return undefined;
  }
}

/** The keys of each stroke, in the platform's order and notation. */
export function shortcutKeys(shortcut: string, platform: Platform = currentPlatform()): string[][] {
  return shortcut.trim().split(/\s+/).map((text) => {
    const s = parseStroke(text);
    // Elsewhere than macOS, Mod is Ctrl: written once.
    const mods = s.modifiers.map((m) => (platform === "other" && m === "mod" ? "ctrl" : m));
    const names = ORDER.filter((m) => mods.includes(m)).map((m) => MODIFIER_NAMES[m]);
    const key = NAMES[s.key] ?? s.key;
    const word = (k: string) => String((platform === "mac" ? MAC[k] : OTHER[k]) ?? K[k] ?? (k.length === 1 ? k.toUpperCase() : k));
    return [...names.map(word), word(key)];
  });
}

/** The shortcut as text: "⇧⌘K" on macOS, "Ctrl+Shift+K" elsewhere. */
export function formatShortcut(shortcut: string, platform: Platform = currentPlatform()): string {
  return shortcutKeys(shortcut, platform).map((s) => (platform === "mac" ? s.join("") : s.join("+"))).join(" ");
}
