// The shortcut table: one entry for every command of an app, keyed by its id, apart from the
// declarations (docs/commands.md, "Shortcuts"). The types require an entry for every command
// named: a stroke, a list of strokes, a default with a macOS variant, or "none" on purpose. A
// second table lists alternates (another stroke for the same command).
import type { Command, TakesInput } from "./command.ts";
import { strokeText, type Platform, type Stroke } from "./notation.ts";
import { strokeOf, type StrokeSpec } from "./stroke.ts";

//
// Types.
//

/** Strokes for one platform: one, several (the first is the one shown), or none on purpose. */
export type Strokes = "none" | StrokeSpec | readonly StrokeSpec[];

/** A command's shortcut: the same everywhere, or a default with a macOS variant. */
export type ShortcutEntry = Strokes | { readonly default: Strokes; readonly mac: Strokes };

/** One entry for every command of the list, by id. */
export type ShortcutTable<L extends readonly Command<string, any>[]> = {
  readonly [C in L[number] as C["id"]]: TakesInput<C> extends true ? "none" : ShortcutEntry;
};

/** Further strokes for some commands, which act but are not the one shown. */
export type AlternateTable<L extends readonly Command<string, any>[]> = {
  readonly [C in L[number] as C["id"]]?: TakesInput<C> extends true ? never : ShortcutEntry;
};

/** The resolved tables of an app: its commands, and each one's strokes on each platform. */
export interface Keymap {
  readonly commands: ReadonlyMap<string, Command>;
  /** The command's strokes on the platform, the one to show first, its alternates after. */
  readonly strokes: (id: string, platform: Platform) => readonly Stroke[];
  /** The stroke to show for the command, in the components' notation ("Shift+Mod+N"). */
  readonly shortcut: (id: string, platform: Platform) => string | undefined;
}

//
// Constants.
//

const isVariant = (e: ShortcutEntry): e is { readonly default: Strokes; readonly mac: Strokes } =>
  typeof e === "object" && e !== null && !Array.isArray(e) && "default" in e;

function strokesOf(e: ShortcutEntry | undefined, platform: Platform, id: string): Stroke[] {
  if (e === undefined) {
    return [];
  }
  const s = isVariant(e) ? (platform === "mac" ? e.mac : e.default) : e;
  if (s === "none") {
    return [];
  }
  const list: readonly StrokeSpec[] = Array.isArray(s) ? s : [s as StrokeSpec];
  return list.map((x) => {
    try {
      return strokeOf(x);
    } catch (err) {
      throw new Error(`${(err as Error).message} (the shortcut of ${id})`);
    }
  });
}

/**
 * The shortcut table of a list of commands. Every command of `commands` has an entry in
 * `table` (the types say which are missing); `alternates` may add strokes to some. Every stroke
 * is read now, so a mistake in a table fails when the module loads, not when the key is pressed.
 */
export function defineShortcuts<const L extends readonly Command<string, any>[]>(
  commands: L,
  table: ShortcutTable<L>,
  alternates: AlternateTable<L> = {},
): Keymap {
  const byId = new Map<string, Command>();
  for (const c of commands) {
    if (byId.has(c.id) && byId.get(c.id) !== c) {
      throw new Error(`kit: commands: two commands are declared as ${c.id}`);
    }
    byId.set(c.id, c);
  }
  const t = table as Record<string, ShortcutEntry>;
  const a = alternates as Record<string, ShortcutEntry | undefined>;
  for (const id of [...Object.keys(t), ...Object.keys(a)]) {
    if (!byId.has(id)) {
      throw new Error(`kit: commands: the shortcut table names ${id}, which is not one of its commands`);
    }
  }
  const resolved = (["mac", "other"] as const).map((p) => new Map([...byId.keys()].map((id) => {
    if (!(id in t)) {
      throw new Error(`kit: commands: ${id} has no entry in the shortcut table (write "none" if it has no shortcut on purpose)`);
    }
    const all = [...strokesOf(t[id], p, id), ...strokesOf(a[id], p, id)];
    if (all.length && byId.get(id)!.hasInput) {
      throw new Error(`kit: commands: ${id} takes an input, so a key cannot run it: its entry must be "none" (a menu item or a control gives the input)`);
    }
    return [id, all] as const;
  })));
  const strokes = (id: string, platform: Platform) => resolved[platform === "mac" ? 0 : 1]!.get(id) ?? [];
  return {
    commands: byId,
    strokes,
    shortcut: (id, platform) => {
      const first = strokes(id, platform)[0];
      return first ? strokeText(first) : undefined;
    },
  };
}
