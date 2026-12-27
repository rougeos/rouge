// The system menu, at the bar's very start: the equivalent of the Apple menu (owner, 2026-12-22, in
// T430's thread: "We'll need an equivalent of the Apple menu all the way to the left."; T2200).
//
// A row has an ellipsis only where a question will come before it acts. Lock Screen is not there
// where the screen cannot be locked. We have no mark of our own: the icon set's asterisk stands in
// (owner, 2026-12-22: "we'll go with the asterisk for the left menu icon as a temporary
// placeholder.").
import type { FC } from "react";
import { asterisk } from "@rouge-kit/icons";
import { Icon, Menu, Pressable, type MenuEntry } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { useSystemMenu, type SystemMenuRow } from "./useSystemMenu.ts";

//
// Props.
//

interface SystemMenuProps {
  /** Previews only: drawn open. */
  readonly isInitiallyOpen?: boolean;
  /** Each new number above 0 opens the menu as a key does: its first row highlighted. */
  readonly openRequest?: number;
  /** The menu closed with nothing chosen. */
  readonly onClose?: () => void;
}

//
// Style.
//

const Mark = tiwi(Pressable)`
  flex
  flex-row
  items-center
  h-6
  px-2
  rounded-md
  corner-continuous
  text-white/90

  open:bg-white/20
  focus-visible:ring-2
  ring-focus-ring
`;

//
// Component.
//

export const SystemMenu: FC<SystemMenuProps> = props => {
  const { isInitiallyOpen, openRequest, onClose } = props;
  const { personName, canLock, asked, choose } = useSystemMenu();
  const entries: MenuEntry[] = [
    { value: "about", label: t`About This Computer` },
    { value: "settings", label: t`Settings…` },
    { separator: true },
    ...(canLock ? [{ value: "lock", label: t`Lock Screen`, shortcut: "Ctrl+Meta+Q" }] : []),
    { value: "sleep", label: t`Sleep` },
    { separator: true },
    { value: "restart", label: asked.includes("restart") ? t`Restart…` : t`Restart` },
    { value: "shutDown", label: asked.includes("shutDown") ? t`Shut Down…` : t`Shut Down` },
    { separator: true },
    { value: "signOut", label: asked.includes("signOut") ? t`Sign Out ${personName}…` : t`Sign Out ${personName}` },
  ];

  return (
    <Menu
      label={t`System menu`}
      entries={entries}
      isInitiallyOpen={isInitiallyOpen}
      openRequest={openRequest}
      testID="menu-bar-system"
      trigger={
        <Mark label={t`System menu`}>
          <Icon icon={asterisk} />
        </Mark>
      }
      onAction={(row) => choose(row as SystemMenuRow)}
      onClose={onClose}
    />
  );
};
