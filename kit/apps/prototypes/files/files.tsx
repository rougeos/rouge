// The Files prototype: a file browser in the manner of Finder's list view, built only from the
// component library, on a fixture database read through live queries (spec 10). Selecting a
// place in the sidebar shows its folder; a double press on a folder, or the shortcut modifier
// with Down, opens it, and with Up goes to the enclosing folder; Back and Forward (and the
// shortcut modifier with [ and ]) walk the history, each place keeping the selection it had; a
// header sorts; the search field filters the folder as you type; the toolbar's subtitle follows
// the selection; New Folder inserts a row and the table follows the database.
//
// The toolbar: Back and Forward joined in one shape with a short separator between them
// (JoinedButtons; the owner, 2026-12-18, T184: "Let's used joined buttons in the file app for the
// back forward"), and every other item spaced by the toolbar's own gap, New Folder and Share
// included (the owner, the same day: "there's no reason new folder and share to be spaced
// closer").
//
// What is fake: the disk is the fixture database; the time is the entry's fixed "now"; opening a
// file does nothing (there are no apps behind it); the share menu's targets do nothing; the free
// space is a constant; the Icons, Columns and Gallery views are not built (their segments are
// disabled); a new folder is not put into renaming, as Finder does, since the table has no
// editable cell yet.
//
// Commands (T094; kit/docs/commands.md): what the window can do is declared once in commands.ts,
// with its shortcuts and its menus; this window registers a handler for each command it can do
// (FilesCommands), and its keys, the desktop's menu bar, the toolbar's buttons and the table's
// context menu run them through the window's registry. The sidebar and the table are two panels,
// each a focus scope (D220): the table's Select All (Edit > Select All, or the key while the table
// has the focus) selects every row; with the sidebar's focus, nothing claims it and the item is
// drawn disabled.
import { CommandScope, CommandWindow, SelectAll, useCommand, useCommandHandler, useCommandRegistry, type CommandRegistry } from "@rouge-kit/commands";
import { useLiveQuery } from "@rouge-kit/live-query";
import { useFakeDb, useNow } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import {
  appWindow, chevronLeft, chevronRight, columns3, download, file, fileArchive, fileCode, fileImage, fileMusic, fileSpreadsheet,
  fileText, fileVideoCamera, folder as folderIcon, folderPlus, galleryVertical, hardDrive, house, image, layoutGrid, layoutList,
  link, mail, messageCircle, monitor, music, share, type Icon as IconData,
} from "@rouge-kit/icons";
import {
  CommandContextMenu, CommandIconButton, Icon, IconButton, JoinedButtons, Menu, SearchField, SegmentedControl, Sidebar, Table, Toolbar, ToolbarSpace, ToolbarTitle, WindowContent, WindowFrame,
  type SidebarSection, type TableColumn, type TableSort, type WindowChromePreview, type WindowLayout,
} from "@rouge-kit/components";
import { useMemo, useRef, useState, type FC, type ReactNode } from "react";
import { AsList, Back, EnclosingFolder, FILES_CONTEXT_MENU, FILES_KEYMAP, FILES_MENUS, Forward, GoToPlace, NewFolder, Open, type FilesPlace } from "./commands.ts";
import { PLACES } from "./fixture.ts";
import { containsPattern, formatCount, formatDate, formatSize, untitledName } from "./format.ts";
import { strings } from "./strings.ts";

//
// Types.
//

export interface FileItem {
  readonly id: number;
  readonly name: string;
  readonly kind: string;
  readonly size: number | null;
  readonly modified: number;
  readonly folder: 0 | 1;
}

/** What shows at the window's bottom: nothing (Finder's default), the status bar, the path bar, or both. */
export type FilesBars = "none" | "status" | "path" | "both";

type Place = FilesPlace;

interface History {
  stack: number[];
  at: number;
  /** The selection each step had when it was left, so Back and Forward put it back. */
  kept: (string[] | undefined)[];
}

//
// Constants.
//

const SIDEBAR_PLACES: Record<FilesPlace, number> = {
  home: PLACES.home,
  desktop: PLACES.desktop,
  documents: PLACES.documents,
  downloads: PLACES.downloads,
  pictures: PLACES.pictures,
  music: PLACES.music,
  applications: PLACES.applications,
  disk: PLACES.disk,
  backup: PLACES.backup,
};

