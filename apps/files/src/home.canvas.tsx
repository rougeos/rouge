// T2985, a design preview: Home, one level above Files, and the Go menu that leads there. The
// window is the real Files over an invented account folder. Paths here count from that folder, so
// "" is Home and "files" is the Files folder. Only the sample knows this.
import { useLayoutEffect, useMemo, useRef, useState, type FC, type RefObject } from "react";
import { entry, useKnobs } from "@rouge-kit/canvas";
import { useCommandHandler, useCommandPlace } from "@rouge-kit/commands";
import { Button, CommandMenuBar, Preview, Row } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { fake, Fakes, realOf } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { GoApps, GoFiles, GoHome, GoTrash } from "./commands.ts";
import { DISCARDED, entries, FOLDERS, readings, sampleCache, sampleEdits } from "./files.canvas.tsx";
import { Files, type AccountPlaces } from "./files.tsx";
import type { FolderEntry } from "./folderCache.ts";
import { useDockFolders } from "./useDockFolders.ts";
import { useExternalDisks } from "./useExternalDisks.ts";
import { FolderCacheContext, useFolder } from "./useFolder.ts";
import { useFolderView } from "./useFolderView.ts";
import { useNavigation, type NavigationController } from "./useNavigation.ts";
import { useSidebar } from "./useSidebar.ts";
import { useTrash, type DiscardedItem, type TrashQuestion } from "./useTrash.ts";
import { useTrashPlace } from "./useTrashPlace.ts";
import { useTrashSelection } from "./useTrashSelection.ts";
import { useVisibleDetails } from "./useVisibleDetails.ts";
import { useWindowState } from "./useWindowState.ts";
import { TRASH_PATH, type FilesView, type WindowState } from "./windowState.ts";

//
// Constants.
//

function folder(name: string, label: string): FolderEntry {
  return { name, label, kind: "directory" };
}

// The four folders of Home, under the names the sidebar and the Go menu use.
const HOME_ENTRIES = [
  folder("apps", t.string`Apps`), folder("config", t.string`Config`),
  folder("files", t.string`Files`), folder("trash", t.string`Trash`),
];
const TITLES = new Map([["", t.string`Home`], ...HOME_ENTRIES.map(row => [row.name, row.label ?? row.name] as const)]);

// Invented contents. Apps shows plain folders until T771's design arrives.
const ACCOUNT = new Map<string, readonly FolderEntry[]>([
  ["", HOME_ENTRIES],
  ...Array.from(FOLDERS, ([path, items]) => [path ? `files/${path}` : "files", items] as const),
  ["apps", entries(["com.rougeos.Files/", "com.rougeos.Notes/", "com.rougeos.Preview/", "com.rougeos.Terminal/"])],
  ["apps/com.rougeos.Notes", entries(["cache/", "data/"])],
  ["apps/com.rougeos.Notes/data", entries(["notes.sqlite"])],
  ["config", [
    ...entries(["autostart/", "desktop/", "xdg/"]), { name: "user-dirs.dirs", kind: "file", size: 412 } as FolderEntry,
  ]],
  ["config/desktop", entries(["appearance.toml", "keyboard.toml"])],
]);

const WINDOW = { group: "Apps/Files", size: [1028, 692], padding: 24, background: "sunken" } as const;
const STILL = { ...WINDOW, group: "Apps/Files/Home states", hidden: true } as const;

const at = (path: string, selected: readonly string[] = []): WindowState => ({ path, selected, direction: "ascending" });

//
// Props.
//

interface SampleAccountProps {
  readonly initial: WindowState;
  readonly initialView?: FilesView;
  readonly isReadOnly: boolean;
  /** For a still: the menu that is open as the window appears. */
  readonly openMenu?: string;
}

interface MenuStripProps {
  readonly openMenu: string | undefined;
  readonly navigation: RefObject<NavigationController | undefined>;
}

//
// Style.
//

const Bar = tiwi(Row)`
  w-[980px]
  items-center
  gap-1
  px-2
  py-1
  mb-2
  rounded-lg
  bg-surface-1
`;

const AppName = tiwi.text`
  px-2
  text-sm
  font-semibold
  text-primary
`;

//
// Component.
//

