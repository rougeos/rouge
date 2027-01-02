import type { FC, ReactNode } from "react";
import { useCommand } from "@rouge-kit/commands";
import { ContextMenu, type MenuEntry } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { MoveToTrash, Open } from "./commands.ts";
import type { AppEntry, AppQuestion } from "./useAppsPlace.ts";

//
// Props.
//

interface AppMenuProps {
  readonly testID: string;
  readonly children: ReactNode;
  readonly isRemovalOffered: boolean;
  readonly isReinstallOffered: boolean;
  /** The app a menu over these rows is about. */
  readonly appFor: (keys: readonly string[]) => AppEntry | undefined;
  readonly onAction: (app: AppEntry, question: AppQuestion | "open") => void;
}

//
// Component.
//

// The actions of the app that was clicked, whatever is selected (T771).
export const AppMenu: FC<AppMenuProps> = props => {
  const { testID, children, isRemovalOffered, isReinstallOffered, appFor, onAction } = props;
  const open = useCommand(Open);
  const trash = useCommand(MoveToTrash);
  const canMoveToTrash = (app: AppEntry) => isRemovalOffered && app.isInstalled && !app.isSystemApp;

  return (
    <ContextMenu
      label={t`App Actions`}
      entries={keys => {
        const app = appFor(keys);
        if (!app) {
          return [];
        }
        const entries: MenuEntry[] = [{ group: app.name }];
        if (app.isInstalled || isReinstallOffered) {
          entries.push({ value: "open", label: app.isInstalled ? open.title : t`Reinstall…`, shortcut: open.shortcut });
        }
        // Off only where it is known that there is none.
        entries.push({ value: "showData", label: t`Show App Data…`, isDisabled: app.hasData === false });
        if (!isRemovalOffered) {
          return entries;
        }
        entries.push(
          { separator: true },
          { value: "trash", label: t`Move to Trash…`, shortcut: trash.shortcut, isDisabled: !canMoveToTrash(app) },
        );
        if (app.isSystemApp) {
          entries.push({ value: "reset", label: t`Reset…`, isDisabled: !app.hasData });
        } else if (!app.isInstalled) {
          entries.push({ value: "deleteData", label: t`Delete Data…` });
        }
        return entries;
      }}
      shouldFill
      testID={testID}
      onAction={(value, keys) => {
        const app = appFor(keys);
        if (!app) {
          return;
        }
        if (value === "open") {
          onAction(app, "open");
        } else if (value === "showData" && app.hasData !== false) {
          onAction(app, "showData");
        } else if ((value === "trash" && canMoveToTrash(app))
          || (value === "reset" && isRemovalOffered && app.isSystemApp && app.hasData)
          || (value === "deleteData" && isRemovalOffered && !app.isInstalled)) {
          onAction(app, "remove");
        }
      }}
    >
      {children}
    </ContextMenu>
  );
};
