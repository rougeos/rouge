import { useContext, useEffect, useLayoutEffect, useMemo, useRef, useState, useSyncExternalStore, type ContextType, type Dispatch, type FC, type SetStateAction } from "react";
import { entry } from "@rouge-kit/canvas";
import { CommandScope, CommandWindow, useCommandRegistry } from "@rouge-kit/commands";
import { BROWSER_KEYMAP } from "./commands.ts";
import { Column, CutTextTooltip, Dialog, Preview, WindowFrame } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import type { OpenWithFile } from "@rouge-kit/open-with/asked";
import { OpenWithDialog } from "@rouge-kit/open-with/dialog";
import { fake, Fakes, realOf, type Fake } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { isInDock, type DockFolder } from "@rouge-kit/system/dock-folders";
import { Files, type FilesProps } from "./files.tsx";
import type { EntryDetails, FolderEntry, FolderSnapshot } from "./folderCache.ts";
import type { FolderCopyResult } from "./folderCopy.ts";
import { isConfirmed, numberedName, TransferQueue, type QueuedTransfer, type TransferProducer } from "./transferQueue.ts";
import { TransferRow } from "./transferRow.tsx";
import { transferCount } from "./transferText.ts";
import { useIsTransferWindowDue } from "./useIsTransferWindowDue.ts";
import { useTransfers, type TransferEvidence } from "./useTransfers.ts";
import { useTransferWindow } from "./useTransferWindow.ts";
import { renameTarget } from "./folderRows.ts";
import { useDockFolders } from "./useDockFolders.ts";
import { useFileOpening, type OpenProblem } from "./useFileOpening.ts";
import { useExternalDisks, type ExternalDisk } from "./useExternalDisks.ts";
import { clipboardText, type ClipboardProblem } from "./clipboardText.ts";
import type { ClipboardWriter } from "./useFileClipboard.ts";
import { useSystemClipboard, type SystemClipboardController } from "./useSystemClipboard.ts";
import { useFileEdits } from "./useFileEdits.ts";
import { FolderCacheContext, useFolder, type FolderPictures } from "./useFolder.ts";
import { useFolderView } from "./useFolderView.ts";
import { useNavigation } from "./useNavigation.ts";
import { useSidebar } from "./useSidebar.ts";
import { useStandardFolders } from "./useStandardFolders.ts";
import { TrashTable } from "./trashTable.tsx";
import { useTrash, type DiscardedItem, type TrashQuestion } from "./useTrash.ts";
import { useTrashPlace } from "./useTrashPlace.ts";
import { useTrashRemoval, type RemovalQuestion } from "./useTrashRemoval.ts";
import { useTrashSelection, type TrashSelectionController } from "./useTrashSelection.ts";
import { useVisibleDetails } from "./useVisibleDetails.ts";
import { useWindowState } from "./useWindowState.ts";
import { TRASH_PATH, type FilesView, type WindowState } from "./windowState.ts";
import { FilesWindowDialog } from "./filesWindow.tsx";
import { WindowStorageDialog } from "./windowStorageDialog.tsx";

//
// Constants.
//

// Only invented names. A trailing slash denotes a directory and @ denotes a link.
const CONTENTS = new Map<string, readonly string[]>([
  ["", [
    ".archive/", ".profile", "Desktop/", "Documents/", "Downloads/",
    "Projects/", "Book list.txt", "Garden plan.pdf", "Lake at dusk.jpg", "Latest sketches@",
    "Recordings.zip", "Weekend notes.md",
  ]],
  [".archive", ["2025.zip", "2026.zip"]],
  ["Desktop", ["Checklist.md", "Map.png"]],
  ["Documents", ["Garden/", "Receipts/", "Reading list.txt", "Trip itinerary.pdf", ".index"]],
  ["Documents/Garden", ["Planting calendar.pdf", "Seed list.txt", "Sketch.png"]],
  ["Documents/Receipts", []],
  ["Projects", ["Atlas/", "Sketches/", ".gitignore", "Notes.md"]],
  ["Projects/Atlas", ["Maps/", "Index.md", "Legend.png"]],
  ["Projects/Atlas/Maps", ["North.png", "South.png"]],
  ["Projects/Sketches", ["Front.png", "Side.png"]],
]);

export function entries(items: readonly string[]) {
  return items.map((item): FolderEntry => ({
    name: item.replace(/[/@]$/, ""),
    kind: item.endsWith("/") ? "directory" : item.endsWith("@") ? "symlink" : "file",
  }));
}

export const FOLDERS = new Map<string, readonly FolderEntry[]>(Array.from(CONTENTS, ([path, items]) => [path, entries(items)]));

// T1133. Local calendar times in a generated batch of downloads. These
// figures describe the entries themselves, without reading a real folder.
const stamp = (day: number, hour: number, minute: number) => new Date(2026, 11, day, hour, minute).getTime();
interface SampleEntry extends FolderEntry {
  readonly modified?: number | "unknown";
  readonly size?: number;
}

const DOWNLOADS: readonly SampleEntry[] = [
  { name: "Field notes", kind: "directory", modified: stamp(20, 15, 27) },
  { name: "Coast map 2.pdf", kind: "file", modified: stamp(21, 11, 36), size: 2170000 },
  { name: "Coast map 10.pdf", kind: "file", modified: stamp(23, 14, 7), size: 3940000 },
  { name: "Coast map 11.pdf", kind: "file", modified: stamp(23, 16, 19), size: 3650000 },
  { name: "Coast at dusk.jpg", kind: "file", modified: stamp(22, 9, 3), size: 6240000 },
  { name: "City guide.pdf", kind: "file", modified: stamp(17, 9, 8), size: 16700000 },
  { name: "Cliff walk.gpx", kind: "file", modified: stamp(19, 8, 20), size: 24000 },
  { name: "Ferry times.pdf", kind: "file", modified: stamp(21, 17, 4), size: 194000 },
  { name: "Field recordings.zip", kind: "file", modified: stamp(22, 11, 32), size: 1840000000 },
  { name: "Harbor plan.png", kind: "file", modified: stamp(22, 11, 32), size: 940000 },
  { name: "Packing list.txt", kind: "file", modified: stamp(18, 10, 2), size: 285 },
  { name: "Route notes.md", kind: "file", modified: stamp(23, 9, 48), size: 0 },
  { name: "Survey of the north coast and surrounding islands.pdf", kind: "file", modified: stamp(16, 13, 41), size: 24500000 },
  { name: "Tide chart.pdf", kind: "file", modified: stamp(20, 8, 47), size: 194000 },
  { name: "Trail photos.zip", kind: "file", modified: "unknown" },
  { name: "Weather.csv", kind: "file", modified: stamp(21, 14, 0), size: 12200 },
];

FOLDERS.set("Downloads", DOWNLOADS);
const EXAMPLES = new Map(FOLDERS);
EXAMPLES.set("", [
  ...(FOLDERS.get("") ?? []),
  ...["Map.jpg", "Map.pdf", "Report.pdf.sh", "Setup.sh", "Sunset.edit.jpg", "Trail.png.jpg", "Work.sample"]
    .map((name): FolderEntry => ({ name, kind: "file" })),
]);

