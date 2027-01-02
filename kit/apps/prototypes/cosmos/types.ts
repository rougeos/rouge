import type { Icon } from "@rouge-kit/icons";

//
// Types.
//

export interface Page {
  /** Not one of the sample's own: what was typed, opened or searched for. */
  readonly kind?: "site" | "search";
  readonly title: string;
  readonly section: string;
  readonly address: string;
  readonly introduction: string;
  readonly icon: Icon;
  readonly scene: "dawn" | "fog" | "dusk";
}

/** A saved page that stays: a pinned tab's card, or a bookmark. */
export interface SavedPage {
  readonly id: string;
  readonly name: string;
  readonly page: Page;
}

export interface BookmarkFolder {
  readonly id: string;
  readonly name: string;
  readonly children: readonly Bookmark[];
}

export type Bookmark = SavedPage | BookmarkFolder;

export interface Tab {
  readonly id: string;
  readonly history: readonly Page[];
  readonly index: number;
  /** The pinned tab or bookmark that opened it. While that holds its tab, the two are one item. */
  readonly owner?: string;
}

export interface Profile {
  readonly id: string;
  readonly name: string;
  readonly icon: Icon;
  readonly pinned: readonly SavedPage[];
  readonly bookmarks: readonly Bookmark[];
  /** The folders that are open in the tree at first. */
  readonly expanded: readonly string[];
  readonly tabs: readonly Tab[];
  readonly current: string;
  readonly closed: readonly Tab[];
}
