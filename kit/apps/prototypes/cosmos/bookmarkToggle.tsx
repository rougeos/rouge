// The button that bookmarks the page. `isChecked` is for the joined shape around it, which reads it
// to hide the line beside a part that is on; what it does and says is the command's.
import type { FC } from "react";
import { CommandIconButton } from "@rouge-kit/components";
import { bookmarkCheck, bookmarkPlus } from "@rouge-kit/icons";
import { ToggleBookmark } from "./commands.ts";

//
// Props.
//

interface BookmarkToggleProps {
  readonly isChecked: boolean;
}

//
// Component.
//

export const BookmarkToggle: FC<BookmarkToggleProps> = props => {
  const { isChecked } = props;

  return <CommandIconButton command={ToggleBookmark} icon={isChecked ? bookmarkCheck : bookmarkPlus} testID="cosmos-bookmark" />;
};