export function readings(snapshot: FolderSnapshot | undefined) {
  const result = new Map<string, EntryDetails | undefined>();
  snapshot?.entries.forEach(({ name, kind, modified, size }: SampleEntry, index) => {
    result.set(name, modified === "unknown" ? undefined : {
      mtimeNs: BigInt(modified ?? stamp(21, 10, index)) * 1_000_000n,
      size: kind === "file" ? BigInt(size ?? 127000 * (index + 1)) : undefined,
    });
  });
  return result;
}

// What is opened is made up, and so is each answer: nothing is started and no file is read.
const OPENABLE = new Map(FOLDERS);
OPENABLE.set("", [...(FOLDERS.get("") ?? []), ...entries(["Field recorder.AppImage"])]);

function openingFake(
  initial: OpenProblem | undefined, onOpen: (name: string) => void,
): Fake {
  return fake(useFileOpening, function usePreviewOpening(_view, _snapshot, byName) {
    const [problem, setProblem] = useState(initial);
    return {
      hasFileOpening: true, canOpenSelection: false, problem,
      question: undefined, isOpening: false, chosen: () => {}, done: () => {},
      open: keys => onOpen(byName.get(keys[0])?.label ?? keys[0]),
      openSelection: () => {},
      openWith: () => {},
      dismiss: () => setProblem(undefined),
    };
  });
}

const HOME: WindowState = { path: "", selected: [], direction: "ascending" };
export const LIST: WindowState = { path: "Downloads", selected: ["Coast map 11.pdf"], direction: "ascending" };
const WINDOW = { group: "Apps/Files", size: [1028, 648], padding: 24, background: "sunken" } as const;
const MINIMUM = [680, 360] as const;
const COMPACT = { ...WINDOW, size: [728, 408] } as const;
const DISK_STAGE = { ...WINDOW, group: "Apps/Files/External disks" } as const;

// T2885. Two reports of one name, notes with no record and a folder whose
// removal was interrupted.
const TRASH_STAGE = { ...WINDOW, group: "Apps/Files/Trash" } as const;
const IN_TRASH: WindowState = { ...HOME, path: TRASH_PATH, selected: ["Report 2.pdf"] };

function discardedItem(
  id: string, name: string, folder: string | undefined, trashedAt: number, size: number | undefined,
): DiscardedItem {
  const kind = size === undefined ? "directory" : "file";
  return { id, name, folder, trashedAt, size, kind, identity: undefined, target: undefined };
}

export const DISCARDED: readonly DiscardedItem[] = [
  discardedItem("Report.pdf", "Report.pdf", "Documents", stamp(29, 9, 12), 820000),
  discardedItem("Report 2.pdf", "Report.pdf", "Downloads", stamp(28, 16, 32), 1650000),
  discardedItem("Meeting notes.txt", "Meeting notes.txt", undefined, stamp(27, 14, 5), 1824),
  { ...discardedItem("Trip photos", "Trip photos", "", stamp(23, 9, 55), undefined), isPartial: true },
  discardedItem("Garden plan.pdf", "Garden plan.pdf", "", stamp(22, 11, 47), 3200000),
];

// A file, a file of no known folder and a folder, as one selection.
const SEVERAL = [DISCARDED[0], DISCARDED[3], DISCARDED[4]];

// T2032. The sample service has confirmed that Travel is safe to unplug.
const DISKS: readonly ExternalDisk[] = [
  {
    id: "d1", name: "Field SSD", status: "ready",
    volumes: [
      { id: "v1", name: "Studio", isReadOnly: false },
      { id: "v2", name: "Archive", isReadOnly: true },
    ],
  },
  {
    id: "d2", name: "USB Drive", status: "unused",
    volumes: [{ id: "v3", name: "Travel", isReadOnly: false }],
  },
];

// T2031. Two drives. Preview has something open on Backup.
const TWO_DRIVES: readonly ExternalDisk[] = [
  { id: "d5", name: "Backup", status: "ready", volumes: [{ id: "v1", name: "Backup", isReadOnly: false }] },
  { id: "d2", name: "Travel", status: "ready", volumes: [{ id: "v3", name: "Travel", isReadOnly: false }] },
];
const IN_USE = TWO_DRIVES[0];

const FAILING = TWO_DRIVES[1];

// Long enough to see the eject button at work.
const EJECT_TIME = 1500;

// Each drive keeps its number when the other leaves.
const MATCHING_DISKS: readonly ExternalDisk[] = [
  {
    id: "d3", name: "Atlas 7", number: 1, status: "ready",
    volumes: [
      { id: "v4", name: "Studio", isReadOnly: false },
      { id: "v5", name: "Archive", isReadOnly: true },
    ],
  },
  {
    id: "d4", name: "Atlas 7", number: 2, status: "ready",
    volumes: [
      { id: "v6", name: "Studio", isReadOnly: false },
      { id: "v7", name: "Archive", isReadOnly: true },
    ],
  },
];

// Open folders and neighboring columns must read the same snapshot.
export function sampleCache(
  folders: ReadonlyMap<string, readonly FolderEntry[]>,
  source: FolderPictures & { readonly clipboard?: ClipboardWriter },
  problem?: { readonly path: string; readonly issue: NonNullable<SampleFilesProps["initialIssue"]> },
): NonNullable<ContextType<typeof FolderCacheContext>> {
  const listings = new Map(Array.from(folders, ([path, items]) => [path, { entries: items }]));
  const details = new Map(Array.from(listings, ([path, snapshot]) => [path, readings(snapshot)]));
  const empty = { entries: [] };
  const failure = problem && problem.issue !== "opening" ? { entries: [], error: problem.issue } : undefined;
  return {
    ...source,
    get: path => problem?.path === path ? failure : listings.get(path) ?? empty,
    subscribe: () => () => {},
    preload: async () => {},
    observeDetails: () => () => {},
    sortReading: path => details.get(path) ?? "pending",
    subscribeSort: () => () => {},
  };
}

