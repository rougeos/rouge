// The ink of text and icons on the accent where they must be read (T127): a selected row in a
// focused list or table drawn in the accent (the `accent` selection look, selection-look.ts).
// Decided per accent and per appearance by contrast, so a light accent (the default yellow) gets
// dark ink and a deep one white, as AppKit's white-on-accent selection cannot do for a yellow.
// The theme's `--color-accent-ink` is this rule's answer for the configured accent (a test holds
// it); when accents become the user's choice, the core computes it from the accent.

/** WCAG relative luminance of a `#rrggbb` color. */
export function luminance(hex: string): number {
  const c = [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255).map((v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4));
  return 0.2126 * c[0]! + 0.7152 * c[1]! + 0.0722 * c[2]!;
}

/** WCAG contrast ratio of two `#rrggbb` colors. */
export function contrast(a: string, b: string): number {
  const [x, y] = [luminance(a), luminance(b)].sort((p, q) => q - p);
  return (x! + 0.05) / (y! + 0.05);
}

/** `fg` at `alpha` over the opaque `bg`, both `#rrggbb`, in sRGB as the renderer blends. */
export function over(fg: string, alpha: number, bg: string): string {
  const ch = (h: string, i: number) => parseInt(h.slice(i, i + 2), 16);
  return "#" + [1, 3, 5].map((i) => Math.round(ch(fg, i) * alpha + ch(bg, i) * (1 - alpha)).toString(16).padStart(2, "0")).join("");
}

export const WHITE_INK = "#ffffff";
export const DARK_INK = "#1a1a1a";
export const MIN_CONTRAST = 4.5;

/** The ink for text on `accent`: white when it reaches 4.5:1, else the dark ink, else black
 *  (which always passes where white does not). */
export function accentInk(accent: string): string {
  if (contrast(WHITE_INK, accent) >= MIN_CONTRAST) return WHITE_INK;
  if (contrast(DARK_INK, accent) >= MIN_CONTRAST) return DARK_INK;
  return "#000000";
}

/** The ink for text on a fill of `accentInk(accent)` (the unread count's capsule in a row selected
 *  in the accent): the opposite one. */
export function onAccentInk(accent: string): string {
  return accentInk(accent) === WHITE_INK ? DARK_INK : WHITE_INK;
}
