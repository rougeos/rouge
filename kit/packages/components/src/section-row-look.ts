// A design round, to remove once the owner has chosen (T2823): the candidates for a row's two
// lines, so that the canvas can show the real rows and pages in each. With no provider, as in
// every app, a SectionRow looks as it did.
import { createContext } from "react";

export interface SectionRowLook {
  readonly lines: "today" | "smaller" | "weight" | "air";
  /** A stand-in for a larger text setting, which the kit does not have yet (T1772). */
  readonly isLargerText: boolean;
}

export const SectionRowLookContext = createContext<SectionRowLook>({ lines: "today", isLargerText: false });
