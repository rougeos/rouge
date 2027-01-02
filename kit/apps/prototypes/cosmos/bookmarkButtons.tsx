// Beside the address, in one shape: bookmark this page or not, and the bookmarks.
import type { FC } from "react";
import { JoinedButtons } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { BookmarksMenu } from "./bookmarksMenu.tsx";
import { BookmarkToggle } from "./bookmarkToggle.tsx";
import type { Bookmark } from "./types.ts";

//
// Props.
//

interface BookmarkButtonsProps {
  readonly bookmarks: readonly Bookmark[];
  /** The page that is shown is one of them. */
  readonly isBookmarked: boolean;
  /** Previews only: the menu open, with this folder's submenu. */
  readonly previewFolder?: string;
  readonly onOpen: (item: string) => void;
}

//
// Component.
//

export const BookmarkButtons: FC<BookmarkButtonsProps> = props => {
  const { bookmarks, isBookmarked, previewFolder, onOpen } = props;

  return (
    <JoinedButtons label={t`Bookmarks`} testID="cosmos-bookmark-buttons">
      <BookmarkToggle isBookmarked={isBookmarked} />
      <BookmarksMenu bookmarks={bookmarks} previewFolder={previewFolder} onOpen={onOpen} />
    </JoinedButtons>
  );
};
