import { useState, type FC, type ReactNode } from "react";
import { useCommand } from "@rouge-kit/commands";
import { ContextMenu } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { Rename } from "./commands.ts";
import type { FolderEntry } from "./folderCache.ts";
import { renameTarget } from "./folderRows.ts";

//
// Props.
//

interface FilesMenuProps {
  readonly byName: ReadonlyMap<string, FolderEntry>;
  readonly testID: string;
  readonly children: ReactNode;
  readonly onRename: ((keys: readonly string[]) => void) | undefined;
}

//
// Component.
//

export const FilesMenu: FC<FilesMenuProps> = props => {
  const { byName, testID, children, onRename } = props;
  const rename = useCommand(Rename);
  // A refresh or a visit can put a different item under the same key.
  const [opened, setOpened] = useState<typeof byName>();
  const canRename = (keys: readonly string[]) =>
    !!onRename && (!opened || opened === byName) && !!renameTarget(byName, keys);

  return (
    <ContextMenu
      label={t`File Actions`}
      entries={keys => canRename(keys) ? [{ value: "rename", label: rename.title, shortcut: rename.shortcut }] : []}
      shouldFill
      testID={testID}
      onAction={(value, keys) => {
        if (value === "rename" && canRename(keys)) {
          onRename?.(keys);
        }
      }}
      onOpenChange={isOpen => setOpened(isOpen ? byName : undefined)}
    >
      {children}
    </ContextMenu>
  );
};
