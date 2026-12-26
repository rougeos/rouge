// The places of the frequently used emoji (T616). The owner, 2026-12-23: "The order of frequently
// used should not change as we select emojis." So the order is not the ranking: an emoji keeps the
// place it has for as long as it is among the most used, and one that comes in takes the place of
// one that fell out. The hand learns where each is, and a use never moves another.

/** The texts to show, `count` at most: `places` as they were, less those no longer among the
 *  first `count` of `ranked` (the most used first), whose places the newcomers take in order. */
export function keepPlaces(places: readonly string[], ranked: readonly string[], count: number): readonly string[] {
  const top = new Set(ranked.slice(0, count));
  const kept = places.slice(0, count);
  const newcomers = [...top].filter((text) => !kept.includes(text));
  const settled = kept.map((text) => (top.has(text) ? text : newcomers.shift()));
  return [...settled, ...newcomers].filter((text): text is string => text !== undefined);
}
