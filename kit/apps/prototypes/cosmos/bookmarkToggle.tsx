// Bookmarks the page, or takes the bookmark away. Its sign and its name say which, so it is not drawn
// as a button that is on.
import type { FC } from "react";
import { useCommand } from "@rouge-kit/commands";
import { IconButton, Tooltip } from "@rouge-kit/components";
import { bookmarkCheck, bookmarkPlus } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { ToggleBookmark } from "./commands.ts";

//
// Props.
//

interface BookmarkToggleProps {
  readonly isBookmarked: boolean;
}

//
// Component.
//

export const BookmarkToggle: FC<BookmarkToggleProps> = props => {
  const { isBookmarked } = props;
  const { shortcut, isEnabled, invoke } = useCommand(ToggleBookmark);
  const label = isBookmarked ? t`Remove Bookmark` : t`Bookmark This Page`;

  return (
    <Tooltip label={label} shortcut={shortcut}>
      <IconButton
        label={label}
        icon={isBookmarked ? bookmarkCheck : bookmarkPlus}
        isDisabled={!isEnabled}
        testID="cosmos-bookmark"
        onPress={() => invoke()}
      />
    </Tooltip>
  );
};
