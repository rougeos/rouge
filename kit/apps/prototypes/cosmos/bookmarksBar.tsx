// With the tabs across the top, the bookmarks are a bar under the address, folders as menus.
import type { FC } from "react";
import { Button, Menu, Row } from "@rouge-kit/components";
import { folder } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { bookmarksOf } from "./bookmarks.ts";
import type { Bookmark } from "./types.ts";

//
// Props.
//

interface BookmarksBarProps {
  readonly bookmarks: readonly Bookmark[];
  readonly onOpen: (item: string) => void;
}

//
// Style.
//

const Layout = tiwi(Row)`
  shrink-0
  items-center
  gap-1
  px-2
  pb-2
  overflow-hidden
`;

//
// Component.
//

export const BookmarksBar: FC<BookmarksBarProps> = props => {
  const { bookmarks, onOpen } = props;

  return (
    <Layout role="toolbar" aria-label={t`Bookmarks`}>
      {bookmarks.map(item => "children" in item ? (
        <Menu
          key={item.id}
          label={item.name}
          testID={`cosmos-folder-${item.id}`}
          entries={bookmarksOf(item.children).map(child => ({ value: child.id, label: child.name, icon: child.page.icon }))}
          trigger={<Button icon={folder} variant="light" size="small" isBare>{item.name}</Button>}
          onAction={onOpen}
        />
      ) : (
        <Button key={item.id} icon={item.page.icon} variant="light" size="small" isBare testID={`cosmos-bookmark-${item.id}`} onPress={() => onOpen(item.id)}>
          {item.name}
        </Button>
      ))}
    </Layout>
  );
};
