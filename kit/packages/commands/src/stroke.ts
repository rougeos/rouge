// A stroke: one key with its modifiers, as a shortcut table names it, and how it is matched
// against the window's key events (docs/commands.md, "Shortcuts"). Written portably:
// "Primary+Shift+N", "Alt+Up", "Primary+[". Primary is Command on macOS and Control elsewhere.
import type { KeyPress } from "@rouge-kit/react";

//
// Types.
//

/** Whose conventions a table follows: macOS's, or everyone else's (Windows, Linux outside our
 *  desktop, and our desktop for now: docs/commands.md, "Platforms"). */
export type Platform = "mac" | "other";

/** Primary is the platform's shortcut modifier: Command on macOS, Control elsewhere. Ctrl is
 *  Control on every platform (on macOS a different key from Primary). Meta is Command on macOS
 *  and the Super key elsewhere. */
export type Modifier = "primary" | "shift" | "alt" | "ctrl" | "meta";

/** One stroke. */
export interface Stroke {
  /** A character (`n`, `[`, `/`) or a named key (`ArrowUp`, `Enter`, `Escape`, `Backspace`,
   *  `Delete`, `Tab`, `Home`, `End`, `PageUp`, `PageDown`, ` ` for Space). */
  readonly key: string;
  readonly modifiers: readonly Modifier[];
  /** The key names a place on the keyboard (its place on a US layout) instead of the character
   *  it types: for shortcuts chosen by position, such as Primary with the key left of 1. */
  readonly isPhysical?: boolean;
  /** When the stroke acts: as the key goes down (the default) or as it comes up. */
  readonly on?: "down" | "up";
  /** Whether a held key, repeating, acts again. Default: false for a stroke with Primary, Ctrl
   *  or Meta (a held Command-N makes one folder), true otherwise (a held arrow keeps moving). */
  readonly doesRepeat?: boolean;
}

/** A stroke as a table writes it: `"Primary+Shift+N"` or a Stroke. */
export type StrokeSpec = string | Stroke;

//
// Constants.
//

const MODIFIERS: Record<string, Modifier> = {
  primary: "primary", mod: "primary",
  shift: "shift",
  alt: "alt", option: "alt",
  ctrl: "ctrl", control: "ctrl",
  meta: "meta", super: "meta",
};

// Our event's names for keys (docs/protocol.md, `key`), from the names a table may write.
const KEYS: Record<string, string> = {
  up: "ArrowUp", down: "ArrowDown", left: "ArrowLeft", right: "ArrowRight",
  arrowup: "ArrowUp", arrowdown: "ArrowDown", arrowleft: "ArrowLeft", arrowright: "ArrowRight",
  enter: "Enter", return: "Enter", escape: "Escape", esc: "Escape", tab: "Tab",
  backspace: "Backspace", delete: "Delete", home: "Home", end: "End",
  pageup: "PageUp", pagedown: "PageDown", space: " ",
};

// What the components' notation calls a key (packages/components, shortcut-notation.ts).
const NOTATION: Record<string, string> = {
  ArrowUp: "Up", ArrowDown: "Down", ArrowLeft: "Left", ArrowRight: "Right", " ": "Space",
};

// The notation's order of modifiers.
const ORDER: Modifier[] = ["ctrl", "alt", "shift", "primary", "meta"];
const NOTATION_MODIFIER: Record<Modifier, string> = { ctrl: "Ctrl", alt: "Alt", shift: "Shift", primary: "Mod", meta: "Meta" };

// A US layout's shifted characters: a stroke with Shift and the key's own character also
// matches the character it types with Shift held (Primary+Shift+[ arrives as "{").
const SHIFTED: Record<string, string> = {
  "[": "{", "]": "}", "\\": "|", ";": ":", "'": "\"", ",": "<", ".": ">", "/": "?", "`": "~",
  "1": "!", "2": "@", "3": "#", "4": "$", "5": "%", "6": "^", "7": "&", "8": "*", "9": "(", "0": ")", "-": "_", "=": "+",
};