// New Folder and Rename over a sample tree, for each entry that shows one.
export function sampleEdits(sample: {
  readonly cache: ContextType<typeof FolderCacheContext>;
  readonly folders: ReadonlyMap<string, readonly FolderEntry[]>;
  readonly editing: FolderEntry | "newFolder" | undefined;
  readonly setEditing: (editing: FolderEntry | "newFolder" | undefined) => void;
  readonly setFolders: (folders: ReadonlyMap<string, readonly FolderEntry[]>) => void;
  readonly setState: Dispatch<SetStateAction<WindowState>>;
  readonly isWritable: (path: string) => boolean;
}) {
  const { cache, folders, editing, setEditing, setFolders, setState, isWritable } = sample;
  return fake(useFileEdits, function usePreviewEdits({ path, selected }, listing, navigation, byName) {
    const isHome = useContext(FolderCacheContext) === cache;
    const canCreate = isHome && isWritable(path) && !editing && !!listing && !listing.error;
    const child = (name: string) => path ? `${path}/${name}` : name;
    return {
      canCreate,
      canRename: canCreate && !!renameTarget(byName, selected),
      editing: isHome ? editing : undefined,
      isSaving: false,
      problem: undefined,
      beginCreate() {
        if (!canCreate) return false;
        setEditing("newFolder");
        return true;
      },
      beginRename(keys = selected) {
        const target = renameTarget(byName, keys);
        if (!canCreate || !target) {
          return false;
        }
        navigation.select(keys);
        setEditing(target);
        return true;
      },
      cancel: () => setEditing(undefined),
      clearProblem: () => {},
      confirm(name) {
        if (!isHome || !editing || !listing) return;
        const next = new Map(folders);
        const old = editing === "newFolder" ? undefined : editing;
        if (old) {
          const previous = child(old.name);
          next.set(path, listing.entries.map(entry => entry === old ? { ...entry, name } : entry));
          folders.forEach((items, folder) => {
            if (folder === previous || folder.startsWith(`${previous}/`)) {
              next.delete(folder);
              next.set(child(name) + folder.slice(previous.length), items);
            }
          });
        } else {
          next.set(path, [...listing.entries, { name, kind: "directory" }]);
          next.set(child(name), []);
        }
        navigation.recordEdit(old, name);
        setFolders(next);
        setState(current => ({ ...current, selected: [name] }));
        setEditing(undefined);
      },
    };
  });
}

// Every volume has its own root, including the two called Archive.
function volumeFolders(volumeOpening: number, contents: Record<string, readonly string[]>) {
  const folders = new Map(Object.entries(contents).map(([path, items]) => [path, entries(items)]));
  return sampleCache(folders, { volumeOpening });
}

const VOLUMES = new Map([
  ["v1", volumeFolders(1, {
    "": ["Exports/", "Photos/", "Recordings/", "Contact sheet.pdf", "Equipment list.txt", "Field notes.md", "Harbor.jpg", "Route map.png"],
    Exports: ["Coast.zip", "Forest.zip"],
    Photos: ["Beach.jpg", "Dunes.jpg", "Lighthouse.jpg"],
    Recordings: ["Dawn.wav", "Waves.wav"],
  })],
  ["v2", volumeFolders(2, {
    "": ["Originals/", "2024.zip", "2025.zip", "Catalog.pdf", "Proofs.jpg"],
    Originals: ["Breakwater.jpg", "Marina.jpg", "Sunset.jpg"],
  })],
  ["v3", volumeFolders(3, {
    "": ["Receipts/", "Inventory.pdf", "Packing list.txt"],
    Receipts: ["Ferry.pdf", "Tickets.pdf"],
  })],
  ["v4", volumeFolders(4, { "": ["Bay.jpg", "Boat.jpg", "Harbor.jpg"] })],
  ["v5", volumeFolders(5, {
    "": ["Coast/", "Coastal trails.pdf", "Ferry tickets.pdf"],
    Coast: ["Lighthouse.jpg", "Waves.wav"],
  })],
  ["v6", volumeFolders(6, { "": ["Alpine meadow.jpg", "Glacier.jpg", "Summit.jpg"] })],
  ["v7", volumeFolders(7, {
    "": ["Mountains/", "Climbing routes.pdf", "Trail log.md"],
    Mountains: ["Lake.jpg", "Ridge.jpg"],
  })],
]);

// What Files says when the clipboard or what is on it stops a Copy or a Paste, for the owner's look.
const REFUSALS: readonly ClipboardProblem[] = ["notCopied", "tooMany", "tooLarge", "unreadableName", "noAnswer", "outside"];

// The samples keep what is copied to themselves: nothing reaches the clipboard of the computer that
// shows them, and their made-up files are on no disk.
let sampleCopied: readonly string[] = [];
const sampleListeners = new Set<() => void>();

function subscribeSampleClipboard(notify: () => void) {
  sampleListeners.add(notify);
  return () => { sampleListeners.delete(notify); };
}

function useSampleClipboard(): SystemClipboardController {
  const hasFiles = useSyncExternalStore(subscribeSampleClipboard, () => sampleCopied.length > 0);
  return {
    hasFiles,
    copy: async files => {
      sampleCopied = [...files];
      sampleListeners.forEach(notify => notify());
      return true;
    },
    read: async () => ({ files: sampleCopied, text: undefined }),
  };
}

// T3072. A made-up disk that Copy and Paste work on, with the app's own queue, menus and rows. How a
// copy goes is chosen by its name: nothing is read or written.
const TRY: ReadonlyMap<string, readonly FolderEntry[]> = new Map([
  ["", entries(["Backups/", "Documents/", "Photos/", "Projects/", "Holiday plan.pdf", "Large recording.mov", "Reading list.txt"])],
  ["Backups", []],
  ["Documents", entries(["Reading list.txt"])],
  ["Photos", entries(["Beach.jpg", "Dunes.jpg"])],
  ["Projects", entries(["Notes.md"])],
]);
const PROOF = new Uint8Array(1);

// How long each takes, in steps of a tenth of a second. Anything else is done at once.
const SLOW = new Map([["Large recording.mov", 100], ["Projects", 150], ["Photos", 30]]);

function sampleWorld(delay: number) {
  let folders = TRY;
  let show: ((next: typeof TRY) => void) | undefined;
  const add = (destination: string, source: string, name: string, targetName: string) => {
    const kind = folders.get(source)?.find(entry => entry.name === name)?.kind ?? "file";
    const next = new Map(folders);
    next.set(destination, [...(next.get(destination) ?? []), { name: targetName, kind }]);
    if (kind === "directory") {
      const from = source ? `${source}/${name}` : name;
      next.set(destination ? `${destination}/${targetName}` : targetName, next.get(from) ?? []);
    }
    folders = next;
    show?.(next);
  };
  const copy: TransferProducer = async ({ source, destination, name, targetName }, { signal, onProgress }) => {
    if (folders.get(destination)?.some(entry => entry.name === targetName)) {
      return { kind: "exists" };
    }
    const steps = SLOW.get(name) ?? 2;
    const isFolder = folders.get(source)?.find(entry => entry.name === name)?.kind === "directory";
    const total = 100;
    const size = 1_800_000_000;
    let step = 0;
    for (; step < steps && !signal.aborted; step++) {
      onProgress({
        phase: "copying", completedBytes: size * step / steps, totalBytes: size,
        items: isFolder ? { copied: Math.round(total * step / steps), total } : undefined,
      });
      await new Promise(resolve => setTimeout(resolve, 100));
    }
    const counts = (copied: number, failures: number): FolderCopyResult["folder"] => ({
      copied, total, special: 0, failures,
      missing: failures ? [{ path: "Last summer/Evening at the harbor.jpg", reason: "EACCES" }] : [],
    });
    if (signal.aborted) {
      if (!isFolder) return { kind: "canceled" };
      add(destination, source, name, targetName);
      return { kind: "canceled", folder: counts(Math.round(total * step / steps), 0) };
    }
    add(destination, source, name, targetName);
    // The folder of photos is the one that cannot all be read.
    return name === "Photos"
      ? { kind: "failed", folder: counts(96, 4) }
      : { kind: "copied", completedBytes: size, isShared: false };
  };
  const queue = new TransferQueue(copy);
  return {
    home: "/sample",
    queue,
    ...(delay > 0 && { whenCopied: (ids: readonly string[]) => queue.whenCopied(ids) }),
    watch(next: (folders: typeof TRY) => void) {
      show = next;
      return () => { show = undefined; };
    },
    keep(current: typeof TRY) {
      folders = current;
    },
    async paste(files: readonly string[], destination: string) {
      const group = queue.beginGroup();
      const taken = new Set([...(folders.get(destination) ?? []).map(entry => entry.name), ...queue.targets(destination)]);
      for (const file of files) {
        const parts = file.split("/");
        const name = parts.pop()!;
        const source = parts.join("/");
        const isFolder = folders.get(source)?.find(entry => entry.name === name)?.kind === "directory";
        let targetName = name;
        if (source === destination) {
          for (let number = 2; taken.has(targetName); number++) targetName = numberedName(name, number, isFolder);
          taken.add(targetName);
        }
        group.add({ operation: "copy", source, destination, name, targetName, ...(isFolder && { isFolder: true as const }) },
          { sourceParent: PROOF, destinationParent: PROOF, item: PROOF });
      }
      const ids = group.admit();
      return ids ? { kind: "queued", ids } as const : { kind: "canceled" } as const;
    },
  };
}

