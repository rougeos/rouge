import { useState, type FC, type ReactNode } from "react";
import { useCommand, useCommandHandler } from "@rouge-kit/commands";
import { ContextMenu, type MenuEntry } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { Rename } from "./commands.ts";
import type { FolderEntry, FolderSnapshot } from "./folderCache.ts";
import { renameTarget } from "./folderRows.ts";
import type { DockFoldersController } from "./useDockFolders.ts";

//
// Props.
//

interface FilesMenuProps {
  readonly byName: ReadonlyMap<string, FolderEntry>;
  readonly dock?: {
    readonly parent: string;
    readonly listing: FolderSnapshot;
    readonly action: DockFoldersController["action"];
  };
  readonly testID: string;
  readonly children: ReactNode;
  readonly onRename: ((keys: readonly string[]) => void) | undefined;
  readonly onRenameSelection: (() => void) | undefined;
}

//
// Component.
//

export const FilesMenu: FC<FilesMenuProps> = props => {
  const { byName, dock, testID, children, onRename, onRenameSelection } = props;
  // Return belongs to the listing's focus scope. A menu can target a different row.
  useCommandHandler(Rename, () => onRenameSelection?.(), { isEnabled: !!onRenameSelection });
  const rename = useCommand(Rename);
  // A refresh or a visit can put a different item under the same key.
  const [opened, setOpened] = useState<{ rows: typeof byName; parent?: string }>();
  const isCurrent = !opened || opened.rows === byName;
  const canRename = (keys: readonly string[]) =>
    !!onRename && isCurrent && !!renameTarget(byName, keys);
  const folderAction = (keys: readonly string[]) => {
    if (!dock || !isCurrent || (opened && opened.parent !== dock.parent)
      || keys.length !== 1 || byName.get(keys[0])?.kind !== "directory") {
      return;
    }
    const action = dock.action(dock.parent, keys[0], dock.listing);
    if (!action) {
      return;
    }
    return {
      value: action.isKept ? "removeFromDock" : "addToDock",
      label: action.isKept ? t`Remove from Dock` : t`Add to Dock`,
      apply: action.apply,
    };
  };

  return (
    <ContextMenu
      label={t`File Actions`}
      entries={keys => {
        const entries: MenuEntry[] = [];
        if (canRename(keys)) {
          entries.push({ value: "rename", label: rename.title, shortcut: rename.shortcut });
        }
        const action = folderAction(keys);
        if (action) {
          entries.push({ value: action.value, label: action.label });
        }
        return entries;
      }}
      shouldFill
      testID={testID}
      onAction={(value, keys) => {
        if (value === "rename" && canRename(keys)) {
          onRename?.(keys);
          return;
        }
        // A press may arrive after the dock changed. Never turn an old
        // Add into a Remove, or a Remove into an Add.
        const action = folderAction(keys);
        if (action?.value === value) {
          action.apply();
        }
      }}
      onOpenChange={isOpen => setOpened(isOpen ? { rows: byName, parent: dock?.parent } : undefined)}
    >
      {children}
    </ContextMenu>
  );
};
