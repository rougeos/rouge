import type { FC } from "react";
import { Back, Reload, ToggleSidebar, useCommandHandler } from "@rouge-kit/commands";
import { t } from "@rouge-kit/intl";

//
// Props.
//

interface StoreCommandsProps {
  readonly canGoBack: boolean;
  readonly canReload: boolean;
  readonly canToggleSidebar: boolean;
  readonly isSidebarShown: boolean;
  readonly onBack: () => void;
  readonly onReload: () => void;
  readonly onToggleSidebar: () => void;
}

//
// Component.
//

// What Software's toolbar does, as the window's commands: for their keys and the menu bar. Find is
// the search field's own (`SearchField findCommand`).
export const StoreCommands: FC<StoreCommandsProps> = props => {
  const { canGoBack, canReload, canToggleSidebar, isSidebarShown, onBack, onReload, onToggleSidebar } = props;
  useCommandHandler(Back, onBack, { isEnabled: canGoBack });
  useCommandHandler(Reload, onReload, { isEnabled: canReload });
  useCommandHandler(ToggleSidebar, onToggleSidebar, {
    isEnabled: canToggleSidebar,
    title: isSidebarShown ? t`Hide Sidebar` : t`Show Sidebar`,
  });
  return null;
};
