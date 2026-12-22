// The system menu's place at the bar's very start, before the focused app's name: the equivalent of
// the Apple menu (owner, 2026-12-22, in T430's thread: "We'll need an equivalent of the Apple menu
// all the way to the left.").
//
// Early: the mark only, in the prototype's 24 pt box with 8 pt sides, at the status icons' size.
// What the menu holds (about this computer, settings, sleep, restart, shut down, lock, log out) is
// not decided, and most of it needs the base system; until then it opens nothing. We have no mark
// of our own: the icon set's asterisk stands in (owner, 2026-12-22: "we'll go with the asterisk
// for the left menu icon as a temporary placeholder.").
import type { FC } from "react";
import { asterisk } from "@rouge-kit/icons";
import { Icon, Row } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";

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

export const SystemMenu: FC = () => (
  <MarkBox role="none">
    <Icon icon={asterisk} label={t`System menu`} testID="menu-bar-system" />
  </MarkBox>
);