//
// Props.
//

interface SampleFilesProps {
  readonly initial: WindowState;
  readonly initialView?: FilesView;
  readonly folders?: ReadonlyMap<string, readonly FolderEntry[]>;
  readonly initialColumn?: FilesProps["initialColumn"];
  readonly initialIssue?: "opening" | "EACCES" | "ENOENT" | "EIO";
  readonly initialSearch?: string;
  readonly size?: FilesProps["size"];
  readonly locations?: Fake;
  readonly world?: ReturnType<typeof sampleWorld>;
  /** The sample account's Trash. "unavailable" has none. */
  readonly trashStage?: "list" | "conflict" | "unavailable" | "delete" | "empty" | "left" | "mixed" | "twin"
    | "deleteSeveral" | "leftSeveral";
}

interface TryTransfersProps {
  readonly queue: TransferQueue;
  /** How long a paste runs before its window shows, in milliseconds. */
  readonly delay: number;
  /** What an earlier run left half copied. */
  readonly cut?: readonly TransferEvidence[];
}

interface DiskPreviewProps {
  readonly initial: "ready" | "busy" | "matching";
}

interface WindowPreviewProps {
  readonly folder: string;
  readonly reason: "noRoom" | "inUse";
}

interface OpenPreviewProps {
  /** The answer that is on screen. None: the folder, where a double press "opens" a file. */
  readonly problem?: OpenProblem;
  readonly selected: string;
}

interface EjectPreviewProps {
  /** Travel has already failed to eject, and fails again at each try. */
  readonly isFailing?: boolean;
}

function confirmed({ id, name, label, kind }: DiscardedItem) {
  return { key: id, name: label ?? name, isFolder: kind === "directory", proof: "unsupported" as const };
}

// The second of two reports, told apart by the folder it came from.
const TWIN = { show: "folder" as const, folder: "Downloads", trashedAt: undefined };

//
// Style.
//

const Scene = tiwi.view`
  relative
  w-full
  h-full
`;

const WindowOverlay = tiwi.view`
  absolute
  inset-0
  rounded-window
  corner-continuous
  overflow-hidden
`;

const Floating = tiwi.view`
  absolute
  right-6
  bottom-6
`;

const Rows = tiwi(Column)`
  px-4
  pb-3
  gap-3
`;

//
// Component.
//

// Each preview owns a tree shared by the Files folder and the current folder. All
// changes, including moving a directory's children, stay in this tree.
export const SampleFiles: FC<SampleFilesProps> = props => {
  const { initial, initialView = "list", folders: source = FOLDERS, initialColumn, initialIssue, initialSearch, size, locations, world, trashStage } = props;
  const [state, setState] = useState(initial);
  const [view, changeView] = useState(initialView);
  const [folders, setFolders] = useState(source);
  const [editing, setEditing] = useState<FolderEntry | "newFolder">();
  const [issue, setIssue] = useState(initialIssue);
  useEffect(() => world?.watch(setFolders), [world]);
  useEffect(() => world?.keep(folders), [world, folders]);
  const cache = useMemo(() => sampleCache(
    folders, { readThumbnail: async () => undefined, clipboard: world }, issue && { path: initial.path, issue },
  ), [folders, initial.path, issue, world]);
  const [discarded, setDiscarded] = useState(DISCARDED);
  const restore = (item: DiscardedItem, name: string, onRestored: (folder: string, names: string[]) => void) => {
    const target = item.folder ?? "";
    setFolders(new Map(folders).set(target, [...folders.get(target) ?? [], { name, kind: item.kind }]));
    setDiscarded(discarded.filter(row => row !== item));
    onRestored(target, [name]);
  };
  const fakes = [
    fake(useTrashPlace, () => trashStage !== undefined && trashStage !== "unavailable"),
    fake(useTrash, function usePreviewTrash(isShown, _selected, onRestored) {
      const [question, ask] = useState<TrashQuestion | undefined>(() => trashStage === "conflict"
        ? { item: DISCARDED[4], otherName: "Garden plan 2.pdf", otherLabel: "Garden plan 2.pdf" } : undefined);
      const isUnavailable = trashStage === "unavailable";
      return {
        status: isUnavailable ? "unavailable" : "ready",
        items: isShown && !isUnavailable ? discarded : [],
        isPending: false,
        question,
        problem: undefined,
        putBack([item]) {
          if (folders.get(item.folder ?? "")?.some(row => row.name === item.name)) {
            const otherName = item.name.replace(/(\.[^.]*)?$/, " 2$1");
            ask({ item, otherName, otherLabel: otherName });
          } else {
            restore(item, item.name, onRestored);
          }
        },
        confirm() {
          if (question) restore(question.item, question.otherName, onRestored);
          ask(undefined);
        },
        cancel: () => ask(undefined),
        retry: () => {},
      };
    }),
    fake(useTrashRemoval, function usePreviewRemoval() {
      const [question, ask] = useState<RemovalQuestion | undefined>(() => trashStage === "delete"
        ? { kind: "delete", items: [confirmed(DISCARDED[3])] }
        : trashStage === "twin" ? { kind: "delete", items: [{ ...confirmed(DISCARDED[1]), twin: TWIN }] }
        : trashStage === "empty" ? { kind: "empty", items: DISCARDED.map(confirmed) }
        : trashStage === "deleteSeveral" ? { kind: "delete", items: SEVERAL.map(confirmed) } : undefined);
      const [problem, say] = useState(() => trashStage === "leftSeveral" ? {
        kind: "delete" as const, removed: [confirmed(DISCARDED[4])], gone: [],
        left: SEVERAL.slice(0, 2).map(item => ({ item: confirmed(item), reason: "denied" as const, isPartly: false })),
      } : trashStage === "left" ? {
        removed: DISCARDED.slice(0, 3).map(confirmed),
        gone: [],
        left: [{ item: confirmed(DISCARDED[3]), reason: "denied" as const, isPartly: true }],
      } : trashStage === "mixed" ? {
        removed: [],
        gone: [confirmed(DISCARDED[2])],
        left: [
          { item: { ...confirmed(DISCARDED[1]), twin: TWIN }, reason: "unknown" as const, isPartly: false },
          { item: confirmed(DISCARDED[3]), reason: "stopped" as const, isPartly: true },
          { item: confirmed(DISCARDED[4]), reason: "stopped" as const, isPartly: false },
        ],
      } : undefined);
      return {
        isPending: !!question, isRemoving: false, question, problem,
        askToDelete: items => ask({ kind: "delete", items: items.map(confirmed) }),
        askToEmpty: items => ask({ kind: "empty", items: items.map(confirmed) }),
        confirm() {
          const gone = new Set(question?.items.map(item => item.key));
          setDiscarded(current => current.filter(item => !gone.has(item.id)));
          ask(undefined);
        },
        cancel: () => { ask(undefined); say(undefined); },
      };
    }),
    locations ?? fake(useExternalDisks, () => undefined),
    fake(useSystemClipboard, useSampleClipboard),
    fake(useWindowState, () => ({
      state, get: () => state, update: change => setState(current => ({ ...current, ...change })),
    })),
    fake(useStandardFolders, () => ({
      destinations: (["documents", "downloads", "projects"] as const)
        .map(kind => ({ kind, path: STANDARD[kind], displayPath: STANDARD[kind] })),
      isPending: false,
      hints: undefined,
    })),
    fake(useSidebar, function usePreviewSidebar() {
      const [width, resize] = useState(200);
      const [isCollapsed, setCollapsed] = useState(false);
      return { width, isCollapsed, resize, setCollapsed };
    }),
    fake(useFolderView, () => ({ view, changeView })),
    fake(useFolder, function usePreviewFolder(path, favorites) {
      const folder = realOf(useFolder)(path, favorites);
      return { ...folder, retry: () => setIssue(undefined) };
    }),
    fake(useNavigation, function usePreviewNavigation(view, onVisit, onSearch) {
      const navigation = realOf(useNavigation)(view, onVisit, onSearch);
      useLayoutEffect(() => {
        if (initialSearch) navigation.setSearch(initialSearch);
      }, []);
      return navigation;
    }),
    sampleEdits({ cache, folders, editing, setEditing, setFolders, setState, isWritable: () => true }),
    fake(useVisibleDetails, (_, _path, listing) => ({ details: readings(listing), onRowsInView: () => {} })),
  ];

  return (
    <Fakes fakes={fakes}>
      <FolderCacheContext value={cache}>
        <Files initialColumn={initialColumn} size={size} testID="files" />
      </FolderCacheContext>
    </Fakes>
  );
};

