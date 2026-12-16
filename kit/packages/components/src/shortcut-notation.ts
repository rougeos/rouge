// Shortcut notation: a shortcut written portably ("Mod+Shift+K", "Mod+K Mod+S") in the
// platform's notation. Mod is Command on macOS and Ctrl elsewhere.
export type Platform = "mac" | "other";

/** The platform whose notation shortcuts use. */
export function currentPlatform(): Platform {
  return (globalThis as any).process?.platform === "darwin" ? "mac" : "other";
}

const MAC: Record<string, string> = { Ctrl: "⌃", Alt: "⌥", Shift: "⇧", Mod: "⌘", Meta: "⌘", Enter: "↩", Return: "↩", Escape: "⎋", Backspace: "⌫", Delete: "⌦", Tab: "⇥", Up: "↑", Down: "↓", Left: "←", Right: "→", Space: "Space" };
const OTHER: Record<string, string> = { Mod: "Ctrl", Meta: "Super", Escape: "Esc", Up: "↑", Down: "↓", Left: "←", Right: "→" };
const ORDER = ["Ctrl", "Alt", "Shift", "Mod", "Meta"];

/** The keys of each stroke, in the platform's order and notation. */
export function shortcutKeys(shortcut: string, platform: Platform = currentPlatform()): string[][] {
  return shortcut.trim().split(/\s+/).map((stroke) => {
    const parts = stroke.split("+");
    const key = parts.pop()!;
    const mods = parts.map((m) => (platform === "other" && m === "Mod" ? "Ctrl" : m));
    const uniq = [...new Set(mods)].sort((a, b) => ORDER.indexOf(a) - ORDER.indexOf(b));
    const name = (k: string) => (platform === "mac" ? MAC[k] : OTHER[k]) ?? (k.length === 1 ? k.toUpperCase() : k);
    return [...uniq.map(name), name(key)];
  });
}

/** The shortcut as text: "⇧⌘K" on macOS, "Ctrl+Shift+K" elsewhere. */
export function formatShortcut(shortcut: string, platform: Platform = currentPlatform()): string {
  return shortcutKeys(shortcut, platform).map((s) => (platform === "mac" ? s.join("") : s.join("+"))).join(" ");
}
