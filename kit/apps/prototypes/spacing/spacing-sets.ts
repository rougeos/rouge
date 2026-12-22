// The spacing sets compared on the canvas (T454, stage 1; kit/docs/proposals/spacing.md): today's
// values, read from the library and the Tasks app, and the three proposed scales with their named
// rules. Nothing in the library reads this file: the screens of this folder are copies of the
// library's layouts that take their spacing from here, so that a set is seen in place without any
// component's default changing.
//
// Each value is in points. "Today" is what the code says on 2026-12-22, the file named beside it.
import { createContext, useContext } from "react";
import { t, type Text } from "@rouge-kit/intl";

//
// Types.
//

export type SpacingSetName = "today" | "a" | "b" | "c";

export interface SpacingSet {
  readonly name: SpacingSetName;
  readonly label: Text;
  /** The steps a bare spacing value may take ("Today": the values found in the code). */
  readonly steps: readonly number[];
  readonly summary: Text;

  // The window: toolbar, sidebar and its rows, the table in the card.
  /** Between a toolbar's items (toolbar.tsx, `gap-2.5`). */
  readonly toolbarGap: number;
  /** Between the controls of one toolbar group (toolbarGroup.tsx, `gap-1`). */
  readonly relatedGap: number;
  /** A row's selection from its list's edge (list, sidebar and table `Outer`, `px-2.5`). */
  readonly rowInset: number;
  /** A sidebar row's content from its selection's edge (sidebar.tsx `Pill`, `px-0.75`). */
  readonly sidebarPad: number;
  /** The column a sidebar row's icon is centred in (sidebar.tsx `IconCell`, 22; the icon is 16). */
  readonly sidebarIconCell: number;
  /** From the icon's column to the label (sidebar.tsx `Label`, `ms-0.75`). */
  readonly sidebarLabelLead: number;
  /** A table cell's padding at each side (table.tsx `Cell`, `px-2`). */
  readonly cellPad: number;
  /** A table cell's icon to its text (table.tsx `CellIcon`, `me-1`). */
  readonly cellIconGap: number;
  /** Above a list's first row and below its last (list.tsx `Scroller`, `py-[3px]`). */
  readonly listEnds: number;

  // The menu (menuList.tsx; settled by the owner in T337).
  readonly menuEnds: number;
  readonly menuRowInset: number;
  readonly menuRowPad: number;
  readonly menuIconGap: number;
  readonly menuShortcutLead: number;

  // The dialog (dialog.tsx), with the new task form of the Tasks app (newTaskDialog.tsx).
  readonly dialogTop: number;
  readonly dialogSide: number;
  readonly dialogBottom: number;
  readonly titleToText: number;
  readonly textToBody: number;
  readonly bodyGap: number;
  readonly bodyToActions: number;
  readonly controlsGap: number;
  /** A field's label above the field (newTaskDialog.tsx `Field`, `gap-1`). */
  readonly labelToField: number;
  /** Between the fields of a form (newTaskDialog.tsx `Form`, `gap-3`). */
  readonly fieldGap: number;

  // The list of two lines (list.tsx; the Tasks app's list header, taskList.tsx).
  /** A row's content from its selection's edge (list.tsx `Line`, `px-1.5`). */
  readonly rowPad: number;
  /** A picture of 32 pt to its text (list.tsx `AvatarCell`, `me-2`). */
  readonly mediaGap: number;
  /** The text to the accessory at the row's end (list.tsx `Accessory`, `ms-2`). */
  readonly accessoryGap: number;

  // The settings page (the Tasks app's details pane, details.tsx, and its notice).
  /** A window's content that is a page (details.tsx `Pane`: `px-6 pt-5 pb-8`). */
  readonly pageX: number;
  readonly pageTop: number;
  readonly pageBottom: number;
  /** Between a page's sections (details.tsx `Pane`, `gap-4`). */
  readonly sectionGap: number;
  /** A section's title to its first row. */
  readonly titleToRows: number;
  /** Between rows of label and value (details.tsx `Fields`, `gap-1`). */
  readonly infoRowGap: number;
  /** A label to its value on one line (details.tsx `Field`, `gap-3`). */
  readonly labelToValue: number;
  /** A box of text in a page (details.tsx `Notice`, `px-3 py-2`). */
  readonly boxX: number;
  readonly boxY: number;
  /** An icon to its text in a box or a line of text (details.tsx `Notice`, `gap-2`). */
  readonly iconGap: number;
  /** A popover's or a card's padding (popover.tsx `Surface`, `p-3`). */
  readonly panelPad: number;
}

//
// Constants.
//

export const TODAY: SpacingSet = {
  name: "today",
  label: t`Today`,
  steps: [1, 2, 3, 4, 6, 7, 8, 9, 10, 12, 13, 14, 16, 18, 20, 22, 24, 28, 32, 40, 42, 48, 60, 80],
  summary: t`Today: 24 values in the library and the apps, and places of one kind that disagree (an icon to its label: 3 to 12 pt).`,
  toolbarGap: 10,
  relatedGap: 4,
  rowInset: 10,
  sidebarPad: 3,
  sidebarIconCell: 22,
  sidebarLabelLead: 3,
  cellPad: 8,
  cellIconGap: 4,
  listEnds: 3,
  menuEnds: 4,
  menuRowInset: 4,
  menuRowPad: 10,
  menuIconGap: 9,
  menuShortcutLead: 32,
  dialogTop: 14,
  dialogSide: 16,
  dialogBottom: 16,
  titleToText: 8,
  textToBody: 12,
  bodyGap: 8,
  bodyToActions: 16,
  controlsGap: 8,
  labelToField: 4,
  fieldGap: 12,
  rowPad: 6,
  mediaGap: 8,
  accessoryGap: 8,
  pageX: 24,
  pageTop: 20,
  pageBottom: 32,
  sectionGap: 16,
  titleToRows: 6,
  infoRowGap: 4,
  labelToValue: 12,
  boxX: 12,
  boxY: 8,
  iconGap: 8,
  panelPad: 12,
};