const NO_CUT: readonly TransferEvidence[] = [];

// A folder copy that a sign-out cut off, as the next start says it: once with the count that was
// saved, once from a run that ended before it had made its folder.
const cutCopy = (name: string, count?: readonly [number, number]): TransferEvidence => ({
  request: { operation: "copy", source: "", destination: "Backups", name, targetName: name, id: name, attempt: 1, isFolder: true },
  status: "uncertain",
  isCutFolder: true,
  progress: undefined,
  result: {
    kind: "canceled",
    ...(count && { folder: { copied: count[0], total: count[1], special: 0, failures: 0, missing: [] } }),
  },
});

const CUT: readonly TransferEvidence[] = [cutCopy("Photos", [56, 6000]), cutCopy("Projects")];

// The transfer window, drawn in the entry: its rows and what their buttons do are the app's own.
const TryTransfers: FC<TryTransfersProps> = props => {
  const { queue, delay, cut = NO_CUT } = props;
  const [notices, setNotices] = useState(cut);
  const { transfers } = useTransfers(queue);
  const { act, clearFinished } = useTransferWindow(queue, false);
  const isDue = useIsTransferWindowDue(transfers, true, notices.length > 0, delay);
  // As in Files, another copy's progress does not restart a finished row's pause.
  const deadlines = useRef(new Map<QueuedTransfer["id"], number>());
  useEffect(() => {
    transfers.filter(row => row.conflict && !row.conflict.proposal).forEach(row => act(row, "suggest"));
    const done = transfers.filter(row => isConfirmed(row.result));
    const now = performance.now();
    const pending = new Map(done.map(row => [row.id, deadlines.current.get(row.id) ?? now + 3000]));
    deadlines.current = pending;
    if (!done.length) {
      return;
    }
    const earliest = Math.min(...pending.values());
    const timer = setTimeout(() => {
      const elapsed = Math.max(earliest, performance.now());
      clearFinished(done.filter(row => (pending.get(row.id) ?? 0) <= elapsed));
    }, Math.max(0, Math.ceil(earliest - now)));
    return () => clearTimeout(timer);
  }, [transfers, act, clearFinished]);
  const rows = [...transfers, ...notices];
  if (!rows.length || !isDue) {
    return undefined;
  }
  return (
    <Floating role="none">
      <WindowFrame
        title={transferCount(rows.length)}
        toolbarSize="small"
        isClosable={false}
        isMinimizable={false}
        layout="unified"
        width={428}
        height={44 + Math.min(rows.length, 4) * 74}
        testID="try-transfers"
      >
        <CutTextTooltip isEnabled testID="try-transfers-names">
          <Rows role="none">
            {rows.map(transfer => (
              <TransferRow
                key={"request" in transfer ? transfer.request.id : transfer.id}
                transfer={transfer}
                isNew={false}
                canRetry
                isLost={false}
                isNotKeptSaid
                onAction={act}
                onDismissNotice={notice => setNotices(shown => shown.filter(other => other !== notice))}
                onShow={() => {}}
              />
            ))}
          </Rows>
        </CutTextTooltip>
      </WindowFrame>
    </Floating>
  );
};

const TryPaste: FC<{ readonly delay: number; readonly cut?: readonly TransferEvidence[] }> = props => {
  const { delay, cut } = props;
  const [world] = useState(() => sampleWorld(delay));
  return (
    <Scene role="none">
      <SampleFiles initial={HOME} folders={TRY} world={world} />
      <TryTransfers queue={world.queue} delay={delay} cut={cut} />
    </Scene>
  );
};

// The folder is readable in both cases. Only the busy writer clears on Retry.
const WindowPreview: FC<WindowPreviewProps> = props => {
  const { folder, reason } = props;
  const [step, setStep] = useState<"ready" | "trying" | "failed" | "open" | "cancelled">("ready");
  useEffect(() => {
    if (step !== "trying") {
      return;
    }
    const attempt = setTimeout(() => setStep(reason === "noRoom" ? "failed" : "open"), 650);
    return () => clearTimeout(attempt);
  }, [step, reason]);

  return (
    <Scene role="none">
      <SampleFiles
        key={step === "open" ? folder : "home"}
        initial={step === "open" ? { ...HOME, path: folder } : { ...HOME, selected: [folder] }}
      />
      {step !== "open" && step !== "cancelled" && (
        <WindowOverlay role="none">
          <Preview>
            <WindowStorageDialog
              folder={folder}
              reason={reason}
              retry={step}
              testID="files-window-storage"
              onOpenTemporary={() => setStep("open")}
              onRetry={() => setStep("trying")}
              onCancel={() => setStep("cancelled")}
            />
          </Preview>
        </WindowOverlay>
      )}
    </Scene>
  );
};

