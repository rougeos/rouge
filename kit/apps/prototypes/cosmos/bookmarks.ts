import type { Bookmark, Profile, SavedPage } from "./types.ts";

//
// The bookmark tree.
//

/** Every bookmark of a tree, the folders' included, in the tree's order. */
export function bookmarksOf(tree: readonly Bookmark[]): SavedPage[] {
  return tree.flatMap(item => "children" in item ? bookmarksOf(item.children) : [item]);
}

export function withoutBookmark(tree: readonly Bookmark[], id: string): Bookmark[] {
  return tree.filter(item => item.id !== id)
    .map(item => "children" in item ? { ...item, children: withoutBookmark(item.children, id) } : item);
}

/** What holds a tab of its own: the pinned tabs, and the bookmarks where they stay (on the left). */
export function holdersOf(profile: Profile, areBookmarksPersistent: boolean): readonly SavedPage[] {
  return areBookmarksPersistent ? [...profile.pinned, ...bookmarksOf(profile.bookmarks)] : profile.pinned;
}
