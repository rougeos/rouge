import { createContext } from "react";

// The lock screen's one look for every picture (T2743): clear glass, a blur of what is behind under a black
// tint with a white edge, the same in the light and the dark appearance. It stands under the bar, the
// password's field, the line under it and the button for somebody else. A design round: the shipped screens
// give no look and are drawn as before (apps/prototypes/lock-screen/lockOneLook.canvas.tsx gives one).

/** `dense`: tinted as far as its signs need on a white picture. `clear`: as the owner first saw it. */
export type GlassVersion = "dense" | "clear";

export interface GlassLookValue {
  readonly version: GlassVersion;
  /** As with reduced transparency: nothing behind shows through. */
  readonly isOpaque: boolean;
  /** As with increased contrast. */
  readonly isStrong: boolean;
  /** For previews: the bar's item, by its `testID`, drawn pressed or with its menu open. */
  readonly pressed?: string;
}

export const GlassLook = createContext<GlassLookValue | undefined>(undefined);
