// With the tabs across the top, the bookmarks are a menu beside the address, folders as submenus. It
// only opens them: the button joined to it bookmarks the page (bookmarkButtons.tsx).
import type { FC } from "react";
import { IconButton, Menu, type MenuEntry } from "@rouge-kit/components";
import { folder, library } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import type { Bookmark } from "./types.ts";

//
// Constants.
//

const NONE: MenuEntry = { value: "none", label: t`No Bookmarks`, isDisabled: true };

//
// Props.
//

interface BookmarksMenuProps {
  readonly bookmarks: readonly Bookmark[];
  /** Previews only: open, with this folder's submenu. */
  readonly previewFolder?: string;
  readonly onOpen: (item: string) => void;
}

//
// Component.
//

const entriesOf = (tree: readonly Bookmark[]): MenuEntry[] => tree.length === 0 ? [NONE] : tree.map(item => "children" in item
  ? { value: item.id, label: item.name, icon: folder, submenu: entriesOf(item.children) }
  : { value: item.id, label: item.name, icon: item.page.icon });

export const BookmarksMenu: FC<BookmarksMenuProps> = props => {
  const { bookmarks, previewFolder, onOpen } = props;

  return (
    <Menu
      label={t`Bookmarks`}
      align="end"
      testID="cosmos-bookmarks"
      isInitiallyOpen={previewFolder !== undefined}
      defaultSubmenu={previewFolder}
      entries={entriesOf(bookmarks)}
      trigger={<IconButton icon={library} label={t`Bookmarks`} />}
      onAction={onOpen}
    />
  );
};