const SECTIONS: SidebarSection[] = [
  {
    id: "favorites", title: strings.favorites, items: [
      { id: "home", label: strings.home, icon: house },
      { id: "desktop", label: strings.desktop, icon: monitor },
      { id: "documents", label: strings.documents, icon: fileText },
      { id: "downloads", label: strings.downloads, icon: download },
      { id: "pictures", label: strings.pictures, icon: image },
      { id: "music", label: strings.music, icon: music },
      { id: "applications", label: strings.applications, icon: appWindow },
    ],
  },
  {
    id: "locations", title: strings.locations, items: [
      { id: "disk", label: strings.systemDisk, icon: hardDrive },
      { id: "backup", label: strings.backupDrive, icon: hardDrive },
    ],
  },
];

/** A file's icon by its kind. */
export function iconFor(f: Pick<FileItem, "kind" | "folder">): IconData {
  if (f.folder) return folderIcon;
  const k = f.kind;
  if (k === "Application") return appWindow;
  if (k.endsWith("Image")) return k === "Disk Image" ? hardDrive : fileImage;
  if (k.endsWith("Audio")) return fileMusic;
  if (k.endsWith("Movie")) return fileVideoCamera;
  if (k.endsWith("Archive")) return fileArchive;
  if (k === "Spreadsheet" || k === "CSV Document") return fileSpreadsheet;
  if (k.includes("Source") || k.includes("HTML") || k.includes("CSS") || k.includes("JSON")) return fileCode;
  if (k.includes("Document") || k === "Plain Text" || k === "Presentation") return fileText;
  return file;
}

const rowKey = (f: FileItem) => String(f.id);

const SORT_SQL: Record<string, string> = {
  name: "name COLLATE NOCASE",
  modified: "modified",
  size: "size",
  kind: "kind COLLATE NOCASE",
};

/** Free space by volume (a constant: the prototype has no disks). */
const FREE: Record<number, string> = { [PLACES.backup]: "1.62 TB" };
const FREE_DEFAULT = "182.4 GB";

// 12 pt text sits high on its line: lowered half a point, as the small controls' labels (scale.ts `lower`).
const SMALL_TEXT = { size: 12, lh: 15, pt: 1 } as const;

//
// Props.
//

export interface FilesProps {
  /** The folder shown first. Default: Documents. */
  readonly start?: number;
  readonly bars?: FilesBars;
  readonly width?: number;
  readonly height?: number;
  readonly isActive?: boolean;
  /** The prototype in a window of its own (main.tsx): the frame fills the window, with the
   *  window's own controls (WindowFrame's `isAppWindow`); `width` and `height` are not used. */
  readonly isAppWindow?: boolean;
  /** The selection when the window opens (row ids). */
  readonly initialSelection?: number[];
  readonly initialSearch?: string;
  /** The window's layout (WindowFrame): `unified` by default, `divided` to compare. */
  readonly layout?: WindowLayout;
  /** Previews only: an alternative tone for the unified layout (WindowFrame). */
  readonly chromePreview?: WindowChromePreview;
  /** Where the window controls sit (WindowFrame). */
  readonly controls?: "start" | "end";
  /** Previews only, for the compare with today's sidebar (T539, under trial): the sidebar
   *  without its scroll fade, its pane giving it 4 points of room above as before. */
  readonly isSidebarFadeOff?: boolean;
  /** A row of menus under the title bar (WindowFrame), when the menus are in the window. */
  readonly menuBar?: ReactNode;
  /** The window's commands, when the caller draws its menu bar (the desktop prototype); by
   *  default the window makes its own. */
  readonly registry?: CommandRegistry;
  readonly testID?: string;
}

interface FilesCommandsProps {
  readonly canGoBack: boolean;
  readonly canGoForward: boolean;
  readonly hasEnclosingFolder: boolean;
  readonly hasSelection: boolean;
  readonly onNewFolder: () => void;
  readonly onOpen: () => void;
  readonly onStep: (by: -1 | 1) => void;
  readonly onEnclosingFolder: () => void;
  readonly onPlace: (place: FilesPlace) => void;
}

interface FilesTableCommandsProps {
  readonly hasRows: boolean;
  readonly onSelectAll: () => void;
}

interface NavigationProps {
  readonly testID: string;
}

//
// Style.
//

// Finder's path bar and status bar (View menu, both off by default): 24 pt each, 12 pt text, on
// the bar's surface under a hairline. The path's folders open on a double press, as Finder's do.
const Bar = tiwi.view`
  flex
  flex-row
  items-center
  shrink-0
  h-6
  px-3
  gap-1
  border-t
  border-line-0
  bg-surface-2
`;

const StatusText = tiwi.text`
  grow
  min-w-0
  truncate
  text-center
  text-secondary
  inactive:text-tertiary
`;

const CrumbGroup = tiwi.view`
  flex
  flex-row
  items-center
  gap-1
  min-w-0
  shrink
`;

