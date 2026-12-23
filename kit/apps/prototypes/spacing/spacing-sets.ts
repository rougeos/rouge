// The spacing sets compared on the canvas (T454, stage 1; kit/docs/proposals/spacing.md): today's
// values, read from the library and the Tasks app, and the four proposed scales with their named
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

export type SpacingSetName = "today" | "a" | "b" | "c" | "d" | "d24";

/** The five screens of the comparison. */
export type SpacingScreen = "window" | "settings" | "dialog" | "menu" | "list";

export interface SpacingSet {
  readonly name: SpacingSetName;
  readonly label: Text;
  /** The steps a bare spacing value may take ("Today": the values found in the code). */
  readonly steps: readonly number[];
  readonly summary: Text;
  /** What moves on each screen against today, in points, the largest moves named. */
  readonly moves: Readonly<Record<SpacingScreen, Text>> | undefined;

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
  /** Above a table's first row and below its last (table.tsx `Scroller`, `py-2`: the owner's, T521 and T523). */
  readonly tableEnds: number;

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

  // The settings page: the settings prototype's grouped rows (T372: formGroup.tsx, formRow.tsx) in
  // a page with the edge of the Tasks app's details pane (details.tsx).
  /** A window's content that is a page (details.tsx `Pane`: `px-6 pt-5 pb-8`). */
  readonly pageX: number;
  readonly pageTop: number;
  readonly pageBottom: number;
  /** Between a page's groups (T372's thingSection.tsx, `gap-4`; details.tsx `Pane`, the same). */
  readonly sectionGap: number;
  /** A group's title to its panel, and the panel to its footnote (T372's formGroup.tsx, `gap-1.5`). */
  readonly titleToRows: number;
  /** A row's label to its control, at the least (T372's formRow.tsx, `gap-3`). */
  readonly labelToValue: number;
  /** A row's label to the description under it (T372's formRow.tsx, `gap-0.5`). */
  readonly labelToDescription: number;
  /** A panel's sides, and the room above and below each of its rows (T372: `px-3`, `py-2`). */
  readonly boxX: number;
  readonly boxY: number;
}

//
// Constants.
//

export const TODAY: SpacingSet = {
  name: "today",
  label: t`Today`,
  steps: [1, 2, 3, 4, 6, 7, 8, 9, 10, 12, 13, 14, 16, 18, 20, 22, 24, 28, 32, 40, 42, 48, 60, 80],
  summary: t`Today: 24 values in the library and the apps, and places of one kind that disagree (an icon to its label: 3 to 12 pt).`,
  moves: undefined,
  toolbarGap: 10,
  relatedGap: 4,
  rowInset: 10,
  sidebarPad: 3,
  sidebarIconCell: 22,
  sidebarLabelLead: 3,
  cellPad: 8,
  cellIconGap: 4,
  listEnds: 3,
  tableEnds: 8,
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
  labelToValue: 12,
  labelToDescription: 2,
  boxX: 12,
  boxY: 8,
};

/** The pick: macOS's own steps. The 4 pt grid to 24, then 32, with 2, 6 and 10 for tight places. */
export const SET_A: SpacingSet = {
  name: "a",
  label: t`A: macOS steps`,
  steps: [2, 4, 6, 8, 10, 12, 16, 20, 24, 32],
  summary: t`A, the pick: 2, 4, 6, 8, 10, 12, 16, 20, 24, 32. Rows keep macOS's 10 pt inset; pages and dialogs take its 20 pt edge; menus stay as settled.`,
  moves: {
    window: t`Toolbar items 10 to 8 apart (−2). Sidebar: the same pixels. Table: text 18 to 16 from the card (−2), icon to name 4 to 6 (+2).`,
    settings: t`Page edge 24, 20, 32 to 20 (−4 at the sides, −12 at the bottom). Groups 16 to 24 apart (+8). Title to panel 6 to 8 (+2). Inside the panels: the same pixels.`,
    dialog: t`Edge 14 and 16 to 20 (+6 at the top, +4 elsewhere). Body 8 to 12 (+4). Body to buttons 16 to 20 (+4).`,
    menu: t`Unchanged: kept as settled in T337 (10 pt sides and 9 pt to the label are named exceptions).`,
    list: t`Ends 3 to 4 (+1). Otherwise unchanged.`,
  },
  toolbarGap: 8,
  relatedGap: 4,
  rowInset: 10,
  sidebarPad: 6,
  sidebarIconCell: 16,
  sidebarLabelLead: 6,
  cellPad: 6,
  cellIconGap: 6,
  listEnds: 4,
  tableEnds: 8,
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
  labelToValue: 8,
  labelToDescription: 2,
  boxX: 12,
  boxY: 8,
};

