// The apps that a typed text finds, the best first (T143, kit/design/launcher.md): the whole name,
// then the start of the name, then the start of a word in it, then its words' first letters ("tm"
// finds Task Manager), then the text anywhere in it. Of two found the same way, the one that comes
// first in the list. An app's other words (`keywords`) find it from their start, after every name.
//
// Case and accents do not count, in any script. The names are made ready once for a list, so that a
// letter typed costs a look at each and nothing more.
import type { LauncherApp } from "./useLauncherApps.ts";

//
// Types.
//

export interface FoldedApp {
  readonly app: LauncherApp;
  readonly name: string;
  readonly words: readonly string[];
  readonly initials: string;
  readonly keywords: readonly string[];
}

//
// Constants.
//

/** More than these is a list to read, not a choice. */
export const MOST_FOUND = 8;

//
// Functions.
//

/** A text as it is compared: no case, no accents, no space around it. */
export const fold = (text: string): string => text.normalize("NFKD").replace(/\p{M}+/gu, "").toLowerCase().trim();

export function foldApps(apps: readonly LauncherApp[]): readonly FoldedApp[] {
  return apps.map(app => {
    const name = fold(app.name);
    const words = name.split(/[^\p{L}\p{N}]+/u).filter(word => word !== "");
    return { app, name, words, initials: words.map(word => [...word][0]).join(""), keywords: (app.keywords ?? []).map(fold) };
  });
}

/** How well it is found: lower is better, undefined for not at all. */
function rank(app: FoldedApp, text: string): number | undefined {
  // One letter finds names and words that start with it: anywhere in a name, it finds nearly all.
  const isLong = [...text].length > 1;
  const ways = [
    app.name === text,
    app.name.startsWith(text),
    app.words.some(word => word.startsWith(text)),
    isLong && app.initials.startsWith(text),
    isLong && app.name.includes(text),
    isLong && app.keywords.some(word => word.startsWith(text)),
  ];
  const way = ways.indexOf(true);
  return way < 0 ? undefined : way;
}

export function rankApps(apps: readonly FoldedApp[], typed: string): readonly LauncherApp[] {
  const text = fold(typed);
  return apps
    .map(folded => ({ app: folded.app, rank: rank(folded, text) }))
    .filter((found): found is { readonly app: LauncherApp; readonly rank: number } => found.rank !== undefined)
    .sort((a, b) => a.rank - b.rank)
    .slice(0, MOST_FOUND)
    .map(found => found.app);
}
