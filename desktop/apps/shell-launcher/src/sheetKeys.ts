// The sheet of shortcuts as it stands on the screen, and how the keys move over it (T741), as plain
// functions of where the selection is:
// - Down and Up go to the next row that can run in the same column, and at the column's end of a
//   part on into the next part, in that column, or in the other where that one has nothing there.
// - Left and Right go to the row at the same height in the part's other column, or the nearest one
//   above or below it.
// - With nothing selected, any of them but Up selects the first row that can run.
// A part is the app's or the desktop's commands, each in two columns.
import type { AppCommand } from "./useAppCommands.ts";

//
// Types.
//

export interface MenuGroup {
  /** Undefined for the commands that no menu has. */
  readonly title: string | undefined;
  readonly commands: readonly AppCommand[];
}

export interface Sheet {
  /** The app's commands, its menus in two columns. */
  readonly app: readonly [readonly MenuGroup[], readonly MenuGroup[]];
  readonly desktop: readonly [readonly AppCommand[], readonly AppCommand[]];
}

export type SheetKey = "ArrowUp" | "ArrowDown" | "ArrowLeft" | "ArrowRight";

/** A column of a part from the top, every row of it as high as the others: the id of a command that
 *  can be selected, undefined for a title and for one that cannot run. */
type Slots = readonly (string | undefined)[];

//
// Functions.
//

/** The commands under the titles of their menus, in the menus' order. */
export function groupsOf(commands: readonly AppCommand[]): readonly MenuGroup[] {
  const byTitle = new Map<string | undefined, AppCommand[]>();
  for (const command of commands) {
    const [title] = command.place;
    byTitle.set(title, [...(byTitle.get(title) ?? []), command]);
  }
  return [...byTitle].map(([title, some]) => ({ title, commands: some }));
}

/** The app's menus in two halves, none cut in the middle: the first is as tall as the second or
 *  taller by less than a menu. A title counts as a row. */
export function sheetOf(commands: readonly AppCommand[], desktopCommands: readonly AppCommand[]): Sheet {
  const groups = groupsOf(commands);
  const heights = groups.map(group => group.commands.length + 1);
  const all = heights.reduce((sum, h) => sum + h, 0);
  let above = 0;
  const end = groups.findIndex((_, i) => {
    above += heights[i]!;
    return above * 2 >= all;
  });
  const half = Math.ceil(desktopCommands.length / 2);
  return {
    app: [groups.slice(0, end + 1), groups.slice(end + 1)],
    desktop: [desktopCommands.slice(0, half), desktopCommands.slice(half)],
  };
}

const idOf = (command: AppCommand) => (command.isDisabled ? undefined : command.id);

const isId = (slot: string | undefined): slot is string => slot !== undefined;

/** The id of the command that `key` selects from `selectedId`, and undefined for none. */
export function moveInSheet(sheet: Sheet, selectedId: string | undefined, key: SheetKey): string | undefined {
  const parts: readonly (readonly Slots[])[] = [
    sheet.app.map(groups => groups.flatMap(group => [...(group.title === undefined ? [] : [undefined]), ...group.commands.map(idOf)])),
    sheet.desktop.map(commands => commands.map(idOf)),
  ];
  const part = parts.findIndex(columns => columns.some(slots => selectedId !== undefined && slots.includes(selectedId)));
  if (part < 0) {
    return key === "ArrowUp" ? undefined : parts.flat(2).find(isId);
  }
  const column = parts[part]!.findIndex(slots => slots.includes(selectedId));
  const at = parts[part]![column]!.indexOf(selectedId);

  if (key === "ArrowLeft" || key === "ArrowRight") {
    const other = key === "ArrowLeft" ? 0 : 1;
    if (other === column) {
      return selectedId;
    }
    const nearest = parts[part]![other]!
      .map((id, row) => ({ id, away: Math.abs(row - at) }))
      .filter(row => row.id !== undefined)
      .sort((a, b) => a.away - b.away)[0];
    return nearest?.id ?? selectedId;
  }

  // The rows of one column from the top to the bottom of the sheet: each part's own column, or the
  // other where its own has nothing to select.
  const run = parts.flatMap((columns, i) => {
    const own = columns[column]!.filter(isId);
    return i === part || own.length > 0 ? own : columns[1 - column]!.filter(isId);
  });
  const to = run.indexOf(selectedId!) + (key === "ArrowDown" ? 1 : -1);
  return run[to] ?? selectedId;
}