const DiskPreview: FC<DiskPreviewProps> = props => {
  const { initial } = props;
  const [disks, setDisks] = useState(initial === "matching" ? MATCHING_DISKS : DISKS);
  const [selected, setSelected] = useState<string | undefined>(initial === "matching" ? "v7" : "v1");
  const [photos, setPhotos] = useState<"busy" | "editing" | "show" | "save" | undefined>(
    initial === "busy" ? "busy" : undefined);
  const folders = selected && VOLUMES.get(selected);
  const active = selected && folders ? { volume: selected, folders } : undefined;

  // A pending disk object stands for one eject. A late reply cannot
  // remove another attachment, even if both have the same name.
  const replies = useRef(new Map<ExternalDisk, ReturnType<typeof setTimeout>>());
  useEffect(() => {
    const timers = replies.current;
    disks.forEach(request => {
      if (request.status !== "ejecting" || timers.has(request)) {
        return;
      }
      timers.set(request, setTimeout(() => {
        timers.delete(request);
        setDisks(current => current.filter(disk => disk !== request));
      }, 1400));
    });
  }, [disks]);
  useEffect(() => () => {
    replies.current.forEach(timer => clearTimeout(timer));
    replies.current.clear();
  }, []);

  const beginEject = (id: string) => {
    const target = disks.find(disk => disk.id === id && disk.status === "ready");
    if (!target) {
      return;
    }
    setSelected(volume => target.volumes.some(part => part.id === volume) ? undefined : volume);
    setDisks(current => current.map(disk => disk === target ? { ...disk, status: "ejecting" } : disk));
  };
  const locations = fake(useExternalDisks, () => ({
    disks,
    active,
    open: id => {
      const target = disks.find(disk => disk.volumes.some(part => part.id === id));
      if (!target || target.status === "ejecting") {
        return;
      }
      if (target.status === "unused") {
        setDisks(current => current.map(disk => disk === target ? { ...disk, status: "ready" } : disk));
      }
      setSelected(id);
    },
    leave: () => setSelected(undefined),
    eject: id => {
      if (id === DISKS[0].id && photos) {
        setPhotos("busy");
      } else {
        beginEject(id);
      }
    },
    dismissProblem: () => {},
    retryProblem: () => {},
  }));
  const app = t.string`Photos`;
  const device = DISKS[0].name;
  const volume = DISKS[0].volumes[0].name;
  const photo = "Harbor.jpg";

  return (
    <Scene role="none">
      <SampleFiles initial={HOME} locations={locations} />
      {/* The system owns this dialog. Files never receives the name of the other app. */}
      {(photos === "busy" || photos === "show" || photos === "save") && (
        <WindowOverlay role="none">
          <Preview>
            {photos === "busy" ? (
              <Dialog
                title={t`Can’t Eject Disk`}
                description={t`${app} has “${photo}” open on “${volume}” on “${device}”. Keep the disk connected. Close the photo or quit ${app} to try again.`}
                confirmLabel={t`Quit and Eject`}
                isWide
                alternate={{ label: t`Show ${app}`, onPress: () => setPhotos("show") }}
                testID="system-disk-busy"
                onConfirm={() => setPhotos("save")}
                onCancel={() => setPhotos("editing")}
              />
            ) : (
              <Dialog
                title={photos === "show" ? app : t`Save Changes Before Quitting?`}
                description={photos === "show"
                  ? t`“${photo}” on “${volume}” has unsaved edits. Save and close the photo, then eject “${device}” in Files.`
                  : t`${app} has unsaved edits to “${photo}”. After saving, ${app} will quit and the system will try ejecting “${device}” again.`}
                confirmLabel={photos === "show" ? t`Save and Close` : t`Save and Quit`}
                cancelLabel={photos === "show" ? t`Back to Files` : t`Cancel`}
                testID="photos-edits"
                onConfirm={() => {
                  setPhotos(undefined);
                  if (photos === "save") {
                    beginEject(DISKS[0].id);
                  }
                }}
                onCancel={() => setPhotos("editing")}
              />
            )}
          </Preview>
        </WindowOverlay>
      )}
    </Scene>
  );
};

// Each press of Eject ends after a moment: the drive leaves the sidebar, or the
// system says that an app still uses it.
const EjectPreview: FC<EjectPreviewProps> = props => {
  const { isFailing } = props;
  const [drives, setDrives] = useState(TWO_DRIVES);
  const [hasFailed, setFailed] = useState(isFailing);
  const [selected, setSelected] = useState<string>();
  const [ejecting, setEjecting] = useState<string>();
  const [isRefused, setRefused] = useState(false);
  const folders = selected ? VOLUMES.get(selected) : undefined;
  useEffect(() => {
    if (!ejecting) {
      return;
    }
    const reply = setTimeout(() => {
      setEjecting(undefined);
      if (ejecting === IN_USE.id) {
        setRefused(true);
        return;
      }
      if (isFailing && ejecting === FAILING.id) {
        setFailed(true);
        return;
      }
      setDrives(current => current.filter(drive => drive.id !== ejecting));
      setSelected(volume => drives.some(drive => drive.id === ejecting && drive.volumes.some(part => part.id === volume))
        ? undefined : volume);
    }, EJECT_TIME);
    return () => clearTimeout(reply);
  }, [ejecting]);
  const locations = fake(useExternalDisks, () => ({
    disks: drives.map((drive): ExternalDisk => drive.id === ejecting ? { ...drive, status: "ejecting" } : drive),
    active: selected && folders ? { volume: selected, folders } : undefined,
    open: setSelected,
    leave: () => setSelected(undefined),
    eject: setEjecting,
    problem: hasFailed ? { id: FAILING.id, kind: "write" } : undefined,
    dismissProblem: () => setFailed(false),
    retryProblem: () => {
      setFailed(false);
      setEjecting(FAILING.id);
    },
  }));
  const app = t.string`Preview`;
  const disk = IN_USE.name;

  return (
    <Scene role="none">
      {/* A dialog of Files' own draws over its window only inside a preview. */}
      {isFailing ? (
        <Preview>
          <SampleFiles initial={HOME} locations={locations} />
        </Preview>
      ) : <SampleFiles initial={HOME} locations={locations} />}
      {/* The system's dialog, in the words the desktop's own has (T111). */}
      {isRefused ? (
        <WindowOverlay role="none">
          <Preview>
            <Dialog
              title={t`Disk Not Ejected`}
              description={t`“${disk}” can’t be ejected yet. ${app} is using it.`}
              confirmLabel={t`Try Again`}
              testID="system-disk-busy"
              onConfirm={() => {
                setRefused(false);
                setEjecting(IN_USE.id);
              }}
              onCancel={() => setRefused(false)}
            />
          </Preview>
        </WindowOverlay>
      ) : undefined}
    </Scene>
  );
};

