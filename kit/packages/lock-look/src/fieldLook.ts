import { createContext } from "react";

// The ways the password's field may look, while the owner compares them (T2742; apps/prototypes/
// lock-screen/lockFieldLooks.canvas.tsx). The shipped screens give none, and are drawn as before.

/** `today`: the library's field. `glass`: a clear pane with a hairline round it. `tint`: a soft dark
 *  pane with no line. `material`: the bar's own. `line`: a line under the text and no pane. */
export type FieldLookKind = "today" | "glass" | "tint" | "material" | "line";

export interface FieldLookValue {
  readonly kind: FieldLookKind;
  /** As with reduced transparency: nothing behind shows through. */
  readonly isOpaque: boolean;
  /** As with increased contrast. */
  readonly isStrong: boolean;
  /** For measuring: everything but the letters and dots. */
  readonly isBlank?: boolean;
}

export const FieldLook = createContext<FieldLookValue>({ kind: "today", isOpaque: false, isStrong: false });