const Crumb = tiwi.view`
  flex
  flex-row
  items-center
  gap-1
  min-w-0
  shrink
  px-1
  h-5
  rounded-sm
  corner-continuous
  text-secondary
  active:bg-fill-3
  inactive:text-tertiary
`;

const CrumbText = tiwi.text`
  min-w-0
  truncate
`;

const Chevron = tiwi.view`
  shrink-0
  text-tertiary
`;

const SearchBox = tiwi.view`
  w-[180px]
  shrink
`;

const Body = tiwi.view`
  flex
  flex-row
  w-full
  h-full
  min-h-0
`;

// Unified, the sidebar is on the window's own background, with no edge (windowFrame.tsx). It
// gives the sidebar no room above: the sidebar's rows start on the list's top edge, the content
// card's top line (T539); without the fade (the compare), the 4 points of before.
const SidePane = tiwi.view`
  flex
  flex-col
  w-[200px]
  shrink-0
  h-full

  ${{
    padded: "pt-1",
    layout: {
      divided: `
        bg-surface-2
        border-r
        border-line-0
      `,
      unified: "",
    },
  }}
`;

// The table fills the content area: its header starts at the area's top, with no margin (T126).
const TablePane = tiwi.view`
  flex
  flex-col
  grow
  min-h-0
`;

//
// Component.
//

/** What the window can do now: a handler for each of its commands (commands.ts). */
const FilesCommands: FC<FilesCommandsProps> = props => {
  const { canGoBack, canGoForward, hasEnclosingFolder, hasSelection, onNewFolder, onOpen, onStep, onEnclosingFolder, onPlace } = props;
  useCommandHandler(NewFolder, onNewFolder);
  useCommandHandler(Open, onOpen, { isEnabled: hasSelection });
  useCommandHandler(Back, () => onStep(-1), { isEnabled: canGoBack });
  useCommandHandler(Forward, () => onStep(1), { isEnabled: canGoForward });
  useCommandHandler(EnclosingFolder, onEnclosingFolder, { isEnabled: hasEnclosingFolder });
  useCommandHandler(GoToPlace, (to) => onPlace(to.place));
  // The only view built: checked, and choosing it changes nothing.
  useCommandHandler(AsList, () => {}, { isChecked: true });
  return null;
};

/** What the table's panel can do: Select All selects every row it shows. */
const FilesTableCommands: FC<FilesTableCommandsProps> = props => {
  const { hasRows, onSelectAll } = props;
  useCommandHandler(SelectAll, onSelectAll, { isEnabled: hasRows });
  return null;
};

/** Back and Forward joined in one shape, each a command's button. */
const Navigation: FC<NavigationProps> = props => {
  const { testID } = props;
  const back = useCommand(Back);
  const forward = useCommand(Forward);

  return (
    <JoinedButtons label={strings.navigation} testID={`${testID}-navigation`}>
      <IconButton icon={chevronLeft} label={back.title} shortcut={back.shortcut} isDisabled={!back.isEnabled} onPress={() => back.invoke()} testID={`${testID}-back`} />
      <IconButton icon={chevronRight} label={forward.title} shortcut={forward.shortcut} isDisabled={!forward.isEnabled} onPress={() => forward.invoke()} testID={`${testID}-forward`} />
    </JoinedButtons>
  );
};

