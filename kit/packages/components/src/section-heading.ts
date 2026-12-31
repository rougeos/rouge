// FOR THE COMPARISON ONLY (T2555, T1960): how a section heading is drawn, in a sidebar and over a
// table's groups of rows, set by the canvas's "Headings:" entries. Nothing else sets it, so both
// keep `today`. Removed, with every look but the chosen one, when the owner has chosen.
import { createContext } from "react";

export type SectionHeadingLook = "today" | "small" | "mac" | "caps" | "room";

export const SectionHeadingContext = createContext<SectionHeadingLook>("today");
