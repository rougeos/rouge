// FOR THE COMPARISON ONLY (T2555): how a sidebar's section headings are drawn, set by the
// canvas's "Sidebar: section headings (compare)" entries. Nothing else sets it, so a sidebar keeps
// `today`. Removed, with every look but the chosen one, when the owner has chosen.
import { createContext } from "react";

export type SidebarHeadingLook = "today" | "small" | "mac" | "caps" | "room";

export const SidebarHeadingContext = createContext<SidebarHeadingLook>("today");
