// The spaces of the base controls under review (T454): as the library draws them, and by the
// recipes of kit/docs/spacing.md. The copies beside this file read one of the sides, so that both
// are the same drawing with only its spaces changed. A space is what is seen, from one ink or edge
// to the next, not a piece of the code: a list's icon is 9 pt into its row because a 6 pt padding
// is followed by a column 3 pt wider than the icon on each side.
import { createContext, useContext } from "react";

export type Side = "today" | "proposed" | "other";

export interface Measures {
  /** What a field adds to a control's side padding: its border is outside the padding. */
  readonly fieldExtra: number;
  /** A text area's edge to its first line, and its last line to its edge; a regular one. */
  readonly areaTop: number;
  /** What a segmented control's track adds to a segment's side padding. */
  readonly segmentExtra: number;
  /** A row's icon or text from the edge of its selection. */
  readonly listIcon: number;
  readonly listIconGap: number;
  readonly listEnds: number;
  readonly sidebarCountEnd: number;
  readonly tableIcon: number;
  readonly tableIconGap: number;
  readonly tableCell: number;
  readonly menuIconGap: number;
  /** A menu's row, inside its highlight; and that highlight's corner. */
  readonly menuSide: number;
  readonly menuCorner: number;
  readonly dialogTop: number;
  readonly dialogEdge: number;
  readonly dialogFields: number;
  readonly dialogActions: number;
  readonly popoverGap: number;
  readonly quickLookEdge: number;
  readonly quickLookGap: number;
  readonly codeHeaderEnd: number;
  readonly codeTag: number;
  readonly codeTagHeight: number;
  readonly codeNote: number;
  readonly codeNumberGap: number;
  readonly toolbarGap: number;
  readonly barStart: number;
}

const PROPOSED: Measures = {
  fieldExtra: 0,
  areaTop: 6,
  segmentExtra: 0,
  listIcon: 6,
  listIconGap: 6,
  listEnds: 4,
  sidebarCountEnd: 6,
  tableIcon: 6,
  tableIconGap: 6,
  tableCell: 6,
  menuIconGap: 8,
  menuSide: 10,
  menuCorner: 10,
  dialogTop: 20,
  dialogEdge: 20,
  dialogFields: 12,
  dialogActions: 20,
  popoverGap: 2,
  quickLookEdge: 8,
  quickLookGap: 8,
  codeHeaderEnd: 8,
  codeTag: 4,
  codeTagHeight: 16,
  codeNote: 8,
  codeNumberGap: 12,
  toolbarGap: 8,
  barStart: 8,
};

export const MEASURES: Record<Side, Measures> = {
  today: {
    fieldExtra: 1,
    areaTop: 7,
    segmentExtra: 2,
    listIcon: 9,
    listIconGap: 3,
    listEnds: 3,
    sidebarCountEnd: 7,
    tableIcon: 8,
    tableIconGap: 8,
    tableCell: 8,
    menuIconGap: 9,
    menuSide: 10,
    menuCorner: 10,
    dialogTop: 14,
    dialogEdge: 16,
    dialogFields: 8,
    dialogActions: 16,
    popoverGap: 4,
    quickLookEdge: 10,
    quickLookGap: 10,
    codeHeaderEnd: 6,
    codeTag: 6,
    codeTagHeight: 18,
    codeNote: 6,
    codeNumberGap: 20,
    toolbarGap: 10,
    barStart: 12,
  },
  proposed: PROPOSED,
  // The other answers: a text area's first line where a field's is, and a menu's row that is a
  // regular control in its sides and its corner.
  other: { ...PROPOSED, areaTop: 4, menuSide: 8, menuCorner: 9 },
};

export const SideContext = createContext<Side>("today");

/** Whether the spaces are drawn over the controls with their numbers (spaceMark.tsx): not at all,
 *  with the ones that change in a color of their own, or all in one color. */
export type SpacesShown = "hidden" | "changes" | "plain";
export const SpacesShownContext = createContext<SpacesShown>("hidden");

export function useMeasures(): Measures {
  return MEASURES[useContext(SideContext)];
}

/** Whether a space differs between today and what is drawn (on today's side: what is proposed). */
export function useIsChanged(name: keyof Measures | undefined): boolean {
  const side = useContext(SideContext);
  return name !== undefined && MEASURES.today[name] !== MEASURES[side === "today" ? "proposed" : side][name];
}