/** Fewer steps: no 10 and no 20. Rows inset 8 with 8 inside, pages and dialogs 16, menus on the scale. */
export const SET_B: SpacingSet = {
  name: "b",
  label: t`B: no 10, no 20`,
  steps: [2, 4, 6, 8, 12, 16, 24, 32],
  summary: t`B: 2, 4, 6, 8, 12, 16, 24, 32. Rows 8 in with 8 inside (text still at 16); pages and dialogs 16; menus' 10 and 9 become 8.`,
  moves: {
    window: t`Toolbar items −2. Sidebar: the selection 2 pt wider on each side, icons and labels as today. Table: text 18 to 16 (−2), icon to name 4 to 6 (+2).`,
    settings: t`Page edge 24, 20, 32 to 16 (−8 at the sides, −4 at the top, −16 at the bottom). Groups 16 to 24 apart (+8). Title to panel 6 to 8 (+2). Inside the panels: the same pixels.`,
    dialog: t`Top 14 to 16 (+2). Body 8 to 12 (+4).`,
    menu: t`Moved to the scale: sides 10 to 8 (−2), icon to label 9 to 8 (−1); labels 3 pt nearer the edge.`,
    list: t`Rows 10 to 8 in (−2), content 6 to 8 inside (+2): the picture as today, the selection 2 pt wider on each side. Ends +1.`,
  },
  toolbarGap: 8,
  relatedGap: 4,
  rowInset: 8,
  sidebarPad: 8,
  sidebarIconCell: 16,
  sidebarLabelLead: 6,
  cellPad: 8,
  cellIconGap: 6,
  listEnds: 4,
  tableEnds: 8,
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
  labelToValue: 8,
  labelToDescription: 2,
  boxX: 12,
  boxY: 8,
};

/** The fewest: 4, 8, 16, 24, 32. Airier: 16 where today has 12, 24 at the edges. */
export const SET_C: SpacingSet = {
  name: "c",
  label: t`C: 4, 8, 16, 24, 32`,
  steps: [4, 8, 16, 24, 32],
  summary: t`C: 4, 8, 16, 24, 32 (controls keep their 6 inside). Panels and boxes 16 wide; pages and dialogs 24; rows 8 and 8, icons 8 from their label.`,
  moves: {
    window: t`Toolbar items −2. Sidebar: icon at 16 as today, label 38 to 40 (+2). Table: text 18 to 16 (−2), icon to name 4 to 8 (+4).`,
    settings: t`Page edge 24, 24, 24 (+4 at the top, −8 at the bottom). Groups 16 to 32 apart (+16). Title to panel 6 to 8 (+2). A panel's sides 12 to 16 (+4). Label to description 2 to 0 (−2).`,
    dialog: t`Edge 14 and 16 to 24 (+10 at the top, +8 elsewhere). Text to body +4, body +8, fields +4, body to buttons +8.`,
    menu: t`Moved to the scale: sides −2, icon to label −1.`,
    list: t`Rows −2 in, +2 inside. Ends +1.`,
  },
  toolbarGap: 8,
  relatedGap: 4,
  rowInset: 8,
  sidebarPad: 8,
  sidebarIconCell: 16,
  sidebarLabelLead: 8,
  cellPad: 8,
  cellIconGap: 8,
  listEnds: 4,
  tableEnds: 8,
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
  labelToValue: 8,
  labelToDescription: 0,
  boxX: 16,
  boxY: 8,
};