/** The pick: macOS's own steps. The 4 pt grid to 24, then 32, with 2, 6 and 10 for tight places. */
export const SET_A: SpacingSet = {
  name: "a",
  label: t`A: macOS steps`,
  steps: [2, 4, 6, 8, 10, 12, 16, 20, 24, 32],
  summary: t`A, the pick: 2, 4, 6, 8, 10, 12, 16, 20, 24, 32. Rows keep macOS's 10 pt inset; pages and dialogs take its 20 pt edge; menus stay as settled.`,
  toolbarGap: 8,
  relatedGap: 4,
  rowInset: 10,
  sidebarPad: 6,
  sidebarIconCell: 16,
  sidebarLabelLead: 6,
  cellPad: 6,
  cellIconGap: 6,
  listEnds: 4,
  menuEnds: 4,
  menuRowInset: 4,
  menuRowPad: 10,
  menuIconGap: 9,
  menuShortcutLead: 32,
  dialogTop: 20,
  dialogSide: 20,
  dialogBottom: 20,
  titleToText: 8,
  textToBody: 12,
  bodyGap: 12,
  bodyToActions: 20,
  controlsGap: 8,
  labelToField: 4,
  fieldGap: 12,
  rowPad: 6,
  mediaGap: 8,
  accessoryGap: 8,
  pageX: 20,
  pageTop: 20,
  pageBottom: 20,
  sectionGap: 24,
  titleToRows: 8,
  infoRowGap: 4,
  labelToValue: 8,
  boxX: 12,
  boxY: 8,
  iconGap: 6,
  panelPad: 12,
};

/** Fewer steps: no 10 and no 20. Rows inset 8 with 8 inside, pages and dialogs 16, menus on the scale. */
export const SET_B: SpacingSet = {
  name: "b",
  label: t`B: no 10, no 20`,
  steps: [2, 4, 6, 8, 12, 16, 24, 32],
  summary: t`B: 2, 4, 6, 8, 12, 16, 24, 32. Rows 8 in with 8 inside (text still at 16); pages and dialogs 16; menus' 10 and 9 become 8.`,
  toolbarGap: 8,
  relatedGap: 4,
  rowInset: 8,
  sidebarPad: 8,
  sidebarIconCell: 16,
  sidebarLabelLead: 6,
  cellPad: 8,
  cellIconGap: 6,
  listEnds: 4,
  menuEnds: 4,
  menuRowInset: 4,
  menuRowPad: 8,
  menuIconGap: 8,
  menuShortcutLead: 32,
  dialogTop: 16,
  dialogSide: 16,
  dialogBottom: 16,
  titleToText: 8,
  textToBody: 12,
  bodyGap: 12,
  bodyToActions: 16,
  controlsGap: 8,
  labelToField: 4,
  fieldGap: 12,
  rowPad: 8,
  mediaGap: 8,
  accessoryGap: 8,
  pageX: 16,
  pageTop: 16,
  pageBottom: 16,
  sectionGap: 24,
  titleToRows: 8,
  infoRowGap: 4,
  labelToValue: 8,
  boxX: 12,
  boxY: 8,
  iconGap: 6,
  panelPad: 12,
};

/** The fewest: 4, 8, 16, 24, 32. Airier: 16 where today has 12, 24 at the edges. */
export const SET_C: SpacingSet = {
  name: "c",
  label: t`C: 4, 8, 16, 24, 32`,
  steps: [4, 8, 16, 24, 32],
  summary: t`C: 4, 8, 16, 24, 32 (controls keep their 6 inside). Panels and boxes 16 wide; pages and dialogs 24; rows 8 and 8, icons 8 from their label.`,
  toolbarGap: 8,
  relatedGap: 4,
  rowInset: 8,
  sidebarPad: 8,
  sidebarIconCell: 16,
  sidebarLabelLead: 8,
  cellPad: 8,
  cellIconGap: 8,
  listEnds: 4,
  menuEnds: 4,
  menuRowInset: 4,
  menuRowPad: 8,
  menuIconGap: 8,
  menuShortcutLead: 32,
  dialogTop: 24,
  dialogSide: 24,
  dialogBottom: 24,
  titleToText: 8,
  textToBody: 16,
  bodyGap: 16,
  bodyToActions: 24,
  controlsGap: 8,
  labelToField: 4,
  fieldGap: 16,
  rowPad: 8,
  mediaGap: 8,
  accessoryGap: 8,
  pageX: 24,
  pageTop: 24,
  pageBottom: 24,
  sectionGap: 32,
  titleToRows: 8,
  infoRowGap: 4,
  labelToValue: 8,
  boxX: 16,
  boxY: 8,
  iconGap: 8,
  panelPad: 16,
};

export const SPACING_SETS: readonly SpacingSet[] = [TODAY, SET_A, SET_B, SET_C];

/** The set the screens below take their spacing from. */
export const SpacingContext = createContext<SpacingSet>(TODAY);

/** The spacing set of the screen this is in. */
export function useSpacing(): SpacingSet {
  return useContext(SpacingContext);
}
