import { useContext, useLayoutEffect, useMemo, useRef, useState, type FC, type ReactNode, type RefObject } from "react";
import { CommandScope, CommandWindow, useCommandRegistry } from "@rouge-kit/commands";
import { Column, Dialog, Sidebar, SplitView, WindowFrame, type ItemEdit, type SidebarAction, type SidebarSection, type SplitViewPane } from "@rouge-kit/components";
import { layoutGrid, trash as trashIcon } from "@rouge-kit/icons";
import { plural, t, type Text } from "@rouge-kit/intl";
import { MAX_FILES } from "@rouge-kit/apps";
import { OpenWithFiles } from "@rouge-kit/open-with";
import { native, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { AppDialog } from "./appDialog.tsx";
import { AppsPane } from "./appsPane.tsx";
import { BROWSER_KEYMAP, BROWSER_MENUS } from "./commands.ts";
import { dragOffer } from "./dragOffer.ts";
import { FilesColumns } from "./filesColumns.tsx";
import { FilesCommands } from "./filesCommands.tsx";
import { FilesIcons } from "./filesIcons.tsx";
import { FilesMenu, type OpenActions } from "./filesMenu.tsx";
import { isOneKind } from "./fileKinds.ts";
import { FilesTable } from "./filesTable.tsx";
import { FilesToolbar } from "./filesToolbar.tsx";
import { FilesWindowDialog, FilesWindowTitle } from "./filesWindow.tsx";
import type { FolderSigns } from "./fileIcon.ts";
import type { FolderEntry, FolderSnapshot } from "./folderCache.ts";
import { folderIndex, renameTarget, searchMatch } from "./folderRows.ts";
import { FolderStatus } from "./folderStatus.tsx";
import { NameDialog } from "./nameDialog.tsx";
import { RemovalDialog } from "./removalDialog.tsx";
import { ListingHoldContext } from "./listingHold.ts";
import { OpenProblemDialog } from "./openProblemDialog.tsx";
import { extension, nameProblem, originalName, renameOptions, shownName } from "./rename.ts";
import { TransferFooter } from "./transfers.tsx";
import type { DockFoldersController } from "./useDockFolders.ts";
import { clipboardText } from "./clipboardText.ts";
import { APPS_PATH, childPath, columnPaths, HOME_PATH, isLookOnly, placeName } from "./accountPlaces.ts";
import { useAppsPlace } from "./useAppsPlace.ts";
import { useFileClipboard, type FileClipboardController } from "./useFileClipboard.ts";
import { useFileEdits, type FileEditProblem } from "./useFileEdits.ts";
import { useFileOpening } from "./useFileOpening.ts";
import { FolderCacheContext, useFolder } from "./useFolder.ts";
import { useFolderView } from "./useFolderView.ts";
import { useListSort } from "./useListSort.ts";
import { TrashDialog } from "./trashDialog.tsx";
import { TrashTable } from "./trashTable.tsx";
import { useTrash } from "./useTrash.ts";
import type { TrashRemovalController } from "./useTrashRemoval.ts";
import { useNavigation, type VisitHandler } from "./useNavigation.ts";
import { useTrashSelection, type TrashSelectionController } from "./useTrashSelection.ts";
import { useVolumeWindow } from "./useVolumeWindow.ts";
import type { ExternalVolume } from "./useExternalDisks.ts";
import { useSettledPlace } from "./useSettledPlace.ts";
import { useSweptSelection } from "./useSweptSelection.ts";
import { useWindowState } from "./useWindowState.ts";
import { TRASH_PATH, visibleSelection } from "./windowState.ts";

//
// Constants.
//

const MIN_SIDEBAR_WIDTH = 160;
const MAX_SIDEBAR_WIDTH = 320;
const ROOT_TITLE = t`Files`;

function editProblem(problem: FileEditProblem): Text {
  switch (problem) {
    case "exists": return t`An item with this name already exists.`;
    case "invalid": return t`This name contains an invalid character.`;
    case "tooLong": return t`Choose a shorter name.`;
    case "stale": return t`The folder or item has changed. Check the folder and try again.`;
    case "denied": return t`You don’t have permission to make this change.`;
    case "noSpace": return t`There isn’t enough space on the disk.`;
    case "unsupported": return t`This location doesn’t support this change.`;
    case "failed": return t`Files couldn’t make the change. Check the folder and try again.`;
    case "notSaved": return t`Files made the change but couldn’t save your new selection.`;
    case "changed": return t`Files made the change, but a different item now has that name.`;
    case "unverified": return t`Files made the change but couldn’t verify the result. Check the folder.`;
  }
}

function pasteProblem(problem: NonNullable<FileClipboardController["problem"]>): Text {
  if (problem.kind === "staleListing") { return editProblem("stale"); }
  if (problem.kind === "unsupported" || problem.kind === "canceled") { return editProblem("unsupported"); }
  if (problem.kind !== "failed") { return clipboardText(problem.kind); }
  if (problem.code === "ENOSPC" || problem.code === "EDQUOT") { return editProblem("noSpace"); }
  if (["EACCES", "EPERM", "EROFS"].includes(problem.code)) { return editProblem("denied"); }
  return editProblem("failed");
}

function trashReason(answer: TrashSelectionController["answer"]): Text | undefined {
  switch (answer?.kind) {
    case undefined: case "trashed": case "restored": return;
    case "noTrash": return t`Files can’t access Trash for this account. Try signing out and back in.`;
    case "exists": return t`Another item has the same name in the original folder. Rename that item, then choose Undo again.`;
    case "otherParent": return t`Files couldn’t verify the original folder.`;
    case "noRecord": return t`Files couldn’t verify where to put this item back.`;
    case "restoreChanged": case "restoreUnverified":
      return t`Files moved the item out of Trash but couldn’t verify it in the original folder. Check the folder.`;
    case "trashChanged": case "trashUnverified":
      return t`Files moved the item but couldn’t verify it in Trash. Check the original folder.`;
    case "staleListing": case "missing": case "otherItem": return editProblem("stale");
    case "invalidName": return editProblem("invalid");
    case "otherVolume": case "intoItself": case "unsupported": return editProblem("unsupported");
    case "failed":
      if (answer.code === "ENOSPC" || answer.code === "EDQUOT") {
        return editProblem("noSpace");
      }
      if (answer.code === "EACCES" || answer.code === "EPERM" || answer.code === "EROFS") {
        return editProblem("denied");
      }
      return editProblem("failed");
    case "unknown": return t`Files couldn’t confirm whether the item moved. Check the original folder.`;
    case "leftFolder": return t`You left the folder before it finished.`;
  }
}

// Several items: say how far it got and where it stopped, then why.
function trashProblem(answer: TrashSelectionController["answer"]): Text | undefined {
  const reason = trashReason(answer);
  const batch = answer?.batch;
  if (!reason || !batch) {
    return reason;
  }
  const { isRestore, done, total, name, isStillInTrash } = batch;
  // A batch always has two items or more, so "items" needs no other form.
  const summary = isRestore
    ? done ? t`Put back ${done} of ${total} items.` : t`Nothing was put back.`
    : done ? t`Moved ${done} of ${total} items to Trash.` : t`Nothing was moved to Trash.`;
  const place = isStillInTrash ? t`“${name}” is still in Trash.` : t`Stopped at “${name}”.`;
  return t`${summary} ${place} ${reason}`;
}

//
// Props.
//

interface FilesBrowserProps {
  readonly isAppWindow?: boolean;
  readonly initialColumn?: "modified" | "size";
  readonly size?: readonly [number, number];
  readonly sections: SidebarSection[];
  readonly favorites: ReadonlyMap<string, FolderEntry>;
  readonly homeListing: FolderSnapshot | undefined;
  readonly hasTrash: boolean;
  readonly dockAction: DockFoldersController["action"];
  readonly removal: TrashRemovalController;
  readonly actions: SidebarAction[];
  readonly sidebarWidth: number;
  readonly sidebarFocus: RefObject<boolean>;
  readonly isSidebarCollapsed: boolean;
  readonly openingVolume: string | undefined;
  readonly volume: ExternalVolume | undefined;
  readonly initialPath?: string;
  readonly ejectLabel: Text | undefined;
  readonly testID: string;
  /** The folders with a sign of their own. A disk has none. */
  readonly signs: FolderSigns;
  readonly menuBar?: ReactNode;
  /** A question over the window that is not the folder's. It waits while the folder asks its own. */
  readonly children?: ReactNode;
  readonly onNewWindow?: (path: string) => void;
  readonly onVisit?: VisitHandler;
  readonly onSearch?: () => void;
  readonly onResizeSidebar: (width: number) => void;
  readonly onCollapseSidebar: (isCollapsed: boolean) => void;
  readonly onOpenVolume: ((id: string) => void) | undefined;
  readonly onLeaveVolume: (() => void) | undefined;
  readonly onEject: (id: string) => void;
}

//
// Style.
//

const FolderPane = tiwi(Column)`
  grow
  min-h-0
`;

const RenameProblem = tiwi.text`
  text-xs
  text-danger
  whitespace-normal
`;

//
// Component.
//

export const FilesBrowser: FC<FilesBrowserProps> = props => {
  const {
    isAppWindow, initialColumn, size = [980, 600], sections, favorites, homeListing, hasTrash, dockAction, removal, actions,
    sidebarWidth, sidebarFocus, isSidebarCollapsed, openingVolume,
    volume, initialPath, ejectLabel, testID, signs: accountSigns, menuBar, children, onNewWindow, onVisit, onSearch, onResizeSidebar, onCollapseSidebar,
    onOpenVolume, onLeaveVolume, onEject,
  } = props;
  const registry = useCommandRegistry(BROWSER_KEYMAP, isAppWindow || menuBar ? BROWSER_MENUS : undefined);
  const home = useWindowState();
  const browser = useVolumeWindow(home, volume ? initialPath ?? "" : undefined);
  const { state } = browser;
  const { view, changeView } = useFolderView();
  const { path } = state;
  // Home, Apps and the signs are the account's. A disk has only what is on it.
  const signs = volume ? undefined : accountSigns;
  const navigation = useNavigation(browser, onVisit, onSearch, !volume);
  const { contentKey, search, canGoBack, canGoForward, hasParent, go, select, openFolder, step, parent, setSearch } = navigation;
  // Trash is not a folder here. Nothing that acts on a listing is given one.
  const isInTrash = path === TRASH_PATH;
  const isPlaceSettled = useSettledPlace(isInTrash);
  const { snapshot, preload, retry, byteTitle } = useFolder(isInTrash ? "" : path);
  const listed = isInTrash ? undefined : snapshot;
  const name = path.split("/").at(-1) ?? "";
  const folder = isInTrash ? t`Trash` : byteTitle || placeName(path) || name || volume?.name || ROOT_TITLE;

  const { sort, changeSort, rows, byName, details, status } = useListSort(browser, listed, search, initialColumn);
  const shown = visibleSelection(state, byName);
  const apps = useAppsPlace(!volume && path === APPS_PATH);
  const isApps = !!apps;
  const isLooking = !volume && isLookOnly(path);
  const single = shown.length === 1 ? byName.get(shown[0]) : undefined;
  const opening = useFileOpening(browser, listed, byName, shown, go);
  const { hasFileOpening } = opening;

  const edits = useFileEdits(state, listed, navigation, byName);
  const { editing, isSaving, problem } = edits;
  const cache = useContext(FolderCacheContext);
  const writer = !volume && cache && !("volumeOpening" in cache) ? cache.trash : undefined;
  const isTrashDisabled = !!editing || isSaving || !!problem || !!children || !!openingVolume;
  const trash = useTrashSelection(state, listed, byName, writer, isTrashDisabled, search);
  // A view brings a single selected row into view. What Undo put back is shown from its first row.
  const returned = trash.returned;
  const reveal = returned && rows.find(row => returned.has(row.name))?.name;
  const discarded = useTrash(isInTrash, state.selected, go, trash.forget);
  const matches = search ? searchMatch(search) : undefined;
  const discardedRows = discarded.items.filter(item => !matches || matches(item.label ?? item.name));
  const trashFailure = trashProblem(trash.answer);
  const isRestoreAsking = !!discarded.question || !!discarded.problem;
  const isTrashAsking = isRestoreAsking || !!removal.question || !!removal.problem;
  const isTrashBusy = trash.isPending || !!trashFailure;
  const pasteWriter = !volume && !isInTrash && cache && !("volumeOpening" in cache) ? cache.clipboard : undefined;
  // Trash has no listing here and no writer: nothing is copied from it or pasted into it.
  const clipboard = useFileClipboard(path, listed, byName, pasteWriter, isTrashDisabled, state.selected, select);
  // A drag out of the window copies what Copy copies: Trash and a disk offer nothing. Kept, so that a
  // long folder is not asked again at every render.
  const accountHome = pasteWriter?.home;
  // A drag to another app would hand it what no app is given: nothing leaves Apps or Config so.
  const offer = useMemo(() => accountHome && !isLookOnly(path) ? dragOffer(accountHome, path) : undefined, [accountHome, path]);
  // What the folder refused is said in the words a change of it already has.
  const pasteFailure = clipboard.problem && pasteProblem(clipboard.problem);
  // Move to Trash, Undo, Put Back and removal for good wait for each other, in every window.
  const isTrashWaiting = removal.isRemoving || removal.isPending || discarded.isPending || trash.isPending;
  const canUndo = !isTrashBusy && !isTrashWaiting && trash.canUndo;
  const [hasListFocus, setListFocus] = useState(false);
  const [listingHolds, setListingHolds] = useState(0);
  // While a drive is opening Files is still usable. A new edit, search or
  // visit there takes precedence over a late answer from the drive.
  const lastHome = useRef({ path, search, editing });
  useLayoutEffect(() => {
    const last = lastHome.current;
    if (openingVolume && (last.path !== path || last.search !== search || last.editing !== editing && editing)) {
      onLeaveVolume?.();
    }
    lastHome.current = { path, search, editing };
  }, [openingVolume, path, search, editing, onLeaveVolume]);
  const [initialName, setInitialName] = useState("");
  const [draft, setDraft] = useState("");
  const [isConfirming, setConfirming] = useState(false);
  const [error, setError] = useState<Text>();
  const renaming = editing && editing !== "newFolder" ? editing : undefined;
  const title = view === "columns" && single?.kind === "directory" ? single.label ?? single.name : folder;
  const setWindowTitle = useContext(FilesWindowTitle);
  const windowDialog = useContext(FilesWindowDialog);
  useLayoutEffect(() => { setWindowTitle?.(title); }, [setWindowTitle, title]);

  const names = editing && snapshot ? folderIndex(snapshot) : byName;
  const failure = problem && editProblem(problem);
  const hasCompleted = problem === "changed" || problem === "notSaved" || problem === "unverified";

  // Kit returns focus after an inline edit. After a dialog, focus only
  // the active folder in this visit, never an ancestor.
  const pane = useRef<HostNode>(null);
  const places = useRef<HostNode>(null);
  // A root change replaces the browser. Keep consecutive arrow keys in
  // Places when the previous browser had focus there.
  useLayoutEffect(() => {
    if (sidebarFocus.current && places.current) void native.focusFirst(places.current);
  }, [sidebarFocus]);
  const column = useRef<HostNode>(null);
  const pendingFocus = useRef<{ visit?: string; name: string } | undefined>(undefined);
  useLayoutEffect(() => {
    const target = pendingFocus.current;
    if (!target || isSaving) return;
    pendingFocus.current = undefined;
    const active = view === "columns" ? column.current : pane.current;
    if (!editing && !problem && target.visit === contentKey && state.selected.length === 1
      && state.selected[0] === target.name && active) {
      void native.focusFirst(active);
    }
  }, [isSaving, editing, problem, contentKey, state, view]);

  // Freeze the original field text while the listing changes behind the edit.
  const beginRename = (keys: readonly string[]) => {
    const target = renameTarget(byName, keys);
    if (target && edits.beginRename(keys)) {
      // Only List shortens unambiguous names before editing (D560).
      const text = shownName(target, view === "list" ? snapshot : undefined);
      setInitialName(text);
      setDraft(text);
      setConfirming(false);
      setError(undefined);
    }
  };
  const menuRename = edits.canCreate && !isTrashBusy ? beginRename : undefined;
  const saveName = (name: string) => {
    if (isConfirming || editing === "newFolder") {
      pendingFocus.current = { visit: contentKey, name };
    }
    setConfirming(false);
    edits.confirm(name);
  };

  // Keep the full original name in the warning even when the field hides its extension.
  const original = renaming?.label ?? renaming?.name ?? "";
  const previousExtension = renaming?.kind === "file" ? extension(originalName(renaming)) : "";
  const review = (text: string) => {
    const { proposed, both } = renaming ? renameOptions(renaming, text, initialName) : { proposed: text };
    const proposedProblem = renaming ? nameProblem(names, proposed, original) : undefined;
    const otherProblem = both ? nameProblem(names, both, original) : proposedProblem;
    const suffix = extension(proposed);
    const changesExtension = !!previousExtension && suffix.toLowerCase() !== previousExtension.toLowerCase();
    return { proposed, both, proposedProblem, otherProblem, suffix, changesExtension };
  };
  const { proposed, both, proposedProblem, otherProblem, suffix: nextExtension } = review(draft);
  const bothExtensions = both?.slice(proposed.length - nextExtension.length);
  // Blur can submit the field in the same click as a navigation command.
  const holdEdit = isTrashBusy || isSaving || !!problem || editing === "newFolder" || !!renaming && (isConfirming || draft !== initialName);

  // Unmount the field while the modal owns focus. On Cancel, reopen the
  // draft with the new suffix selected or the caret where it was removed.
  const edit: ItemEdit | undefined = renaming && !isConfirming && !isSaving ? {
    item: renaming.name,
    label: t`New name`,
    text: draft,
    initialSelection: draft === initialName
      ? { start: 0, end: initialName.endsWith(previousExtension) ? initialName.length - previousExtension.length : initialName.length }
      : failure ? { start: 0, end: draft.length }
      : { start: proposed.length - Math.max(0, nextExtension.length - 1), end: proposed.length },
    error: error ?? failure,
    onChange: text => {
      edits.clearProblem();
      setDraft(text);
      setError(undefined);
    },
    onCommit: next => {
      if (failure && next === draft) return;
      setDraft(next);
      const result = review(next);
      if (result.proposed === original && !result.both) {
        edits.cancel();
      } else if (result.proposedProblem && result.otherProblem) {
        setError(result.proposedProblem);
      } else if (result.changesExtension) {
        setError(undefined);
        setConfirming(true);
      } else {
        saveName(result.proposed);
      }
    },
    onCancel: edits.cancel,
  } : undefined;

  const selectRows = (keys: string[]) => {
    if (holdEdit) {
      return;
    }
    select(keys);
    if (keys.length === 1 && byName.get(keys[0])?.kind === "directory") {
      const target = childPath(path, keys[0]);
      // In Columns a selected folder shows what it holds at once. Home's Trash shows the Trash.
      if (target !== TRASH_PATH) preload(target);
      else if (view === "columns") go(TRASH_PATH);
    }
  };
  // A drag over the rows is drawn as it goes and saved at its end. Until then the saved selection is
  // not the one on screen, and nothing acts on it.
  const sweep = useSweptSelection(state.selected, holdEdit ? undefined : `${view}/${contentKey}/${search}`, selectRows);
  const drawnRows = sweep.drawn.filter(name => byName.has(name));
  const chosenKeys = new Set(isInTrash ? sweep.drawn : []);
  const chosen = discardedRows.filter(item => chosenKeys.has(item.id));
  const clipboardActions = pasteWriter && !isTrashDisabled && !sweep.isSweeping ? {
    selection: state.selected,
    canPaste: clipboard.canPaste,
    canCopy: clipboard.canCopy,
    onCopy: clipboard.copy,
    onPaste: clipboard.paste,
  } : undefined;
  const trashActions = writer && !isLooking && !isTrashDisabled && !isTrashBusy && !sweep.isSweeping && !removal.isRemoving && !removal.isPending ? {
    selection: state.selected,
    canMove: isPlaceSettled && trash.canMove,
    canMoveItems: trash.canMoveItems,
    onMove: trash.move,
  } : undefined;
  const renameSelection = edits.canRename && !isTrashBusy && !sweep.isSweeping ? () => beginRename(state.selected) : undefined;
  // A folder is visited, a file goes to its app. Several are opened only when all of them are files.
  const canOpen = (keys: readonly string[]) => {
    if (holdEdit || sweep.isSweeping) { return false; }
    if (keys.length === 1) {
      const kind = byName.get(keys[0])?.kind;
      return kind === "directory" || kind === "file" && hasFileOpening;
    }
    return opening.canOpenSelection && keys.length === shown.length && keys.every(key => shown.includes(key));
  };
  const open = (keys: readonly string[]) => {
    if (!canOpen(keys)) { return; }
    if (keys.length > 1) {
      opening.openSelection();
    } else if (byName.get(keys[0])?.kind === "directory") {
      openFolder(keys[0], snapshot);
    } else {
      // A menu can be for a row that was not selected. The Open is for the row it names.
      const current = browser.get();
      if (current && (current.selected.length !== 1 || current.selected[0] !== keys[0])) { select([keys[0]]); }
      opening.open(keys);
    }
  };
  // Open With asks about files of one kind, named in a menu of theirs or selected.
  const canOpenWith = (keys: readonly string[]) => {
    const items = keys.map(key => byName.get(key));
    return !holdEdit && !editing && !sweep.isSweeping && hasFileOpening
      && keys.length > 0 && keys.length <= MAX_FILES && (keys.length === 1 || keys.every(key => shown.includes(key)))
      && items.every(item => item?.kind === "file") && isOneKind(items.map(item => item!.name));
  };
  const openWith = (keys: readonly string[]) => {
    if (!canOpenWith(keys)) { return; }
    const current = browser.get();
    if (keys.length === 1 && current && (current.selected.length !== 1 || current.selected[0] !== keys[0])) { select([keys[0]]); }
    opening.openWith(keys.map(key => byName.get(key)!));
  };
  const openActions: OpenActions = { selection: shown, canOpen, onOpen: open, canOpenWith, onOpenWith: openWith };
  const listingID = view === "columns" ? `${testID}-columns-${columnPaths(path).length - 1}`
    : view === "icons" ? `${testID}-icons` : `${testID}-table`;
  const emptyContent = rows.length === 0 && (
    <FolderStatus
      isLoading={snapshot === undefined}
      error={snapshot?.error}
      isDisabled={holdEdit}
      testID={`${listingID}-empty`}
      onClearSearch={search ? () => setSearch("") : undefined}
      onParent={hasParent ? parent : undefined}
      onRetry={retry}
    />
  );
  const selectedCount = isInTrash ? chosen.length : drawnRows.length;
  const count = isInTrash ? discardedRows.length : rows.length;
  const installed = apps?.entries.filter(app => app.isInstalled).length ?? 0;
  const uninstalled = (apps?.entries.length ?? 0) - installed;
  const tally = selectedCount ? t`${plural(selectedCount, { one: "# item selected", other: "# items selected" })}`
    : t`${plural(count, { one: "# item", other: "# items" })}`;
  const counts = isInTrash && discarded.status !== "ready"
    ? discarded.status === "loading" ? t`Opening…` : t`Unavailable`
    : isInTrash && removal.isRemoving ? t`Deleting…`
    : isInTrash ? tally
    : apps?.status === "loading" ? t`Opening…`
    : apps?.status === "unavailable" ? t`Unavailable`
    : apps && apps.removed !== "known" && !uninstalled ? t`${installed} installed`
    : isApps ? t`${installed} installed, ${uninstalled} uninstalled`
    : snapshot === undefined || opening.isOpening ? t`Opening…`
    : snapshot.error ? t`Unavailable`
    : status === "size" ? t`Sorting by size…`
    : status === "modified" ? t`Sorting by date…`
    : status === "stopped" ? t`Sort stopped. Showing name order.`
    : status === "partial" ? t`Some details unavailable`
    : tally;

  const subtitle = volume?.isReadOnly || !isApps && isLooking
    ? t`Read Only · ${counts}` : counts;
  const selectedVolume = volume && `disk-${volume.id}`;
  // An app's data is still a place in Apps.
  const placePath = path.startsWith(`${APPS_PATH}/`) ? APPS_PATH : path || "/";
  const homePlace = placePath === APPS_PATH ? APPS_PATH : sections[0].items.find(item => item.id === placePath)?.id;
  const selectedPlace = isInTrash ? TRASH_PATH : openingVolume ? `disk-${openingVolume}`
    : selectedVolume ? (path ? null : selectedVolume) : homePlace ?? null;

  // Everything in Trash, also what a search leaves out of the list.
  const emptyTrash = discarded.status === "ready" && discarded.items.length && !isTrashWaiting
    ? () => removal.askToEmpty(discarded.items) : undefined;
  const ejectDisk = !holdEdit && selectedVolume && ejectLabel ? () => onEject(selectedVolume) : undefined;
  // With the keyboard outside the list (the sidebar), Select All takes it there, so that the keys
  // pressed next act on what is selected. In the list, the list's own comes first.
  const selectable = isInTrash ? discardedRows.map(item => item.id) : rows.map(row => row.name);
  const selectShown = !holdEdit && !editing && !listingHolds && selectable.length && !(isInTrash && isTrashWaiting) ? () => {
    selectRows(selectable);
    const list = !isInTrash && view === "columns" ? column.current : pane.current;
    if (list) {
      void native.focusFirst(list);
    }
  } : undefined;
  const goTo = (target: string) => {
    onLeaveVolume?.();
    if (volume) home.update({ path: target, selected: [] });
    else go(target);
  };

  const panes: SplitViewPane[] = [
    {
      id: "sidebar",
      label: t`Sidebar`,
      width: Math.max(MIN_SIDEBAR_WIDTH, Math.min(MAX_SIDEBAR_WIDTH, sidebarWidth)),
      minWidth: MIN_SIDEBAR_WIDTH,
      maxWidth: MAX_SIDEBAR_WIDTH,
      isSidebar: true,
      isCollapsible: true,
      isCollapsed: isSidebarCollapsed,
      content: (
        <FolderPane role="none" ref={places} onFocusWithin={hasFocus => { sidebarFocus.current = hasFocus; }}>
          <CommandScope name="sidebar" isFocusScope className="grow">
            <FilesMenu
              byName={favorites}
              dock={!editing && !holdEdit && homeListing && !homeListing.error
                ? { parent: "", listing: homeListing, action: dockAction } : undefined}
              testID={`${testID}-sidebar-folder-menu`}
              onRename={undefined}
              onRenameSelection={undefined}
            >
              <Sidebar
                label={t`Places`}
                sections={[...sections, {
                  id: "locations", title: t`Locations`,
                  items: [
                    { id: APPS_PATH, label: t`Apps`, icon: layoutGrid, actions: [] },
                    ...hasTrash ? [{ id: TRASH_PATH, label: t`Trash`, icon: trashIcon, actions: [] }] : [],
                  ],
                }]}
                selected={selectedPlace}
                actions={actions}
                actionsShown="always"
                testID={`${testID}-sidebar`}
                onSelect={id => {
                  if (holdEdit) return;
                  if (id.startsWith("disk-")) {
                    if (id === selectedVolume) go("");
                    else onOpenVolume?.(id.slice(5));
                    return;
                  }
                  goTo(id === "/" ? "" : id);
                }}
                onAction={id => {
                  if (!holdEdit) onEject(id);
                }}
              />
            </FilesMenu>
          </CommandScope>
          <TransferFooter.Consumer>{footer => footer}</TransferFooter.Consumer>
        </FolderPane>
      ),
    },
    {
      id: "content",
      label: t`Files`,
      minWidth: 480,
      focusTarget: column,
      content: (
        <FolderPane ref={pane} role="none" testID={`${testID}-table-pane`} onFocusWithin={setListFocus}>
          <CommandScope name="table" isFocusScope className="grow">
            {isApps && apps && view !== "columns" ? (
              <AppsPane
                apps={apps}
                view={view}
                search={search}
                sort={sort}
                testID={`${testID}-apps`}
                onSort={changeSort}
              />
            ) : isInTrash ? (
              <TrashTable
                rows={discardedRows}
                selected={chosen}
                status={discarded.status}
                isSearching={!!search}
                isBusy={isTrashWaiting || sweep.isSweeping}
                isSweeping={sweep.isSweeping}
                hasListFocus={hasListFocus}
                isPlaceSettled={isPlaceSettled}
                testID={`${testID}-trash`}
                onSelect={sweep.change}
                onPutBack={discarded.putBack}
                onDelete={items => removal.askToDelete(items, discarded.items)}
                onEmpty={emptyTrash}
                onRetry={discarded.retry}
              />
            ) : view === "icons" ? (
              <FilesMenu
                byName={byName}
                trash={trashActions}
                clipboard={clipboardActions}
                hasListFocus={hasListFocus}
                testID={`${listingID}-context`}
                open={openActions}
                onRename={menuRename}
                onRenameSelection={renameSelection}
              >
                <FilesIcons
                  path={path}
                  contentKey={contentKey}
                  title={folder}
                  snapshot={snapshot}
                  rows={rows}
                  byName={byName}
                  selected={drawnRows}
                  reveal={reveal}
                  sort={sort}
                  edit={edit}
                  isBusy={holdEdit}
                  isSweeping={sweep.isSweeping}
                  hasFileOpening={hasFileOpening}
                  signs={signs}
                  canOpenSelection={opening.canOpenSelection}
                  offer={offer}
                  emptyContent={emptyContent}
                  testID={listingID}
                  onSelect={sweep.change}
                  onOpen={open}
                />
              </FilesMenu>
            ) : view === "columns" ? (
              <FilesColumns
                hasFileOpening={hasFileOpening}
                signs={signs}
                path={path}
                contentKey={contentKey}
                title={folder}
                snapshot={snapshot}
                rows={rows}
                byName={byName}
                selected={shown}
                reveal={reveal}
                entry={single}
                sort={sort}
                edit={edit}
                isBusy={holdEdit}
                emptyContent={emptyContent}
                activePaneRef={column}
                trash={trashActions}
                clipboard={clipboardActions}
                testID={`${testID}-columns`}
                onSelect={sweep.change}
                canOpen={canOpen}
                onOpen={open}
                canOpenWith={canOpenWith}
                onOpenWith={openWith}
                onOpenIn={(keys, visited) => {
                  if (!holdEdit) {
                    opening.open(keys, visited);
                  }
                }}
                onRename={menuRename}
                onRenameSelection={renameSelection}
                onVisit={(target, keys) => {
                  if (!holdEdit) {
                    // Home's Trash, selected in a column to the left.
                    if (target === HOME_PATH && keys?.[0] === "trash") go(TRASH_PATH);
                    else go(target, keys);
                  }
                }}
              />
            ) : (
              <FilesMenu
                byName={byName}
                trash={trashActions}
                clipboard={clipboardActions}
                hasListFocus={hasListFocus}
                dock={!volume && !editing && !holdEdit && snapshot && !snapshot.error ? {
                  parent: path, listing: snapshot,
                  action: (parent, key, listing) => browser.get()?.path === parent ? dockAction(parent, key, listing) : undefined,
                } : undefined}
                testID={`${listingID}-context`}
                open={openActions}
                onRename={menuRename}
                onRenameSelection={renameSelection}
              >
                <FilesTable
                  path={path}
                  contentKey={contentKey}
                  title={folder}
                  snapshot={snapshot}
                  rows={rows}
                  details={details}
                  byName={byName}
                  selected={drawnRows}
                  reveal={reveal}
                  sort={sort}
                  edit={edit && { ...edit, row: edit.item, column: "name" }}
                  isBusy={holdEdit}
                  isSweeping={sweep.isSweeping}
                  hasFileOpening={hasFileOpening}
                  signs={signs}
                  canOpenSelection={opening.canOpenSelection}
                  offer={offer}
                  emptyContent={emptyContent}
                  testID={listingID}
                  onSelect={sweep.change}
                  onSort={next => {
                    if (!holdEdit) {
                      changeSort(next);
                    }
                  }}
                  onOpen={open}
                />
              </FilesMenu>
            )}
          </CommandScope>
        </FolderPane>
      ),
    },
  ];

  return (
    <CommandWindow registry={registry}>
      {menuBar}
      <WindowFrame
        title={title}
        isAppWindow={isAppWindow}
        width={size[0]}
        height={size[1]}
        toolbar={
          <FilesToolbar
            title={title}
            subtitle={subtitle}
            search={search}
            canFind={!editing && !holdEdit}
            canGoBack={!holdEdit && (canGoBack || !!volume)}
            canGoForward={!holdEdit && canGoForward}
            hasParent={!holdEdit && hasParent}
            diskAction={ejectDisk && ejectLabel ? { label: ejectLabel, onPress: ejectDisk } : undefined}
            trashActions={isInTrash ? {
              onPutBack: chosen.length && chosen.every(item => item.folder !== undefined) && !isTrashWaiting && !sweep.isSweeping
                ? () => discarded.putBack(chosen) : undefined,
              onEmpty: emptyTrash,
            } : undefined}
            actions={{
              view,
              isSidebarVisible: !isSidebarCollapsed,
              canCreate: edits.canCreate && !isTrashBusy,
              onToggleSidebar: () => onCollapseSidebar(!isSidebarCollapsed),
              onChangeView: editing || holdEdit ? undefined : changeView,
              onNewWindow: holdEdit || !onNewWindow ? undefined : () => {
                const current = browser.get();
                if (current) onNewWindow(current.path);
              },
              onNewFolder: edits.beginCreate,
              onUndo: canUndo ? trash.undo : undefined,
            }}
            testID={`${testID}-toolbar`}
            grouping={isApps && apps && view !== "columns" ? {
              isByStatus: apps.isGroupedByStatus, onChange: apps.groupByStatus,
            } : undefined}
            onStep={by => {
              if (by === -1 && !canGoBack && volume) onLeaveVolume?.();
              else step(by);
            }}
            onParent={parent}
            onSearch={value => {
              if (!holdEdit) setSearch(value);
            }}
          />
        }
        layout="unified"
        testID={testID}
      >
        <FilesCommands
          view={view}
          isSidebarVisible={!isSidebarCollapsed}
          onToggleSidebar={() => onCollapseSidebar(!isSidebarCollapsed)}
          onChangeView={isInTrash || editing || holdEdit ? undefined : changeView}
          // A place is off while the window is there.
          onGoHome={!holdEdit && (volume || path !== HOME_PATH) ? () => goTo(HOME_PATH) : undefined}
          onGoFiles={!holdEdit && (volume || path) ? () => goTo("") : undefined}
          onGoApps={!holdEdit && (volume || path !== APPS_PATH) ? () => goTo(APPS_PATH) : undefined}
          onGoTrash={!holdEdit && hasTrash && !isInTrash ? () => goTo(TRASH_PATH) : undefined}
          onEject={ejectDisk}
          onPaste={clipboardActions?.canPaste && !listingHolds ? clipboardActions.onPaste : undefined}
          onSelectAll={selectShown}
        />
        <ListingHoldContext.Provider value={setListingHolds}>
          <SplitView
            panes={panes}
            testID={`${testID}-split`}
            onResize={(_, next) => onResizeSidebar(next)}
            onCollapsedChange={(_, isCollapsed) => onCollapseSidebar(isCollapsed)}
          />
        </ListingHoldContext.Provider>
        {isConfirming && renaming ? (
          <CommandScope name="extension" isModal>
            <Dialog
              title={nextExtension ? t`Change File Extension?` : t`Remove File Extension?`}
              description={both
                ? t`Rename “${original}” to “${proposed}” or “${both}”? Changing the extension won’t convert the file.`
                : nextExtension ? t`Rename “${original}” to “${proposed}”? Changing the extension won’t convert the file.`
                : t`Rename “${original}” to “${proposed}”? Without “${previousExtension}”, apps may not recognize the file.`}
              confirmLabel={!nextExtension ? t`Remove Extension`
                : nextExtension.length > 12 ? t`Use New Extension` : t`Use “${nextExtension}”`}
              alternate={both ? {
                label: bothExtensions && bothExtensions.length <= 12
                  ? t`Keep “${bothExtensions}”` : t`Keep Both Extensions`,
                isDisabled: !!otherProblem,
                onPress: () => {
                  if (!otherProblem) {
                    saveName(both);
                  }
                },
              } : undefined}
              isConfirmDisabled={!!proposedProblem}
              testID={`${testID}-extension`}
              onConfirm={() => {
                if (!proposedProblem) {
                  saveName(proposed);
                }
              }}
              onCancel={() => setConfirming(false)}
            >
              {both && (proposedProblem || otherProblem) ? (
                <RenameProblem role="status">
                  {names.has(proposed) ? t`“${proposed}” is already in use.` : names.has(both)
                    ? t`“${both}” is already in use.` : proposedProblem ?? otherProblem}
                </RenameProblem>
              ) : undefined}
            </Dialog>
          </CommandScope>
        ) : undefined}
        {editing === "newFolder" ? (
          <NameDialog
            folder={folder}
            names={names}
            error={failure}
            isSaving={isSaving}
            testID={`${testID}-name`}
            onChange={edits.clearProblem}
            onSave={saveName}
            onCancel={edits.cancel}
          />
        ) : undefined}
        {failure && !editing ? (
          <CommandScope name="change" isModal>
            <Dialog
              title={hasCompleted ? t`Change Made` : t`Couldn’t Make Change`}
              description={failure}
              testID={`${testID}-change`}
              onConfirm={edits.clearProblem}
            />
          </CommandScope>
        ) : undefined}
        {pasteFailure && !editing && !failure && !trashFailure ? (
          <CommandScope name="paste" isModal>
            <Dialog
              title={t`Couldn’t Make Change`}
              description={pasteFailure}
              testID={`${testID}-paste-problem`}
              onConfirm={clipboard.clearProblem}
            />
          </CommandScope>
        ) : undefined}
        {trashFailure && !editing && !failure ? (
          <CommandScope name="trash" isModal>
            <Dialog
              title={trash.answer?.kind === "noTrash" ? t`Trash Unavailable` : t`Trash`}
              description={trashFailure}
              testID={`${testID}-trash-problem`}
              onConfirm={trash.clearAnswer}
            />
          </CommandScope>
        ) : undefined}
        {(discarded.question || discarded.problem) && !trashFailure ? (
          <TrashDialog
            question={discarded.question}
            problem={discarded.problem}
            testID={`${testID}-restore`}
            onConfirm={discarded.confirm}
            onCancel={discarded.cancel}
          />
        ) : undefined}
        {(removal.question || removal.problem) && !trashFailure && !isRestoreAsking ? (
          <RemovalDialog
            question={removal.question}
            problem={removal.problem}
            testID={`${testID}-removal`}
            onConfirm={() => removal.confirm(trash.forget)}
            onCancel={removal.cancel}
          />
        ) : undefined}
        {/* A question or problem of opening waits behind the Trash's, which the person just asked for. */}
        {opening.problem && !editing && !failure && !trashFailure && !isTrashAsking && !pasteFailure ? (
          <OpenProblemDialog problem={opening.problem} testID={`${testID}-open-problem`} onDismiss={opening.dismiss} />
        ) : undefined}
        {/* Open With stays until it has said what came of it, and holds the window only while it asks.
            Once chosen it draws nothing, and taken away it would ask again: it stays. */}
        {opening.question && (opening.isOpening || !editing && !failure && !trashFailure && !isTrashAsking && !pasteFailure) ? (
          <CommandScope name="openWith" isModal={!opening.isOpening}>
            <OpenWithFiles
              key={opening.question.id}
              paths={opening.question.paths}
              onChosen={opening.chosen}
              onDone={opening.done}
            />
          </CommandScope>
        ) : undefined}
        {isConfirming && renaming || editing === "newFolder" || failure || trashFailure || isTrashAsking || pasteFailure
          || opening.problem || opening.question && !opening.isOpening ? undefined : children}
        {apps?.prompt ? (
          <AppDialog
            key={`${apps.prompt.app.id}:${apps.prompt.app.revision}:${apps.prompt.question}`}
            apps={apps}
            current={apps.prompt.app}
            question={apps.prompt.question}
            testID={`${testID}-apps`}
            onShowFolder={app => go(`${APPS_PATH}/${app.id}`)}
          />
        ) : undefined}
        {windowDialog}
      </WindowFrame>
    </CommandWindow>
  );
};
