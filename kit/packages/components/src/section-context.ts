// What a row of a Section knows about its place on the panel (section.tsx, sectionRow.tsx).
import { createContext } from "react";

/** Where a row is on its section's panel. */
export type SectionPlace = "only" | "first" | "middle" | "last";

/** A row outside a Section is alone: no line above it, and every corner its own. */
export const SectionPlaceContext = createContext<SectionPlace>("only");
