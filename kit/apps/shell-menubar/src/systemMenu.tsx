// The system menu's place at the bar's very start, before the focused app's name: the equivalent of
// the Apple menu (owner, 2026-12-22, in T430's thread: "We'll need an equivalent of the Apple menu
// all the way to the left.").
//
// Early: the mark only, in the prototype's 24 pt box with 8 pt sides, at the status icons' size.
// What the menu holds (about this computer, settings, sleep, restart, shut down, lock, log out) is
// not decided, and most of it needs the base system; until then it opens nothing. We have no mark
// of our own yet: the mark is one of the icon set's, chosen by the owner in the canvas.
import type { FC } from "react";
import type { FilledIcon, Icon as IconData } from "@rouge-kit/icons";
import { hexagon } from "@rouge-kit/icons";
import { Icon, Row } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";

//
// Types.
//

/** The glyph drawn as the system menu's mark: an outline, or the filled twin of one that has it. */
export type SystemMark =
  | { readonly icon: FilledIcon; readonly isFilled: true }
  | { readonly icon: IconData; readonly isFilled: false };

//
// Constants.
//

/** The mark until the owner picks one: the icon set's hexagon, filled. */
export const DEFAULT_MARK: SystemMark = { icon: hexagon, isFilled: true };

//
// Props.
//

interface SystemMenuProps {
  readonly mark: SystemMark;
}

//
// Style.
//

const MarkBox = tiwi(Row)`
  items-center
  h-6
  px-2
  text-white/90
`;

//
// Component.
//

export const SystemMenu: FC<SystemMenuProps> = props => {
  const { mark } = props;

  return (
    <MarkBox role="none">
      {mark.isFilled
        ? <Icon icon={mark.icon} isFilled label={t`System menu`} testID="menu-bar-system" />
        : <Icon icon={mark.icon} label={t`System menu`} testID="menu-bar-system" />}
    </MarkBox>
  );
};
