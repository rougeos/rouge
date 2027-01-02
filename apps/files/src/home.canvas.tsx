// Home, one level above Files, what Apps and Config hold, and Apps as a list of apps (T2985, T771).
// The window is the real Files over an invented account folder. Nothing is started, removed or
// written.
import { useLayoutEffect, useMemo, useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { useCommandPlace } from "@rouge-kit/commands";
import { Button, Column, CommandMenuBar, FolderIcon, Preview, Row, type FolderKind } from "@rouge-kit/components";
import { approvedIconFakes, approvedIconFile, type ApprovedApp } from "@rouge-kit/components/canvas-icons";
import { t, type Text } from "@rouge-kit/intl";
import { fake, Fakes, realOf } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { APPS_PATH, CONFIG_PATH, HOME_PATH, isLookOnly } from "./accountPlaces.ts";
import { DISCARDED, FOLDERS, entries, readings, sampleCache, sampleEdits } from "./files.canvas.tsx";
import { Files, type FilesProps } from "./files.tsx";
import type { FolderEntry } from "./folderCache.ts";
import { useAppsPlace, type AppEntry, type AppQuestion, type AppsPlaceController } from "./useAppsPlace.ts";
import { useDockFolders } from "./useDockFolders.ts";
import { useExternalDisks } from "./useExternalDisks.ts";
import { useFileOpening } from "./useFileOpening.ts";
import { FolderCacheContext, useFolder } from "./useFolder.ts";
import { useFolderView } from "./useFolderView.ts";
import { useSidebar } from "./useSidebar.ts";
import { useStandardFolders } from "./useStandardFolders.ts";
import { useSystemClipboard } from "./useSystemClipboard.ts";
import { useTrash, type DiscardedItem, type TrashQuestion } from "./useTrash.ts";
import { useTrashPlace } from "./useTrashPlace.ts";
import { useTrashRemoval, type RemovalQuestion } from "./useTrashRemoval.ts";
import { useTrashSelection } from "./useTrashSelection.ts";
import { useVisibleDetails } from "./useVisibleDetails.ts";
import { useWindowState } from "./useWindowState.ts";
import { TRASH_PATH, type FilesView, type WindowState } from "./windowState.ts";

//
// Types.
//

interface SampleApp {
  readonly id: string;
  readonly name: string;
  /** One of our approved icons; an app without one is made up, and so is its icon. */
  readonly approved?: ApprovedApp;
  readonly size?: string;
  readonly hasData?: boolean;
  readonly isSystemApp?: boolean;
  readonly isRemoved?: boolean;
  /** Documents in the app's own Home. */
  readonly documents?: readonly string[];
}

//
// Constants.
//

// The sample apps of the T771 prototype.
const SAMPLES: readonly SampleApp[] = [
  { id: "com.rougeos.Calendar", name: t.string`Calendar`, approved: "Calendar", hasData: false },
  { id: "com.rougeos.Files", name: t.string`Files`, approved: "Files", size: "4 MB", isSystemApp: true },
  { id: "com.rougeos.Mail", name: t.string`Mail`, approved: "Mail", size: "286 MB" },
  { id: "com.rougeos.Notes", name: t.string`Notes`, approved: "Notes", size: "12 MB", documents: ["Trip checklist.md"] },
  { id: "com.example.Radio", name: "Radio", hasData: true },
  { id: "com.rougeos.Settings", name: t.string`Settings`, approved: "Settings", size: "640 KB", isSystemApp: true },
  { id: "com.rougeos.Music", name: t.string`Music`, approved: "Music", size: "1.2 GB", documents: ["Concert set list.txt"], isRemoved: true },
  { id: "com.example.Sketchbook", name: "Sketchbook", size: "83 MB", isRemoved: true },
];

// Two made-up icons, as full squares: they are given our tile's shape like any app's.
function madeIcon(hue: readonly [number, number, number], mark: readonly number[]) {
  const side = 128;
  const rgba = new Uint8Array(side * side * 4);
  for (let y = 0; y < side; y++) {
    for (let x = 0; x < side; x++) {
      const isInk = x >= 32 && x < 96 && y >= 32 && y < 96
        && ((mark[Math.floor(y / 8) - 4] ?? 0) & (128 >> (Math.floor(x / 8) - 4)));
      rgba.set([...hue.map(base => isInk ? 255 : base + (255 - base) * (1 - y / side) * 0.25), 255], (y * side + x) * 4);
    }
  }
  return { width: side, height: side, rgba };
}

const MADE_ICONS = {
  "com.example.Radio": madeIcon([225, 52, 120], [0, 36, 165, 189, 189, 165, 36, 0]),
  "com.example.Sketchbook": madeIcon([20, 155, 117], [3, 7, 14, 28, 56, 112, 224, 128]),
};

const APPS: readonly AppEntry[] = SAMPLES.map(app => ({
  id: app.id, revision: 0, name: app.name, publisher: "Orchard Studio", size: app.size,
  hasData: app.hasData ?? (app.size ? true : undefined),
  isSystemApp: !!app.isSystemApp, isInstalled: !app.isRemoved,
  icon: app.approved ? approvedIconFile(app.approved) : { folder: "made", file: app.id, stamp: "1" },
}));

// The list as the installed app has it today: nothing is removed or reinstalled from it.
const AS_BUILT = { isRemovalOffered: false, isReinstallOffered: false } as const;

const LONG_NAMES: Partial<AppsPlaceController> = {
  ...AS_BUILT,
  entries: APPS.map(app => app.id === "com.rougeos.Notes" || app.id === "com.rougeos.Music"
    ? { ...app, name: "Orchard Studio Field Recording Notebook and Concert Archive" } : app),
};

const NOT_KNOWN: Partial<AppsPlaceController> = {
  ...AS_BUILT,
  entries: APPS.filter(app => app.isInstalled).map(app => ({ ...app, hasData: undefined, size: undefined })),
  isIncomplete: true,
  removed: "unknown",
};

const STANDARD = { documents: "Documents", downloads: "Downloads", projects: "Projects" } as const;
function folder(name: string, label: string): FolderEntry {
  return { name, label, kind: "directory" };
}

// An app's own folder, as Show App Data opens it.
const APP_FOLDERS = SAMPLES.flatMap((app): [string, readonly FolderEntry[]][] => {
  const at = `${APPS_PATH}/${app.id}`;
  return [
    [at, [
      folder("home", t.string`App Home`), folder("data", t.string`Data`),
      folder("settings", t.string`Settings`), folder("state", t.string`Saved State`),
    ]],
    [`${at}/home`, entries(app.documents ?? [])],
    [`${at}/data`, entries([`${app.id}.sqlite`])],
    [`${at}/settings`, entries(["preferences.json"])],
    [`${at}/state`, entries(["windows.json"])],
  ];
});

// Invented contents.
const ACCOUNT = new Map<string, readonly FolderEntry[]>([
  ...FOLDERS,
  ...APP_FOLDERS,
  [CONFIG_PATH, [
    ...entries(["autostart/", "desktop/", "xdg/"]), { name: "user-dirs.dirs", kind: "file" },
  ]],
  [`${CONFIG_PATH}/desktop`, entries(["appearance.toml", "keyboard.toml"])],
]);

const TITLES = new Map<string, Text>([
  ...SAMPLES.flatMap((app): [string, Text][] => {
    const at = `${APPS_PATH}/${app.id}`;
    return [[at, app.name], [`${at}/home`, t`App Home`], [`${at}/data`, t`Data`], [`${at}/settings`, t`Settings`], [`${at}/state`, t`Saved State`]];
  }),
]);

const KINDS: readonly FolderKind[] = ["files", "apps", "config", "documents", "downloads", "projects"];
const TILES = [16, 48, 96];

const WINDOW = { group: "Apps/Files/Places", size: [1028, 692], padding: 24, background: "sunken" } as const;

const at = (path: string, selected: readonly string[] = []): WindowState => ({ path, selected, direction: "ascending" });

//
// Props.
//

export interface SampleAccountProps {
  readonly initial: WindowState;
  readonly initialView?: FilesView;
  readonly size?: FilesProps["size"];
  /** For a still: the menu that is open as the window appears. */
  readonly openMenu?: string;
  /** For a still: the question over the window, about the app of this id. */
  readonly initialPrompt?: { readonly id: string; readonly question: AppQuestion };
  /** What the list of apps answers, where an entry shows one of its states. */
  readonly appsState?: Partial<AppsPlaceController>;
}

interface MenuStripProps {
  readonly width: number;
  readonly openMenu: string | undefined;
}

//
// Style.
//

const Bar = tiwi(Row)`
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

const Sheet = tiwi(Column)`
  p-6
  gap-4
`;

const Line = tiwi(Row)`
  items-center
  gap-6
`;

const Chosen = tiwi(Row)`
  items-center
  gap-4
  px-3
  py-1
  rounded-md
  bg-accent
`;

const Kind = tiwi.text`
  w-24
  text-sm
  text-primary
`;

//
// Component.
//

// Stands in for the desktop's menu bar, drawn from the window's own commands.
const MenuStrip: FC<MenuStripProps> = props => {
  const { width, openMenu } = props;
  const { registry } = useCommandPlace();

  return (
    <Bar role="none" style={{ w: width }}>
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

export const SampleAccount: FC<SampleAccountProps> = props => {
  const { initial, initialView = "list", size = [980, 600], openMenu, initialPrompt, appsState } = props;
  const [state, setState] = useState(initial);
  const [view, changeView] = useState(initialView);
  const [changed, setFolders] = useState<ReadonlyMap<string, readonly FolderEntry[]>>(ACCOUNT);
  const [editing, setEditing] = useState<FolderEntry | "newFolder">();
  const [discarded, setDiscarded] = useState(DISCARDED);
  const [apps, setApps] = useState(APPS);
  const [isGroupedByStatus, groupByStatus] = useState(true);
  const [question, setQuestion] = useState(() => {
    const app = APPS.find(item => item.id === initialPrompt?.id);
    return app && initialPrompt ? { app, question: initialPrompt.question } : undefined;
  });
  const [message, setMessage] = useState<Text>();
  const [deletionFailure, setDeletionFailure] = useState<AppEntry>();
  const folders = useMemo(() => new Map([
    ...changed,
    [HOME_PATH, [
      folder("apps", t.string`Apps`), folder("config", t.string`Config`), folder("files", t.string`Files`),
      { ...folder("trash", t.string`Trash`), ...discarded.length > 0 && { isFull: true as const } },
    ]],
    [APPS_PATH, apps.map(app => folder(app.id, app.name))],
  ]), [changed, discarded.length, apps]);
  const isWritable = (path: string) => !isLookOnly(path) && path !== TRASH_PATH;
  // The Trash writer only has to exist: moving is faked below.
  const cache = useMemo(() => ({
    ...sampleCache(folders, { readThumbnail: async () => undefined }), trash: {} as never,
  }), [folders]);

  const act = (app: AppEntry, action: "open" | "reinstall" | "keep" | "reset" | "delete") => {
    const { name } = app;
    setDeletionFailure(undefined);
    if (action === "open") {
      setMessage(app.id === "com.example.Radio"
        ? t`Preview only. “${name}” couldn’t start.` : t`Preview only. “${name}” would open now.`);
      return;
    }
    if (action === "delete" && app.isInstalled && app.id === "com.rougeos.Mail") {
      // The app is gone and its data is not. Delete Data asks anew.
      const retained = { ...app, revision: app.revision + 1, isInstalled: false };
      setApps(apps.map(item => item === app ? retained : item));
      setMessage(undefined);
      setDeletionFailure(retained);
      return;
    }
    if (action === "delete" || action === "keep" && app.hasData === false) {
      setApps(apps.filter(item => item !== app));
      setState(value => ({ ...value, selected: [] }));
      setMessage(action === "keep" ? t`Preview only. Removed “${name}”.`
        : app.isInstalled ? t`Preview only. Removed “${name}” and its data.` : t`Preview only. Deleted saved data for “${name}”.`);
      return;
    }
    const isInstalled = action !== "keep";
    setApps(apps.map(item => item !== app ? item : {
      ...app, revision: app.revision + 1, isInstalled, hasData: action === "reset" ? false : app.hasData,
      size: action === "reset" ? undefined : app.size,
    }));
    setMessage(action === "reset" ? t`Preview only. Reset “${name}”. It’s still installed.`
      : isInstalled ? t`Preview only. Reinstalled “${name}” with its saved data.`
      : t`Preview only. Removed “${name}” and kept its data.`);
  };

  const restore = (item: DiscardedItem, name: string, onRestored: (folder: string, names: string[]) => void) => {
    const target = item.folder ?? "";
    setFolders(new Map(changed).set(target, [...changed.get(target) ?? [], { name, kind: item.kind }]));
    setDiscarded(discarded.filter(row => row !== item));
    onRestored(target, [name]);
  };
  const fakes = [
    ...approvedIconFakes(MADE_ICONS),
    // As the real one: nothing where Apps is not the place shown.
    fake(useAppsPlace, isShown => !isShown ? undefined : ({
      entries: apps,
      status: "ready",
      isIncomplete: false,
      removed: "known",
      leftOut: 0,
      isRemovalOffered: true,
      isReinstallOffered: true,
      isGroupedByStatus,
      prompt: question && apps.includes(question.app) ? question : undefined,
      message,
      deletionFailure,
      groupByStatus,
      ask: (app, question) => setQuestion({ app, question }),
      cancel: () => setQuestion(undefined),
      act,
      ...appsState,
    })),
    fake(useExternalDisks, () => undefined),
    fake(useDockFolders, () => ({ action: () => undefined })),
    fake(useSystemClipboard, () => ({
      hasFiles: false, copy: async () => true, read: async () => ({ files: [], text: undefined }),
    })),
    fake(useFileOpening, () => ({
      hasFileOpening: false, canOpenSelection: false, problem: undefined, question: undefined, isOpening: false,
      chosen: () => {}, done: () => {}, open: () => {}, openSelection: () => {}, openWith: () => {}, dismiss: () => {},
    })),
    fake(useTrashPlace, () => true),
    fake(useTrash, function usePreviewTrash(isShown, _selected, onRestored) {
      const [asked, ask] = useState<TrashQuestion>();
      return {
        status: "ready",
        items: isShown ? discarded : [],
        isPending: false,
        question: asked,
        problem: undefined,
        putBack([item]) {
          const target = item.folder ?? "";
          if (changed.get(target)?.some(row => row.name === item.name)) {
            const otherName = item.name.replace(/(\.[^.]*)?$/, " 2$1");
            ask({ item, otherName, otherLabel: otherName });
          } else {
            restore(item, item.name, onRestored);
          }
        },
        confirm() {
          if (asked) restore(asked.item, asked.otherName, onRestored);
          ask(undefined);
        },
        cancel: () => ask(undefined),
        retry: () => {},
      };
    }),
    fake(useTrashRemoval, function usePreviewRemoval() {
      const [asked, ask] = useState<RemovalQuestion>();
      const confirmed = ({ id, name, label, kind }: DiscardedItem) => (
        { key: id, name: label ?? name, isFolder: kind === "directory", proof: "unsupported" as const }
      );
      return {
        isPending: !!asked, isRemoving: false, question: asked, problem: undefined,
        askToDelete: items => ask({ kind: "delete", items: items.map(confirmed) }),
        askToEmpty: items => ask({ kind: "empty", items: items.map(confirmed) }),
        confirm() {
          const gone = new Set(asked?.items.map(item => item.key));
          setDiscarded(current => current.filter(item => !gone.has(item.id)));
          ask(undefined);
        },
        cancel: () => ask(undefined),
      };
    }),
    fake(useTrashSelection, (window, listing) => {
      const { path, selected } = window;
      const move = (keys: readonly string[] = selected) => {
        if (!listing || !isWritable(path)) return;
        const moved = listing.entries.filter(row => keys.includes(row.name));
        setFolders(new Map(changed).set(path, listing.entries.filter(row => !moved.includes(row))));
        setDiscarded([...moved.map((row): DiscardedItem => ({
          id: row.name, name: row.name, kind: row.kind, folder: path,
          trashedAt: Date.UTC(2026, 11, 30, 11, 4), size: row.kind === "file" ? 12200 : undefined,
          identity: undefined, target: undefined,
        })), ...discarded]);
        setState(value => ({ ...value, selected: [] }));
      };
      return {
        canMove: isWritable(path) && selected.length > 0,
        canMoveItems: keys => isWritable(path) && keys.length > 0,
        canUndo: false,
        isPending: false,
        answer: undefined,
        returned: undefined,
        move: async keys => move(keys),
        undo: async () => {},
        forget: () => {},
        clearAnswer: () => {},
      };
    }),
    fake(useWindowState, () => ({
      state, get: () => state, update: change => setState(value => ({ ...value, ...change })),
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
      const real = realOf(useFolder)(path, favorites);
      return { ...real, byteTitle: TITLES.get(path) as string | undefined };
    }),
    sampleEdits({ cache, folders, editing, setEditing, setFolders, setState, isWritable }),
    fake(useVisibleDetails, (_, _path, listing) => ({ details: readings(listing), onRowsInView: () => {} })),
  ];

  return (
    <Fakes fakes={fakes}>
      <FolderCacheContext value={cache}>
        <Files
          menuBar={<MenuStrip width={size[0]} openMenu={openMenu} />}
          size={size}
          testID="files"
        />
      </FolderCacheContext>
    </Fakes>
  );
};

// The folders with a sign, at a row's size, at 48 and at 96, and on a selected row.
const Signs: FC = () => (
  <Sheet role="none">
    {KINDS.map(kind => (
      <Line key={kind} role="none">
        <Kind>{kind}</Kind>
        {TILES.map(tile => <FolderIcon key={tile} kind={kind} size={tile * 1024 / 832} />)}
        <Chosen role="none">
          {TILES.map(tile => <FolderIcon key={tile} kind={kind} size={tile * 1024 / 832} isSelected />)}
        </Chosen>
      </Line>
    ))}
  </Sheet>
);

//
// Entries.
//

export const Home = entry("Home", () => <SampleAccount initial={at(HOME_PATH)} />, WINDOW);

export const AppsList = entry("Apps", () => <SampleAccount initial={at(APPS_PATH, ["com.rougeos.Notes"])} />, WINDOW);

export const Config = entry("Config, for looking only", () => <SampleAccount initial={at(CONFIG_PATH)} />, WINDOW);

// The states of the real list (T771).
export const AppsLongNames = entry("Apps with long names", () => (
  <SampleAccount initial={at(APPS_PATH, ["com.rougeos.Notes"])} appsState={LONG_NAMES} />
), WINDOW);

export const AppsNotKnown = entry("Apps, what could not be read", () => (
  <SampleAccount initial={at(APPS_PATH)} appsState={NOT_KNOWN} />
), WINDOW);

export const AppsUnavailable = entry("Apps, no list", () => (
  <SampleAccount initial={at(APPS_PATH)} appsState={{ ...AS_BUILT, entries: [], status: "unavailable" }} />
), WINDOW);

export const AppsDataQuestion = entry("Apps, data not known", () => (
  <Preview>
    <SampleAccount
      initial={at(APPS_PATH)}
      appsState={{ ...AS_BUILT, prompt: { app: { ...APPS[4], hasData: undefined }, question: "showData" } }}
    />
  </Preview>
), WINDOW);

export const AppsUninstalled = entry("Apps, open an uninstalled app", () => (
  <Preview>
    <SampleAccount
      initial={at(APPS_PATH)}
      appsState={{ ...AS_BUILT, prompt: { app: APPS[6], question: "uninstalled" } }}
    />
  </Preview>
), WINDOW);

export const AppsStartFailed = entry("Apps, an app that did not start", () => (
  <Preview>
    <SampleAccount
      initial={at(APPS_PATH)}
      appsState={{ ...AS_BUILT, prompt: { app: APPS[4], question: "startFailed" } }}
    />
  </Preview>
), WINDOW);

export const FolderSigns = entry("Folder signs", () => <Signs />, {
  group: "Apps/Files/Places", size: [700, 940], padding: 24,
});