/** The platform the app runs on. */
export function currentPlatform(): Platform {
  return (globalThis as any).process?.platform === "darwin" ? "mac" : "other";
}

/** A stroke from its spec. Throws on a modifier or key it does not know. */
export function parseStroke(spec: StrokeSpec): Stroke {
  if (typeof spec !== "string") {
    return { ...spec, key: normalizeKey(spec.key), modifiers: [...new Set(spec.modifiers)] };
  }
  const text = spec.trim();
  if (!text || /\s/.test(text)) {
    throw new Error(`kit: commands: "${spec}" is not one stroke (a sequence of strokes is not supported)`);
  }
  // "Primary++" is Primary with the plus key.
  const parts = text.endsWith("++") ? [...text.slice(0, -2).split("+"), "+"] : text.split("+");
  const key = parts.pop()!;
  const modifiers = parts.map((p) => {
    const m = MODIFIERS[p.toLowerCase()];
    if (!m) {
      throw new Error(`kit: commands: "${p}" in "${spec}" is not a modifier (Primary, Shift, Alt, Ctrl, Meta)`);
    }
    return m;
  });
  return { key: normalizeKey(key), modifiers: [...new Set(modifiers)] };
}

function normalizeKey(key: string): string {
  if (!key) {
    throw new Error("kit: commands: a stroke without a key");
  }
  const named = KEYS[key.toLowerCase()];
  if (named) {
    return named;
  }
  if ([...key].length !== 1) {
    throw new Error(`kit: commands: "${key}" is not a key: one character, or one of ${Object.keys(KEYS).join(", ")}`);
  }
  return key.toLowerCase();
}

/** The stroke in the components' portable notation ("Mod+Shift+N"), which `formatShortcut`
 *  writes in the platform's own (⇧⌘N on macOS, Ctrl+Shift+N elsewhere). */
export function notation(s: Stroke): string {
  const mods = ORDER.filter((m) => s.modifiers.includes(m)).map((m) => NOTATION_MODIFIER[m]);
  return [...mods, NOTATION[s.key] ?? s.key.toUpperCase()].join("+");
}

/** Whether the stroke acts again while its key is held. */
export function doesRepeat(s: Stroke): boolean {
  return s.doesRepeat ?? !s.modifiers.some((m) => m === "primary" || m === "ctrl" || m === "meta");
}

/**
 * Whether a key event is this stroke, on this platform. The event's `cmd` is the platform's
 * shortcut modifier (Command on macOS, Control elsewhere, where `ctrl` is set too). What our key
 * events do not carry yet decides nothing: a key-up stroke never matches (there is no key-up
 * event), a physical stroke is matched by the key reported (with Primary or Ctrl held the
 * renderer reports the US key in that place, whatever the layout), and repetition is not known
 * (`repeat` is honoured when an event carries it).
 */
export function matches(s: Stroke, e: KeyPress & { readonly repeat?: boolean }, platform: Platform): boolean {
  if (s.on === "up") {
    return false;
  }
  if (e.repeat && !doesRepeat(s)) {
    return false;
  }
  const has = (m: Modifier) => s.modifiers.includes(m);
  if (platform === "mac") {
    if (e.cmd !== (has("primary") || has("meta")) || e.ctrl !== has("ctrl")) {
      return false;
    }
  } else {
    // No event names the Super key yet: a stroke with Meta does not match elsewhere than macOS.
    if (has("meta")) {
      return false;
    }
    if ((e.cmd || e.ctrl) !== (has("primary") || has("ctrl"))) {
      return false;
    }
  }
  if (e.alt !== has("alt")) {
    return false;
  }
  const typed = [...e.key].length === 1 ? e.key.toLowerCase() : e.key;
  if (typed === s.key) {
    // A letter (or a named key) needs exactly the stroke's Shift; another character is typed
    // with whatever Shift its layout needs ("?" is Shift with / on a US layout).
    return e.shift === has("shift") || (!has("shift") && !/^[a-z]$/.test(s.key) && [...s.key].length === 1);
  }
  return has("shift") && e.shift && SHIFTED[s.key] === typed;
}