const OpenPreview: FC<OpenPreviewProps> = props => {
  const { problem, selected } = props;
  const [opened, setOpened] = useState<string>();
  const [fakes] = useState(() => [openingFake(problem, setOpened)]);
  const files = (
    <Fakes fakes={fakes}>
      <SampleFiles initial={{ ...HOME, selected: [selected] }} folders={OPENABLE} />
    </Fakes>
  );

  return (
    <Scene role="none">
      {problem ? <Preview>{files}</Preview> : files}
      {opened !== undefined ? (
        <WindowOverlay role="none">
          <Preview>
            <Dialog
              title={t`Sample`}
              description={t`Preview would open “${opened}” here. This sample opens nothing.`}
              testID="sample-opened"
              onConfirm={() => setOpened(undefined)}
            />
          </Preview>
        </WindowOverlay>
      ) : undefined}
    </Scene>
  );
};

//
// Entries.
//

export const PutBack = entry("Put Back", () => <SampleFiles initial={IN_TRASH} trashStage="list" />, TRASH_STAGE);
export const OriginalFolders = entry("Original folders", () => (
  <SampleFiles initial={{ ...IN_TRASH, selected: ["Meeting notes.txt"] }} trashStage="list" />
), TRASH_STAGE);
export const Incomplete = entry("Folder that may be incomplete", () => (
  <SampleFiles initial={{ ...IN_TRASH, selected: ["Trip photos"] }} trashStage="list" />
), TRASH_STAGE);
export const KeepBoth = entry("Keep both files", () => (
  <Preview>
    <SampleFiles initial={{ ...IN_TRASH, selected: ["Garden plan.pdf"] }} trashStage="conflict" />
  </Preview>
), TRASH_STAGE);
export const DeleteNow = entry("Delete Immediately", () => (
  <Preview>
    <SampleFiles initial={{ ...IN_TRASH, selected: ["Trip photos"] }} trashStage="delete" />
  </Preview>
), TRASH_STAGE);
export const EmptyTrash = entry("Empty Trash", () => (
  <Preview>
    <SampleFiles initial={{ ...IN_TRASH, selected: [] }} trashStage="empty" />
  </Preview>
), TRASH_STAGE);
export const DeleteSeveral = entry("Delete several Immediately", () => (
  <Preview>
    <SampleFiles initial={{ ...IN_TRASH, selected: SEVERAL.map(item => item.id) }} trashStage="deleteSeveral" />
  </Preview>
), TRASH_STAGE);
export const SeveralSelected = entry("Several selected in Trash", () => (
  <SampleFiles initial={{ ...IN_TRASH, selected: [DISCARDED[0].id, DISCARDED[2].id, DISCARDED[3].id] }} trashStage="list" />
), TRASH_STAGE);
const SeveralMenuPreview: FC = () => {
  const registry = useCommandRegistry(BROWSER_KEYMAP);
  return (
    <CommandWindow registry={registry} isActive={false}>
      <TrashTable
        rows={DISCARDED}
        selected={SEVERAL}
        status="ready"
        isSearching={false}
        isBusy={false}
        isSweeping={false}
        hasListFocus
        isPlaceSettled
        testID="files-trash"
        defaultAt={[200, 70]}
        defaultRows={SEVERAL.map(item => item.id)}
        onSelect={() => {}}
        onPutBack={() => {}}
        onDelete={() => {}}
        onEmpty={undefined}
        onRetry={() => {}}
      />
    </CommandWindow>
  );
};
export const SeveralMenu = entry("Menu for several in Trash", () => (
  <Preview>
    <SeveralMenuPreview />
  </Preview>
), TRASH_STAGE);
export const SeveralStayed = entry("Several could not be deleted", () => (
  <Preview>
    <SampleFiles initial={{ ...IN_TRASH, selected: [] }} trashStage="leftSeveral" />
  </Preview>
), TRASH_STAGE);
export const LeftInTrash = entry("Part of Trash could not be deleted", () => (
  <Preview>
    <SampleFiles initial={{ ...IN_TRASH, selected: ["Trip photos"] }} trashStage="left" />
  </Preview>
), TRASH_STAGE);
export const SeveralLeft = entry("Several left in Trash", () => (
  <Preview>
    <SampleFiles initial={{ ...IN_TRASH, selected: [] }} trashStage="mixed" />
  </Preview>
), TRASH_STAGE);
export const OneOfTwoNames = entry("Delete one of two equal names", () => (
  <Preview>
    <SampleFiles initial={{ ...IN_TRASH, selected: ["Report 2.pdf"] }} trashStage="twin" />
  </Preview>
), TRASH_STAGE);
export const NoTrash = entry("Trash unavailable", () => (
  <SampleFiles initial={{ ...IN_TRASH, selected: [] }} trashStage="unavailable" />
), TRASH_STAGE);

export const BrowseFiles = entry("Browse Files", () => <SampleFiles initial={HOME} />, WINDOW);

// Both menus share just this sample list. Downloads starts in the dock.
const STANDARD = { documents: "Documents", downloads: "Downloads", projects: "Projects" };
const DOCK: readonly Fake[] = [
  fake(useDockFolders, function usePreviewDockFolders() {
    const [kept, setFolders] = useState<readonly DockFolder[]>([{ word: "downloads" }]);
    return {
      action(parent, name) {
        const path = parent ? `${parent}/${name}` : name;
        const isKept = isInDock(kept, STANDARD, path);
        return {
          isKept,
          apply: () => setFolders(isKept ? kept.filter(folder => !isInDock([folder], STANDARD, path)) : [...kept, { path }]),
        };
      },
    };
  }),
];

export const KeepInDock = entry("Keep a folder in the dock", () => (
  <Fakes fakes={DOCK}>
    <SampleFiles initial={{ ...HOME, selected: ["Documents"] }} />
  </Fakes>
), WINDOW);

const STOPPED: readonly Fake[] = [
  fake(useTrashSelection, function usePreviewTrash() {
    const [answer, setAnswer] = useState<TrashSelectionController["answer"]>({
      kind: "failed", code: "EACCES",
      batch: { isRestore: false, done: 2, total: 3, name: "Lake at dusk.jpg", isStillInTrash: false },
    });
    return {
      canMove: false, canUndo: true, isPending: false, answer, returned: undefined, canMoveItems: () => false,
      move: async () => {}, undo: async () => {}, clearAnswer: () => setAnswer(undefined), forget: () => {},
    };
  }),
];

export const TrashStopped = entry("Move to Trash stops part way", () => (
  <Preview>
    <Fakes fakes={STOPPED}>
      <SampleFiles initial={{ ...HOME, selected: ["Lake at dusk.jpg"] }} />
    </Fakes>
  </Preview>
), WINDOW);

export const Views = entry("Folder views", () => (
  <SampleFiles initial={{ ...HOME, selected: ["Lake at dusk.jpg"] }} initialView="icons" />
), WINDOW);

export const Columns = entry("Nested columns", () => (
  <SampleFiles initial={{ ...HOME, path: "Projects", selected: ["Atlas"] }} initialView="columns" />
), WINDOW);

export const Actions = entry("New folder and rename", () => (
  <SampleFiles initial={{ ...HOME, selected: ["Lake at dusk.jpg"] }} folders={EXAMPLES} />
), WINDOW);

