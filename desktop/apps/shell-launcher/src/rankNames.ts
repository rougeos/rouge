// What a typed text finds in a list of names, the best first (T143, kit/design/launcher.md): the whole
// name, then the start of the name, then the start of a word in it, then its words' first letters
// ("tm" finds Task Manager), then the text anywhere in it. Of two found the same way, the one that
// comes first in the list.
//
// Case and accents do not count, in any script. The names are made ready once for a list, so that a
// letter typed costs a look at each and nothing more.

//
// Types.
//

interface Named {
  readonly name: string;
}

export interface FoldedName<T extends Named> {
  readonly item: T;
  readonly name: string;
  readonly words: readonly string[];
  readonly initials: string;
}

//
// Constants.
//

/** More is a list to read, not a choice. */
const MOST_APPS = 8;
/** An app with many commands does not take the list from the others. */
const MOST_COMMANDS = 4;

//
// Functions.
//

/** A text as it is compared: no case, no accents, no space around it. */
export const fold = (text: string): string => text.normalize("NFKD").replace(/\p{M}+/gu, "").toLowerCase().trim();

export function foldNames<T extends Named>(items: readonly T[]): readonly FoldedName<T>[] {
  return items.map(item => {
    const name = fold(item.name);
    const words = name.split(/[^\p{L}\p{N}]+/u).filter(word => word !== "");
    return { item, name, words, initials: words.map(word => [...word][0]).join("") };
  });
}

/** What was typed, made ready once for a whole list. */
interface Typed {
  readonly text: string;
  /** One letter finds names and words that start with it: anywhere in a name, it finds nearly all. */
  readonly isLong: boolean;
}

function readTyped(typed: string): Typed {
  const text = fold(typed);
  return { text, isLong: [...text].length > 1 };
}

/** How well it is found: lower is better, undefined for not at all. */
function rank<T extends Named>(folded: FoldedName<T>, { text, isLong }: Typed): number | undefined {
  const ways = [
    folded.name === text,
    folded.name.startsWith(text),
    folded.words.some(word => word.startsWith(text)),
    isLong && folded.initials.startsWith(text),
    isLong && folded.name.includes(text),
  ];
  const way = ways.indexOf(true);
  return way < 0 ? undefined : way;
}

/** The best ones, `most` of them. */
export function rankNames<T extends Named>(names: readonly FoldedName<T>[], typed: string, most: number): readonly T[] {
  const sought = readTyped(typed);
  return names
    .map(folded => ({ item: folded.item, rank: rank(folded, sought) }))
    .filter((found): found is { readonly item: T; readonly rank: number } => found.rank !== undefined)
    .sort((a, b) => a.rank - b.rank)
    .slice(0, most)
    .map(found => found.item);
}

/** The apps and the commands that the text finds, with room for `rows` in all. A few commands are there beside many
 *  apps, but never in the place of an app whose name starts with the text. */
export function rankBoth<A extends Named, C extends Named>(
  apps: readonly FoldedName<A>[], commands: readonly FoldedName<C>[], typed: string, rows: number,
): readonly [apps: readonly A[], commands: readonly C[]] {
  const { text } = readTyped(typed);
  const starting = Math.min(MOST_APPS, apps.filter(({ name }) => name.startsWith(text)).length);
  const some = rankNames(commands, typed, Math.min(MOST_COMMANDS, Math.max(0, rows - starting)));
  return [rankNames(apps, typed, Math.min(MOST_APPS, rows - some.length)), some];
}

/** Every one that the text finds, in the list's order: for a list that keeps its sections. */
export function filterNames<T extends Named>(names: readonly FoldedName<T>[], typed: string): readonly T[] {
  const sought = readTyped(typed);
  return names.filter(folded => rank(folded, sought) !== undefined).map(folded => folded.item);
}
