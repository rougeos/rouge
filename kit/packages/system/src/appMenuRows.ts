// The rows of a menu that belongs to a program of its own, as the readers of such menus tell them (desktop/system,
// helper/src/menus): of a window's menus, and of an icon's in the bar. Bounds and cleaning are the reader's.

export interface AppMenuRow {
  /** Its number in that program's menu, by which it is opened or chosen. */
  readonly id: number;
  /** The program's own words, on one line. Empty for a line between rows, and where it gave none. */
  readonly title: string;
  readonly isSeparator: boolean;
  /** It cannot be chosen now, nor opened. */
  readonly isDisabled: boolean;
  /** The kind of mark that it can have. */
  readonly mark: "checkmark" | "radio" | undefined;
  /** Whether it has its mark. Undefined where the program does not say. */
  readonly isMarked: boolean | undefined;
  /** The names of its keys, the modifiers first: `["Control", "Shift", "S"]`. */
  readonly shortcut: readonly string[] | undefined;
  /** It opens a menu. */
  readonly isMenu: boolean;
  /** What is in that menu. Undefined where it was not read, or is empty. */
  readonly items: readonly AppMenuRow[] | undefined;
}

/** An item's number, as the protocol of such menus has it: 32 bits and a sign. */
const isNumber = (id: unknown): id is number => typeof id === "number" && (id | 0) === id;

/** The rows in a reader's line, in their order. What is no row is left out, and one whose number another has: it
 *  could not be told from it. */
export function readAppMenuRows(json: unknown): readonly AppMenuRow[] {
  return rowsIn(json, new Set());
}

function rowsIn(json: unknown, ids: Set<number>): readonly AppMenuRow[] {
  return (Array.isArray(json) ? json : []).flatMap((row: unknown): AppMenuRow[] => {
    if (typeof row !== "object" || row === null) {
      return [];
    }
    const { id, title, isSeparator, isDisabled, mark, isMarked, shortcut, isMenu, items } = row as Record<string, unknown>;
    if (!isNumber(id) || ids.has(id)) {
      return [];
    }
    ids.add(id);
    return [{
      id,
      title: typeof title === "string" ? title : "",
      isSeparator: isSeparator === true,
      isDisabled: isDisabled === true,
      mark: mark === "checkmark" || mark === "radio" ? mark : undefined,
      isMarked: typeof isMarked === "boolean" ? isMarked : undefined,
      shortcut: Array.isArray(shortcut) && shortcut.every((key) => typeof key === "string") ? shortcut : undefined,
      isMenu: isMenu === true,
      items: Array.isArray(items) ? rowsIn(items, ids) : undefined,
    }];
  });
}
