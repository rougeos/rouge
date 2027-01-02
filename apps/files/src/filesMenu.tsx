import { useState, type FC, type ReactNode } from "react";
import { Copy, Paste, useCommand, useCommandHandler } from "@rouge-kit/commands";
import { ContextMenu, type ContextMenuProps, type MenuEntry } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { MoveToTrash, Open, OpenWith, Rename } from "./commands.ts";
import { useHoldListing } from "./listingHold.ts";
import type { FolderEntry, FolderSnapshot } from "./folderCache.ts";
import { renameTarget } from "./folderRows.ts";
import type { DockFoldersController } from "./useDockFolders.ts";

//
// Types.
//

export interface TrashActions {
  readonly selection: readonly string[];
  readonly canMove: boolean;
  readonly canMoveItems: (keys: readonly string[]) => boolean;
  readonly onMove: (keys?: readonly string[]) => void;
}

export interface ClipboardActions {
  readonly selection: readonly string[];
  readonly canPaste: boolean;
  readonly canCopy: (keys: readonly string[]) => boolean;
  readonly onCopy: (keys: readonly string[]) => void;
  readonly onPaste: () => void;
}

export interface OpenActions {
  readonly selection: readonly string[];
  readonly canOpen: (keys: readonly string[]) => boolean;
  readonly onOpen: (keys: readonly string[]) => void;
  readonly canOpenWith: (keys: readonly string[]) => boolean;
  /** Ask which app is to open these. */
  readonly onOpenWith: (keys: readonly string[]) => void;
}

//
// Props.
//

interface FilesMenuProps {
  readonly byName: ReadonlyMap<string, FolderEntry>;
  readonly trash?: TrashActions;
  readonly clipboard?: ClipboardActions;
  readonly hasListFocus?: boolean;
  readonly dock?: {
    readonly parent: string;
    readonly listing: FolderSnapshot;
    readonly action: DockFoldersController["action"];
  };
  readonly open?: OpenActions;
  readonly testID: string;
  readonly children: ReactNode;
  readonly onRename: ((keys: readonly string[]) => void) | undefined;
  readonly onRenameSelection: (() => void) | undefined;
  /** The menu already open, for a picture of it. */
  readonly defaultAt?: ContextMenuProps["defaultAt"];
  readonly defaultRows?: ContextMenuProps["defaultRows"];
}

//
// Component.
//

export const FilesMenu: FC<FilesMenuProps> = props => {
  const {
    byName, trash, clipboard, hasListFocus, dock, open, testID, children, onRename, onRenameSelection, defaultAt, defaultRows,
  } = props;
  // Return belongs to the listing's focus scope. A menu can target a different row.
  useCommandHandler(Rename, () => onRenameSelection?.(), { isEnabled: !!onRenameSelection });
  const rename = useCommand(Rename);
  // A refresh or a visit can put a different item under the same key.
  const [opened, setOpened] = useState<{ rows: typeof byName; selection?: readonly string[]; parent?: string }>();
  const isCurrent = !opened || opened.rows === byName;
  // The window's Paste and Select All do not reach the folder behind an open menu.
  useHoldListing(!!opened);
  // A focus scope remembers the last pane even while the search field
  // has focus. Only the listing itself accepts a key that moves a file.
  useCommandHandler(MoveToTrash, () => trash?.onMove(), {
    isEnabled: !!hasListFocus && !opened && !!trash?.canMove,
  });
  const move = useCommand(MoveToTrash);
  // A field with the keyboard keeps these keys for its own text, the search field and a name alike.
  useCommandHandler(Copy, () => clipboard?.onCopy(clipboard.selection), {
    isEnabled: !!hasListFocus && !opened && !!clipboard?.canCopy(clipboard.selection),
  });
  const copyCommand = useCommand(Copy);
  const pasteCommand = useCommand(Paste);
  const openCommand = useCommand(Open);
  // Only the menu of the listing shown has `open`: one handler is enabled at a time.
  useCommandHandler(OpenWith, () => open?.onOpenWith(open.selection), { isEnabled: !!open?.canOpenWith(open.selection) });
  const openWithCommand = useCommand(OpenWith);
  const canOpen = (keys: readonly string[]) => isCurrent && !!open?.canOpen(keys);
  const canOpenWith = (keys: readonly string[]) => isCurrent && !!open?.canOpenWith(keys);
  const canMove = (keys: readonly string[]) => isCurrent && (!opened || opened.selection === trash?.selection)
    && trash?.canMoveItems(keys);
  const canCopy = (keys: readonly string[]) => isCurrent && !!clipboard?.canCopy(keys);
  // Only beside the rows: on a folder's own row Paste would read as a paste into that folder.
  const canPaste = (keys: readonly string[]) => keys.length === 0 && !!clipboard?.canPaste;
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
        if (canOpen(keys)) {
          entries.push({ value: "open", label: openCommand.title, shortcut: openCommand.shortcut });
        }
        if (canOpenWith(keys)) {
          entries.push({ value: "openWith", label: openWithCommand.title });
        }
        if (canCopy(keys)) {
          entries.push({ value: "copy", label: copyCommand.title, shortcut: copyCommand.shortcut });
        }
        if (canPaste(keys)) {
          entries.push({ value: "paste", label: pasteCommand.title, shortcut: pasteCommand.shortcut });
        }
        if (canRename(keys)) {
          entries.push({ value: "rename", label: rename.title, shortcut: rename.shortcut });
        }
        if (canMove(keys)) {
          entries.push({ value: "moveToTrash", label: move.title, shortcut: move.shortcut });
        }
        const action = folderAction(keys);
        if (action) {
          entries.push({ value: action.value, label: action.label });
        }
        return entries;
      }}
      shouldFill
      defaultAt={defaultAt}
      defaultRows={defaultRows}
      testID={testID}
      onAction={(value, keys) => {
        if (value === "open") {
          if (canOpen(keys)) { open?.onOpen(keys); }
          return;
        }
        if (value === "openWith") {
          if (canOpenWith(keys)) { open?.onOpenWith(keys); }
          return;
        }
        if (value === "copy" && canCopy(keys)) {
          clipboard?.onCopy(keys);
          return;
        }
        if (value === "paste" && canPaste(keys)) {
          clipboard?.onPaste();
          return;
        }
        if (value === "rename" && canRename(keys)) {
          onRename?.(keys);
          return;
        }
        if (value === "moveToTrash" && canMove(keys)) {
          trash?.onMove(keys);
          return;
        }
        // A press may arrive after the dock changed. Never turn an old
        // Add into a Remove, or a Remove into an Add.
        const action = folderAction(keys);
        if (action?.value === value) {
          action.apply();
        }
      }}
      onOpenChange={isOpen => setOpened(isOpen ? { rows: byName, selection: trash?.selection, parent: dock?.parent } : undefined)}
    >
      {children}
    </ContextMenu>
  );
};