// Stands in for the desktop's menu bar, drawn from the window's own commands.
const MenuStrip: FC<MenuStripProps> = props => {
  const { openMenu, navigation } = props;
  const { registry } = useCommandPlace();
  useCommandHandler(GoHome, () => navigation.current?.go(""));
  useCommandHandler(GoFiles, () => navigation.current?.go("files"));
  useCommandHandler(GoApps, () => navigation.current?.go("apps"));
  useCommandHandler(GoTrash, () => navigation.current?.go(TRASH_PATH));

  return (
    <Bar role="none">
      <AppName>{t`Files`}</AppName>
      <CommandMenuBar
        registry={registry}
        defaultOpen={openMenu}
        testID="files-menus"
        title={menu => <Button variant="light" isBare>{menu.title}</Button>}
      />
    </Bar>
  );
};

const SampleAccount: FC<SampleAccountProps> = props => {
  const { initial, initialView = "list", isReadOnly, openMenu } = props;
  const [state, setState] = useState(initial);
  const [view, changeView] = useState(initialView);
  const [folders, setFolders] = useState<ReadonlyMap<string, readonly FolderEntry[]>>(ACCOUNT);
  const [editing, setEditing] = useState<FolderEntry | "newFolder">();
  const [discarded, setDiscarded] = useState(DISCARDED);
  const current = useRef<NavigationController>(undefined);
  // Nothing in Home itself can change. Apps and Config follow the one switch.
  const isWritable = (path: string) => path === "files" || path.startsWith("files/")
    || !isReadOnly && /^(apps|config)(\/|$)/.test(path);
  const account = useMemo((): AccountPlaces => ({
    filesPath: "files", appsPath: "apps",
    isReadOnly: path => path !== TRASH_PATH && !isWritable(path),
  }), [isReadOnly]);
  // The Trash writer only has to exist: moving is faked below.
  const cache = useMemo(() => ({
    ...sampleCache(folders, { readThumbnail: async () => undefined }), trash: {} as never,
  }), [folders]);

  const restore = (item: DiscardedItem, name: string, onRestored: (folder: string, name: string) => void) => {
    const target = item.folder ? `files/${item.folder}` : "files";
    setFolders(new Map(folders).set(target, [...folders.get(target) ?? [], { name, kind: item.kind }]));
    setDiscarded(discarded.filter(row => row !== item));
    onRestored(target, name);
  };
  const fakes = [
    fake(useExternalDisks, () => undefined),
    fake(useDockFolders, () => ({ action: () => undefined })),
    fake(useTrashPlace, () => true),
    fake(useTrash, function usePreviewTrash(isShown, onRestored) {
      const [question, ask] = useState<TrashQuestion>();
      return {
        status: "ready",
        items: isShown ? discarded : [],
        isPending: false,
        question,
        problem: undefined,
        putBack(item) {
          const target = item.folder ? `files/${item.folder}` : "files";
          if (folders.get(target)?.some(row => row.name === item.name)) {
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
    fake(useTrashSelection, (window, listing) => {
      const { path, selected } = window;
      const move = (keys = selected) => {
        if (!listing || !isWritable(path)) return;
        const moved = listing.entries.filter(row => keys.includes(row.name));
        setFolders(new Map(folders).set(path, listing.entries.filter(row => !moved.includes(row))));
        setDiscarded([...moved.map((row): DiscardedItem => ({
          id: row.name, name: row.name, kind: row.kind, folder: path.slice("files/".length),
          trashedAt: Date.UTC(2026, 11, 30, 11, 4), size: row.kind === "file" ? 12200 : undefined, target: undefined,
        })), ...discarded]);
        setState(value => ({ ...value, selected: [] }));
      };
      return {
        canMove: isWritable(path) && selected.length > 0,
        canMoveItems: keys => isWritable(path) && keys.length > 0,
        canUndo: false,
        isPending: false,
        answer: undefined,
        move: async keys => move(keys),
        undo: async () => {},
        forget: () => {},
        clearAnswer: () => {},
      };
    }),
    fake(useWindowState, () => ({
      state, get: () => state, update: change => setState(value => ({ ...value, ...change })),
    })),
    fake(useSidebar, function usePreviewSidebar() {
      const [width, resize] = useState(200);
      const [isCollapsed, setCollapsed] = useState(false);
      return { width, isCollapsed, resize, setCollapsed };
    }),
    fake(useFolderView, () => ({ view, changeView })),
    fake(useFolder, function usePreviewFolder(path, favorites) {
      const real = realOf(useFolder)(path, favorites);
      return { ...real, byteTitle: TITLES.get(path) };
    }),
    // Home's trash folder is the Trash view, never the two folders inside it.
    fake(useNavigation, function usePreviewNavigation(window, onVisit, onSearch) {
      const navigation = realOf(useNavigation)(window, onVisit, onSearch);
      const { path, selected } = window.state;
      const isTrashRow = (target: string, keys: readonly string[]) => target === "" && keys.length === 1 && keys[0] === "trash";
      const sample: NavigationController = {
        ...navigation,
        go(target, keys = []) {
          // In Columns a selected folder shows what it holds at once. So does Trash.
          if (target === "trash" || view === "columns" && isTrashRow(target, keys)) navigation.go(TRASH_PATH);
          else navigation.go(target, keys);
        },
        select(keys) {
          if (view === "columns" && isTrashRow(path, keys)) navigation.go(TRASH_PATH);
          else navigation.select(keys);
        },
        openFolder(key, shown) {
          if (path === "" && key === "trash") navigation.go(TRASH_PATH);
          else navigation.openFolder(key, shown);
        },
        parent() {
          if (path === TRASH_PATH) navigation.go("", view === "columns" ? [] : ["trash"]);
          else navigation.parent();
        },
      };
      // A view changed to Columns with Trash selected must not list its folder.
      useLayoutEffect(() => {
        if (view === "columns" && isTrashRow(path, selected)) window.update({ selected: [] });
      }, [view, path, selected]);
      current.current = sample;
      return sample;
    }),
    sampleEdits({ cache, folders, editing, setEditing, setFolders, setState, isWritable }),
    fake(useVisibleDetails, (_, _path, listing) => ({ details: readings(listing), onRowsInView: () => {} })),
  ];

  return (
    <Fakes fakes={fakes}>
      <FolderCacheContext value={cache}>
        <Files
          account={account}
          menuBar={<MenuStrip openMenu={openMenu} navigation={current} />}
          testID="files"
        />
      </FolderCacheContext>
    </Fakes>
  );
};

// The one open question, as a switch over the window.
const SwitchableAccount: FC<Pick<SampleAccountProps, "initial">> = props => {
  const { initial } = props;
  const knobs = useKnobs({ appsAndConfigReadOnly: true });

  return <SampleAccount initial={initial} isReadOnly={knobs.appsAndConfigReadOnly} />;
};

//
// Entries.
//

export const HomeAndGo = entry("Home and Go menu", () => <SwitchableAccount initial={at("files")} />, WINDOW);

// Each state by itself, for pictures.
export const HomeList = entry("Home", () => <SampleAccount initial={at("")} isReadOnly />, STILL);
export const HomeSelected = entry("Home, a folder selected", () => (
  <SampleAccount initial={at("", ["files"])} isReadOnly />
), STILL);
export const HomeIcons = entry("Home in Large Icons", () => (
  <SampleAccount initial={at("")} initialView="icons" isReadOnly />
), STILL);
export const HomeColumns = entry("Columns from Home", () => (
  <SampleAccount initial={at("files", ["Projects"])} initialView="columns" isReadOnly />
), STILL);
export const FilesFolder = entry("Files", () => <SampleAccount initial={at("files")} isReadOnly />, STILL);
export const FilesSelected = entry("Files, a file selected", () => (
  <SampleAccount initial={at("files", ["Weekend notes.md"])} isReadOnly />
), STILL);
export const TrashFromHome = entry("Trash", () => (
  <SampleAccount initial={at(TRASH_PATH, ["Report 2.pdf"])} isReadOnly />
), STILL);
export const AppsReadOnly = entry("Apps, read only", () => <SampleAccount initial={at("apps")} isReadOnly />, STILL);
export const ConfigReadOnly = entry("Config, read only", () => <SampleAccount initial={at("config")} isReadOnly />, STILL);
export const AppsWritable = entry("Apps, writable", () => <SampleAccount initial={at("apps")} isReadOnly={false} />, STILL);
export const GoInHome = entry("Go menu in Home", () => (
  <Preview>
    <SampleAccount initial={at("")} isReadOnly openMenu="Go" />
  </Preview>
), STILL);
export const GoInFiles = entry("Go menu in Files", () => (
  <Preview>
    <SampleAccount initial={at("files")} isReadOnly openMenu="Go" />
  </Preview>
), STILL);
export const GoInTrash = entry("Go menu in Trash", () => (
  <Preview>
    <SampleAccount initial={at(TRASH_PATH)} isReadOnly openMenu="Go" />
  </Preview>
), STILL);
