import { createContext, type ReactNode } from "react";

// The ways the bar may look, while the owner compares them (T2595; apps/prototypes/lock-screen/
// lockControlLooks.canvas.tsx). The shipped screens give none, and are drawn as before.

/** `today`: the popup material. `approved`: the popup material of 2026-12-23, as the lock screen's design
 *  round ended (T310): white or #262626 at 80% over a plain blur of 30 pt. `clear`: a faint white pane, nothing blurred (setup's soft controls,
 *  T497). `smoke`: a dark pane over a blur, white signs. `plain`: today's material, without the line
 *  round it and the grounds of its buttons. */
export type BarLookKind = "today" | "approved" | "clear" | "smoke" | "plain";

export interface BarLookValue {
  readonly kind: BarLookKind;
  /** As with reduced transparency: nothing behind shows through. */
  readonly isOpaque: boolean;
  /** For previews: the item, by its `testID`, drawn pressed. */
  readonly pressed?: string;
  /** For previews: the pictures of several people, beside the bar (T310), where the lock program has none yet. */
  readonly people?: ReactNode;
}

export const BarLook = createContext<BarLookValue>({ kind: "today", isOpaque: false });
