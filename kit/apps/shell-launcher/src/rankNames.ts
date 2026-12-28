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

/** How well it is found: lower is better, undefined for not at all. */
function rank<T extends Named>(folded: FoldedName<T>, text: string): number | undefined {
  // One letter finds names and words that start with it: anywhere in a name, it finds nearly all.
  const isLong = [...text].length > 1;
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
  const text = fold(typed);
  return names
    .map(folded => ({ item: folded.item, rank: rank(folded, text) }))
    .filter((found): found is { readonly item: T; readonly rank: number } => found.rank !== undefined)
    .sort((a, b) => a.rank - b.rank)
    .slice(0, most)
    .map(found => found.item);
}

/** Every one that the text finds, in the list's order: for a list that keeps its sections. */
export function filterNames<T extends Named>(names: readonly FoldedName<T>[], typed: string): readonly T[] {
  const text = fold(typed);
  return names.filter(folded => rank(folded, text) !== undefined).map(folded => folded.item);
}
