// With the tabs across the top, the bookmarks are a menu beside the address, folders as submenus.
// The same button says whether the page is bookmarked, and its first row changes that.
import type { FC } from "react";
import { currentPlatform } from "@rouge-kit/commands";
import { IconButton, Menu, type MenuEntry } from "@rouge-kit/components";
import { bookmark, bookmarkCheck, folder } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { KEYMAP, ToggleBookmark } from "./commands.ts";
import type { Bookmark } from "./types.ts";

//
// Constants.
//

const TOGGLE = "toggle";

const NONE: MenuEntry = { value: "none", label: t`No Bookmarks`, isDisabled: true };

//
// Props.
//

interface BookmarksMenuProps {
  readonly bookmarks: readonly Bookmark[];
  /** The page that is shown is one of them. */
  readonly isBookmarked: boolean;
  /** There is a page to bookmark. */
  readonly hasPage: boolean;
  /** Previews only: open, with this folder's submenu. */
  readonly previewFolder?: string;
  readonly onOpen: (item: string) => void;
  readonly onToggle: () => void;
}

//
// Component.
//

const entriesOf = (tree: readonly Bookmark[]): MenuEntry[] => tree.length === 0 ? [NONE] : tree.map(item => "children" in item
  ? { value: item.id, label: item.name, icon: folder, submenu: entriesOf(item.children) }
  : { value: item.id, label: item.name, icon: item.page.icon });

export const BookmarksMenu: FC<BookmarksMenuProps> = props => {
  const { bookmarks, isBookmarked, hasPage, previewFolder, onOpen, onToggle } = props;

  return (
    <Menu
      label={t`Bookmarks`}
      align="end"
      testID="cosmos-bookmarks"
      isInitiallyOpen={previewFolder !== undefined}
      defaultSubmenu={previewFolder}
      entries={[
        {
          value: TOGGLE,
          label: isBookmarked ? t`Remove Bookmark` : t`Bookmark This Page`,
          shortcut: KEYMAP.shortcut(ToggleBookmark.id, currentPlatform()),
          isDisabled: !hasPage,
        },
        { separator: true },
        ...entriesOf(bookmarks),
      ]}
      trigger={<IconButton icon={isBookmarked ? bookmarkCheck : bookmark} label={t`Bookmarks`} />}
      onAction={value => value === TOGGLE ? onToggle() : onOpen(value)}
    />
  );
};
