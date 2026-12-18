// The selection switches of T127, shared by the desktop example and the Files and Messages entries:
// how a selected row is drawn in lists and tables, and in sidebars (separately, since AppKit's
// sidebar selection is a neutral fill where its focused lists are the accent). "Today" sets
// nothing, so each list keeps its own look (Files' table: the gray fill; Messages' list: the
// accent while focused). Every look falls back to the gray fill in an inactive window, and Accent
// to it in a list without the focus, as AppKit's does.
import { useState } from "react";
import type { SelectionLook } from "@rouge-kit/components";

export type LookChoice = "today" | "fill" | "accent" | "tint";

/** The switches' state, held by whoever shows the switches and the lists they set. */
export interface LooksState {
  readonly list: LookChoice;
  readonly setList: (v: LookChoice) => void;
  readonly sidebar: LookChoice;
  readonly setSidebar: (v: LookChoice) => void;
}

export const LIST_CHOICES: { value: LookChoice; label: string }[] = [
  { value: "today", label: "Today" }, { value: "fill", label: "Gray" }, { value: "accent", label: "Accent" }, { value: "tint", label: "Tint" },
];
export const SIDEBAR_CHOICES: { value: LookChoice; label: string }[] = [
  { value: "today", label: "Today" }, { value: "accent", label: "Accent" }, { value: "tint", label: "Tint" },
];

/** A choice as the library's selection look ("today" sets none). */
export const selectionLook = (c: LookChoice): SelectionLook | undefined => (c === "today" ? undefined : c);

export function useLooks(): LooksState {
  const [list, setList] = useState<LookChoice>("today");
  const [sidebar, setSidebar] = useState<LookChoice>("today");
  return { list, setList, sidebar, setSidebar };
}

/** The note under the switches. */
export const LOOKS_NOTE = "Selection: Today keeps each list's own look (Files' table a gray fill; Messages' list the accent while it has the focus). Gray is the fill everywhere. Accent is the accent while the list has the focus, under the ink of higher contrast on it (here near-black: 9.1:1 light, 5.9:1 dark; white was 1.9:1), and the gray fill without the focus, as AppKit's lists. Tint is a soft tint of the accent under the usual text, focused or not. Every look is the gray fill in an inactive window. Sidebar: the same, for sidebars alone (AppKit's sidebar keeps a neutral fill).";
