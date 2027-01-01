// The system menu, at the bar's very start: the equivalent of the Apple menu (owner, 2026-12-22, in
// T430's thread: "We'll need an equivalent of the Apple menu all the way to the left."; T2200).
//
// The order is macOS's: Sleep with Restart and Shut Down, Lock Screen with Sign Out (owner, in
// T2200's thread: "Let's match the macOS order").
//
// A row has an ellipsis only where a question will come before it acts. A row that cannot do what
// it says is not there (useSystemMenu.ts). We have no mark of our own: the icon set's asterisk stands in
// (owner, 2026-12-22: "we'll go with the asterisk for the left menu icon as a temporary
// placeholder.").
import type { FC } from "react";
import { asterisk } from "@rouge-kit/icons";
import { Icon, Menu, type MenuEntry } from "@rouge-kit/components";
import { t, type Text } from "@rouge-kit/intl";
import { BarItem } from "./barItem.tsx";
import { useSystemMenu, type SystemMenuRow } from "./useSystemMenu.ts";

//
// Props.
//

interface SystemMenuProps {
  /** Previews only: drawn open. */
  readonly isInitiallyOpen?: boolean;
  /** As Menu's: the key into the bar. */
  readonly openRequest?: number;
}

//
// Component.
//

export const SystemMenu: FC<SystemMenuProps> = props => {
  const { isInitiallyOpen, openRequest } = props;
  const { personName, offered, asked, choose, isReady, follow } = useSystemMenu();
  const groups: readonly (readonly { readonly value: SystemMenuRow; readonly label: Text; readonly shortcut?: string }[])[] = [
    [
      { value: "about", label: t`About This Computer` },
      { value: "settings", label: t`Settings…` },
    ],
    [
      { value: "sleep", label: t`Sleep` },
      { value: "restart", label: asked.includes("restart") ? t`Restart…` : t`Restart` },
      { value: "shutDown", label: asked.includes("shutDown") ? t`Shut Down…` : t`Shut Down` },
    ],
    [
      { value: "lock", label: t`Lock Screen`, shortcut: "Ctrl+Meta+Q" },
      { value: "signOut", label: asked.includes("signOut") ? t`Sign Out ${personName}…` : t`Sign Out ${personName}` },
    ],
  ];
  const entries: MenuEntry[] = groups
    .map((group) => group.filter((row) => offered.includes(row.value)))
    .filter((group) => group.length > 0)
    .flatMap((group, index) => (index === 0 ? group : [{ separator: true }, ...group]));

  return (
    <Menu
      label={t`System menu`}
      entries={entries}
      isInitiallyOpen={isInitiallyOpen}
      openRequest={openRequest}
      isReady={isReady}
      onOpenChange={follow}
      testID="menu-bar-system"
      anchor="menu-bar-system-shape"
      trigger={
        <BarItem look="mark" label={t`System menu`}>
          <Icon icon={asterisk} />
        </BarItem>
      }
      onAction={(row) => choose(row as SystemMenuRow)}
    />
  );
};