/** C with 12, as the owner asked (2026-12-23): 4, 8, 12, 16, 24, 32. Nothing at 2, 6, 10 or 20. */
export const SET_D: SpacingSet = {
  name: "d",
  label: t`D: C with 12, edge 16`,
  steps: [4, 8, 12, 16, 24, 32],
  summary: t`D, C with 12: 4, 8, 12, 16, 24, 32 (controls keep their 6 and 10 inside). Rows 8 in with 8 inside; icons 8 from their label; panels and boxes 12; pages and dialogs 16; menus forced onto 8.`,
  moves: {
    window: t`Toolbar items 10 to 8 (−2). Sidebar: the selection 2 pt wider on each side, icon as today, label 38 to 40 (+2): no 6 pt step for an icon's gap. Table: text 18 to 16 (−2); icon to name 4 to 8 (+4), the largest move here.`,
    settings: t`The largest moves of all: page edge 24, 20, 32 to 16 (−8 at the sides, −4 at the top, −16 at the bottom). D has no 20: the edge is 16 here, 24 in the next set. Groups 16 to 24 apart (+8). Title to panel 6 to 8 (+2). Label to description 2 to 0 (−2): D has no 2.`,
    dialog: t`Top 14 to 16 (+2); sides and bottom 16 as today (D has no 20; the next set has 24). Body 8 to 12 (+4).`,
    menu: t`Forced by D, which has no 10 and no 9: sides 10 to 8 (−2), icon to label 9 to 8 (−1), separator and group label 14 to 12 (−2). The alternative is keeping T337's values as named exceptions.`,
    list: t`Rows 10 to 8 in (−2), content 6 to 8 inside (+2): the picture as today, the selection 2 pt wider on each side. Ends 3 to 4 (+1).`,
  },
  toolbarGap: 8,
  relatedGap: 4,
  rowInset: 8,
  sidebarPad: 8,
  sidebarIconCell: 16,
  sidebarLabelLead: 8,
  cellPad: 8,
  cellIconGap: 8,
  listEnds: 4,
  tableEnds: 8,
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
  labelToValue: 8,
  labelToDescription: 0,
  boxX: 12,
  boxY: 8,
};

/** D again, with the other step a page's and a dialog's edge can take there: 24 in place of 16, and
 *  the space above a dialog's buttons with it, as in every set. Nothing else differs. */
export const SET_D24: SpacingSet = {
  ...SET_D,
  name: "d24",
  label: t`D, edge 24`,
  summary: t`D with a wider edge: the same six steps, 4, 8, 12, 16, 24, 32. Pages and dialogs 24 in place of 16; everything else as in D.`,
  moves: SET_D.moves && {
    ...SET_D.moves,
    settings: t`Page edge 24, 20, 32 to 24 (the sides as today, +4 at the top, −8 at the bottom). Groups 16 to 24 apart (+8). Title to panel 6 to 8 (+2). Label to description 2 to 0 (−2).`,
    dialog: t`Edge 14 and 16 to 24 (+10 at the top, +8 elsewhere). Body 8 to 12 (+4). Body to buttons 16 to 24 (+8).`,
  },
  dialogTop: 24,
  dialogSide: 24,
  dialogBottom: 24,
  bodyToActions: 24,
  pageX: 24,
  pageTop: 24,
  pageBottom: 24,
};

export const SPACING_SETS: readonly SpacingSet[] = [TODAY, SET_A, SET_B, SET_C, SET_D, SET_D24];

/** The set the screens below take their spacing from. */
export const SpacingContext = createContext<SpacingSet>(TODAY);

/** The spacing set of the screen this is in. */
export function useSpacing(): SpacingSet {
  return useContext(SpacingContext);
}
