// How a stroke of the shortcut table (notation.ts) is matched against the window's key events
// (docs/commands.md, "Shortcuts").
import type { KeyPress } from "@rouge-kit/react";
import { MODIFIER_NAMES, parseStroke, type Modifier, type Platform, type Stroke } from "./notation.ts";

//
// Types.
//

/** A stroke as a table writes it: its text ("Mod+Shift+N"), or a Stroke for what the text does
 *  not say (a physical key, key up, repetition), its key written as in the text ("Up", "["). */
export type StrokeSpec = string | Stroke;

//
// Constants.
//

// A US layout's shifted characters: a stroke with Shift and the key's own character also
// matches the character it types with Shift held (Mod+Shift+[ arrives as "{").
const SHIFTED: Record<string, string> = {
  "[": "{", "]": "}", "\\": "|", ";": ":", "'": "\"", ",": "<", ".": ">", "/": "?", "`": "~",
  "1": "!", "2": "@", "3": "#", "4": "$", "5": "%", "6": "^", "7": "&", "8": "*", "9": "(", "0": ")", "-": "_", "=": "+",
};

/** What the stroke's key may type: its own, and with Shift what a US layout types in its place. */
export function keysOf(s: Stroke): readonly string[] {
  const shifted = s.modifiers.includes("shift") ? SHIFTED[s.key] : undefined;
  return shifted === undefined ? [s.key] : [s.key, shifted];
}

/** A stroke from its spec, read by the one parser (notation.ts). */
export function strokeOf(spec: StrokeSpec): Stroke {
  if (typeof spec === "string") {
    return parseStroke(spec);
  }
  const read = parseStroke([...spec.modifiers.map((m) => MODIFIER_NAMES[m]), spec.key].join("+"));
  return { ...spec, key: read.key, modifiers: read.modifiers };
}

/**
 * Whether a key event is this stroke, on this platform. The event's `cmd` is the platform's
 * shortcut modifier (Command on macOS, Control elsewhere, where `ctrl` is set too). What our key
 * events do not carry yet decides nothing (docs/commands.md, "Gaps"): a key-up stroke never
 * matches, and a physical stroke is matched by the key reported (with Mod or Ctrl held, on a layout
 * without Latin letters, that is the US key in that place).
 */
export function matches(s: Stroke, e: KeyPress, platform: Platform): boolean {
  if (s.on === "up") {
    return false;
  }
  if (e.repeat && s.doesRepeat === false) {
    return false;
  }
  const has = (m: Modifier) => s.modifiers.includes(m);
  if (platform === "mac") {
    if (e.cmd !== (has("mod") || has("meta")) || e.ctrl !== has("ctrl")) {
      return false;
    }
  } else if (has("meta") || (e.cmd || e.ctrl) !== (has("mod") || has("ctrl"))) {
    // No event names the Super key yet: a stroke with Meta does not match elsewhere than macOS.
    return false;
  }
  if (e.alt !== has("alt")) {
    return false;
  }
  const typed = [...e.key].length === 1 ? e.key.toLowerCase() : e.key;
  if (typed === s.key) {
    // A letter (or a named key) needs exactly the stroke's Shift; another character is typed
    // with whatever Shift its layout needs ("?" is Shift with / on a US layout).
    return e.shift === has("shift") || (!has("shift") && [...s.key].length === 1 && !/^[a-z]$/.test(s.key));
  }
  return has("shift") && e.shift && SHIFTED[s.key] === typed;
}