export const Downloads = entry("List by name", () => <SampleFiles initial={LIST} />, WINDOW);

export const Recent = entry("List by modified date", () => (
  <SampleFiles initial={LIST} initialColumn="modified" />
), WINDOW);

export const Largest = entry("List by size at minimum width", () => (
  <SampleFiles initial={LIST} initialColumn="size" size={[680, 600]} />
), { ...WINDOW, size: [728, 648] });

export const Denied = entry("Folder access", () => (
  <SampleFiles initial={{ ...HOME, path: "Documents" }} initialIssue="EACCES" size={MINIMUM} />
), COMPACT);

export const Missing = entry("Missing folder", () => (
  <SampleFiles initial={{ ...HOME, path: "Projects/Atlas" }} initialIssue="ENOENT" size={MINIMUM} />
), COMPACT);

export const Unavailable = entry("Read error", () => (
  <SampleFiles initial={{ ...HOME, path: "Downloads" }} initialIssue="EIO" size={MINIMUM} />
), COMPACT);

export const Opening = entry("Opening folder", () => (
  <SampleFiles initial={{ ...HOME, path: "Projects" }} initialIssue="opening" size={MINIMUM} />
), { ...COMPACT, moving: true });

export const Empty = entry("Empty folder", () => (
  <SampleFiles initial={{ ...HOME, path: "Documents/Receipts" }} size={MINIMUM} />
), COMPACT);

export const Search = entry("No matches", () => (
  <SampleFiles initial={{ ...HOME, path: "Documents" }} initialSearch="Expedition" size={MINIMUM} />
), COMPACT);

export const NoWindowSpace = entry("No space to save a window", () => (
  <WindowPreview folder="Downloads" reason="noRoom" />
), WINDOW);

export const WindowBusy = entry("Window storage is busy", () => (
  <WindowPreview folder="Documents" reason="inUse" />
), WINDOW);

export const EjectDrive = entry("Eject a drive", () => <EjectPreview />, DISK_STAGE);
export const EjectFails = entry("Eject fails", () => <EjectPreview isFailing />, DISK_STAGE);
export const Browse = entry("Browse and eject", () => <DiskPreview initial="ready" />, DISK_STAGE);
export const Busy = entry("Disk in use", () => <DiskPreview initial="busy" />, DISK_STAGE);
export const Matching = entry("Matching disks", () => <DiskPreview initial="matching" />, DISK_STAGE);

const OPENING = { ...WINDOW, group: "Apps/Files/Opening documents" } as const;
const SAMPLE_APP = { id: "sample.preview", name: "Preview" } as const;

export const OpenPicture = entry("Open a picture", () => <OpenPreview selected="Lake at dusk.jpg" />, OPENING);

export const OpenNoApp = entry("Open: no app for this kind", () => (
  <OpenPreview
    selected="Recordings.zip"
    problem={{ kind: "file", name: "Recordings.zip", failure: { kind: "noApp", fileKind: "application/zip", reason: "noDefault" } }}
  />
), OPENING);

export const OpenProgram = entry("Open: a program", () => (
  <OpenPreview
    selected="Field recorder.AppImage"
    problem={{
      kind: "file", name: "Field recorder.AppImage",
      failure: { kind: "noApp", fileKind: "application/vnd.appimage", reason: "noDefault" },
    }}
  />
), OPENING);

// The desktop's own dialog, as Files draws it over its window. Nothing is opened or kept.
const ASKED: OpenWithFile = {
  kind: "file", fileName: "Lake at dusk.jpg", fileCount: 1, fileType: "JPEG image",
  suggested: [{ id: "sample.preview", name: "Preview", icon: undefined }, { id: "sample.paint", name: "Paint", icon: undefined }],
  others: [], defaultId: undefined, defaultFrom: undefined, isDefaultGone: false, isUnreadable: false,
};

const OpenWithPreview: FC<{ readonly asked: OpenWithFile }> = props => {
  const { asked } = props;
  const [isAsking, setAsking] = useState(true);

  return (
    <Scene role="none">
      <OpenPreview selected="Lake at dusk.jpg" />
      {isAsking ? (
        <WindowOverlay role="none">
          <Preview>
            <OpenWithDialog asked={asked} isInWindow onOpen={() => setAsking(false)} onCancel={() => setAsking(false)} />
          </Preview>
        </WindowOverlay>
      ) : undefined}
    </Scene>
  );
};

export const OpenNoDefault = entry("Open: no default app", () => <OpenWithPreview asked={ASKED} />, OPENING);

export const OpenWithDefault = entry("Open With: a file that has a default", () => (
  <OpenWithPreview asked={{ ...ASKED, defaultId: "sample.preview", defaultFrom: "person" }} />
), OPENING);

export const OpenSeveralKinds = entry("Open: files of several kinds", () => (
  <OpenPreview selected="Lake at dusk.jpg" problem={{ kind: "severalKinds" }} />
), OPENING);

export const OpenNotKept = entry("Open: the default was not saved", () => (
  <OpenPreview selected="Lake at dusk.jpg" problem={{ kind: "notKept" }} />
), OPENING);

export const OpenNoAnswer = entry("Open: the app does not answer", () => (
  <OpenPreview
    selected="Garden plan.pdf"
    problem={{ kind: "file", name: "Garden plan.pdf", failure: { kind: "noAnswer", app: SAMPLE_APP } }}
  />
), OPENING);

export const OpenGone = entry("Open: the file is gone", () => (
  <OpenPreview
    selected="Book list.txt"
    problem={{ kind: "file", name: "Book list.txt", failure: { kind: "fileMissing" } }}
  />
), OPENING);

export const OpenDenied = entry("Open: no permission to read", () => (
  <OpenPreview
    selected="Weekend notes.md"
    problem={{ kind: "file", name: "Weekend notes.md", failure: { kind: "fileUnreadable", code: "EACCES" } }}
  />
), OPENING);

// One refusal after another, each said as Files says a paste that failed.
const TryRefusals: FC = () => {
  const [shown, setShown] = useState(0);
  return (
    <FilesWindowDialog.Provider
      value={
        <CommandScope name="paste" isModal>
          <Dialog
            key={shown}
            title={t`Couldn’t Make Change`}
            description={clipboardText(REFUSALS[shown])}
            testID="proposed-paste-problem"
            onConfirm={() => setShown((shown + 1) % REFUSALS.length)}
          />
        </CommandScope>
      }
    >
      {/* A dialog of Files' own draws over its window only inside a preview. */}
      <Preview>
        <SampleFiles initial={HOME} folders={TRY} />
      </Preview>
    </FilesWindowDialog.Provider>
  );
};

export const ProposedSentences = entry("Proposed: when the clipboard refuses", () => <TryRefusals />, WINDOW);

export const TryCopy = entry("Try Copy and Paste", () => <TryPaste delay={0} />, WINDOW);

export const TryQuietCopy = entry("Try it with no window for a quick paste", () => <TryPaste delay={500} />, WINDOW);

export const TryCutCopy = entry("A folder copy cut off by a sign-out, at the next start", () => <TryPaste delay={0} cut={CUT} />, WINDOW);