export const Files: FC<FilesProps> = props => {
  const {
    start = PLACES.documents, bars = "none", width = 980, height = 600, isActive = true, isAppWindow, initialSelection, initialSearch = "", layout = "unified",
    chromePreview, controls, isSidebarFadeOff = false, menuBar, registry, testID = "files",
  } = props;
  const ownRegistry = useCommandRegistry(FILES_KEYMAP, FILES_MENUS);
  const db = useFakeDb();
  const now = useNow();
  const [history, setHistory] = useState<History>({ stack: [start], at: 0, kept: [undefined] });
  const folder = history.stack[history.at]!;
  const [selected, setSelected] = useState<string[]>(() => (initialSelection ?? []).map(String));
  const [sort, setSort] = useState<TableSort>({ column: "name", direction: "ascending" });
  const [search, setSearch] = useState(initialSearch);
  const [reveal, setReveal] = useState<string | undefined>(undefined);

  const order = `${SORT_SQL[sort.column] ?? "name"} ${sort.direction === "ascending" ? "ASC" : "DESC"}, name COLLATE NOCASE, id`;
  const rows = useLiveQuery<FileItem>(
    `SELECT id, name, kind, size, modified, folder FROM files WHERE parent = ? AND name LIKE ? ESCAPE '\\' ORDER BY ${order}`,
    [folder, containsPattern(search)], ["files"],
  );
  // The folder's ancestors, the disk first: the path bar, the title, and the enclosing folder.
  const path = useLiveQuery<{ id: number; name: string; depth: number }>(
    `WITH RECURSIVE up(id, parent, name, depth) AS (
       SELECT id, parent, name, 0 FROM files WHERE id = ?
       UNION ALL SELECT f.id, f.parent, f.name, up.depth + 1 FROM files f JOIN up ON f.id = up.parent)
     SELECT id, name, depth FROM up ORDER BY depth DESC`,
    [folder], ["files"],
  );
  const title = path[path.length - 1]?.name ?? "";
  const parent = path.length > 1 ? path[path.length - 2]!.id : undefined;
  const volume = path[0]?.id ?? PLACES.disk;

  const byId = useMemo(() => new Map(rows.map((r) => [String(r.id), r])), [rows]);
  const shownSelected = selected.filter((k) => byId.has(k));

  const columns = useMemo<TableColumn<FileItem>[]>(() => [
    { id: "name", title: strings.name, value: (f) => f.name, isSortable: true, icon: iconFor },
    { id: "modified", title: strings.dateModified, value: (f) => formatDate(f.modified, now), width: 190, isSortable: true },
    { id: "size", title: strings.size, value: (f) => formatSize(f.size), width: 84, isNumeric: true, isSortable: true },
    { id: "kind", title: strings.kind, value: (f) => f.kind, width: 160, isSortable: true },
  ], [now]);

  // ---------------------------------------------------------------- navigation

  const state = useRef({ history, selected, byId, parent, folder });
  state.current = { history, selected, byId, parent, folder };

  // One table for every folder: a folder change gives it new rows and shows their start (or the
  // row kept for the folder) in the same frame (`contentKey`); the focus stays where it was.
  const go = (to: number, o: { select?: string[] } = {}) => {
    const { history: h, selected: sel, folder: here } = state.current;
    if (to === here) return;
    const kept = h.kept.slice(0, h.at + 1);
    kept[h.at] = sel;
    setHistory({ stack: [...h.stack.slice(0, h.at + 1), to], at: h.at + 1, kept: [...kept, undefined] });
    setSelected(o.select ?? []);
    setReveal(o.select?.[0]);
    setSearch("");
  };
  const step = (by: -1 | 1) => {
    const { history: h, selected: sel } = state.current;
    const at = h.at + by;
    if (at < 0 || at >= h.stack.length) return;
    const kept = [...h.kept];
    kept[h.at] = sel;
    setHistory({ stack: h.stack, at, kept });
    const back = kept[at] ?? [];
    setSelected(back);
    setReveal(back[0]);
    setSearch("");
  };
  const open = (keys: string[]) => {
    const folders = keys.map((k) => state.current.byId.get(k)).filter((f): f is FileItem => !!f && f.folder === 1);
    // One folder opens in place; files have no app behind them in the prototype.
    if (keys.length === 1 && folders.length === 1) go(folders[0]!.id);
  };
  const enclosing = () => {
    const { parent: up, folder: here } = state.current;
    if (up != null) go(up, { select: [String(here)] });
  };
  const newFolder = () => {
    const { folder: here } = state.current;
    const names = db.raw.all<{ name: string }>("SELECT name FROM files WHERE parent = ?", [here]).map((r) => r.name);
    const id = (db.get<{ id: number }>("SELECT coalesce(max(id), 0) + 1 AS id FROM files")?.id ?? 1);
    db.run("INSERT INTO files (id, parent, name, kind, size, modified, folder) VALUES (?, ?, ?, ?, NULL, ?, 1)",
      [id, here, untitledName(names), strings.folder, Math.floor(now.getTime() / 1000)], ["files"]);
    setSearch("");
    setSelected([String(id)]);
    setReveal(String(id));
  };

  const place = (Object.keys(SIDEBAR_PLACES) as Place[]).find((p) => SIDEBAR_PLACES[p] === folder) ?? null;
  const total = rows.length;
  const shouldShowPath = bars === "path" || bars === "both";
  const shouldShowStatus = bars === "status" || bars === "both";

  const toolbar = (
    <Toolbar label={title} testID={`${testID}-toolbar`}>
      <Navigation testID={testID} />
      <ToolbarTitle title={title} subtitle={formatCount(total, shownSelected.length)} testID={`${testID}-title`} />
      <ToolbarSpace />
      <SegmentedControl
        label={strings.view}
        value="list"
        options={[
          { value: "icons", label: strings.icons, icon: layoutGrid, isIconOnly: true, isDisabled: true },
          { value: "list", label: strings.list, icon: layoutList, isIconOnly: true },
          { value: "columns", label: strings.columns, icon: columns3, isIconOnly: true, isDisabled: true },
          { value: "gallery", label: strings.gallery, icon: galleryVertical, isIconOnly: true, isDisabled: true },
        ]}
        testID={`${testID}-view`}
      />
      <CommandIconButton command={NewFolder} icon={folderPlus} testID={`${testID}-new-folder`} />
      <Menu
        label={strings.shareTo}
        entries={[
          { value: "messages", label: strings.messages, icon: messageCircle },
          { value: "mail", label: strings.mail, icon: mail },
          { separator: true },
          { value: "link", label: strings.copyLink, icon: link },
        ]}
        onAction={() => {}}
        testID={`${testID}-share`}
        trigger={<IconButton icon={share} label={strings.share} isDisabled={shownSelected.length === 0} />}
      />
      <SearchBox><SearchField variant="light" value={search} onChange={setSearch} testID={`${testID}-search`} /></SearchBox>
    </Toolbar>
  );

  return (
    <CommandWindow registry={registry ?? ownRegistry} isActive={isActive}>
      <FilesCommands
        canGoBack={history.at > 0}
        canGoForward={history.at < history.stack.length - 1}
        hasEnclosingFolder={parent != null}
        hasSelection={shownSelected.length > 0}
        onNewFolder={newFolder}
        onOpen={() => open(state.current.selected)}
        onStep={step}
        onEnclosingFolder={enclosing}
        onPlace={(p) => go(SIDEBAR_PLACES[p])}
      />
      <WindowFrame title={title} isActive={isActive} isAppWindow={isAppWindow} width={width} height={height} toolbar={toolbar} layout={layout} chromePreview={chromePreview} controls={controls} menuBar={menuBar} testID={testID}>
        <Body role="none">
          <SidePane role="none" $layout={layout} $padded={isSidebarFadeOff}>
            <CommandScope name="sidebar" isFocusScope className="grow">
              <Sidebar
                label={strings.places}
                sections={SECTIONS}
                selected={place}
                onSelect={(id) => { const to = SIDEBAR_PLACES[id as Place]; if (to != null) { go(to); } }}
                scrollFade={!isSidebarFadeOff}
                testID={`${testID}-sidebar`}
              />
            </CommandScope>
          </SidePane>
          <WindowContent testID={`${testID}-content`}>
            <TablePane role="none">
              <CommandScope name="table" isFocusScope className="grow">
                <FilesTableCommands hasRows={rows.length > 0} onSelectAll={() => setSelected(rows.map(rowKey))} />
                <CommandContextMenu label={title} items={FILES_CONTEXT_MENU} shouldFill testID={`${testID}-context`}>
                  <Table
                    contentKey={`${folder}:${history.at}`}
                    label={title}
                    rows={rows}
                    rowKey={rowKey}
                    columns={columns}
                    selected={shownSelected}
                    onSelectionChange={setSelected}
                    sort={sort}
                    onSort={setSort}
                    onOpen={(k) => open(k)}
                    reveal={reveal}
                    emptyText={search ? strings.noMatches : strings.emptyFolder}
                    testID={`${testID}-table`}
                  />
                </CommandContextMenu>
              </CommandScope>
            </TablePane>
            {shouldShowPath ? (
              <Bar role="toolbar" aria-label={strings.pathBar} testID={`${testID}-path`}>
                {path.map((p, i) => (
                  <CrumbGroup key={p.id} role="none">
                    {i > 0 ? <Chevron role="none"><Icon icon={chevronRight} size={12} /></Chevron> : undefined}
                    <Crumb
                      role="button"
                      aria-label={p.name}
                      testID={`${testID}-path-${p.id}`}
                      focusable={false}
                      onPress={(e) => { if (e.count >= 2) go(p.id); }}
                    >
                      <Icon icon={i === 0 ? hardDrive : folderIcon} size={14} />
                      <CrumbText style={SMALL_TEXT}>{p.name}</CrumbText>
                    </Crumb>
                  </CrumbGroup>
                ))}
              </Bar>
            ) : undefined}
            {shouldShowStatus ? (
              <Bar role="status" testID={`${testID}-status`}>
                <StatusText style={SMALL_TEXT}>{`${formatCount(total, shownSelected.length)}, ${FREE[volume] ?? FREE_DEFAULT} ${strings.available}`}</StatusText>
              </Bar>
            ) : undefined}
          </WindowContent>
        </Body>
      </WindowFrame>
    </CommandWindow>
  );
};
