// Sidebar: a typical source list, its states, and the choices put to the owner (the selection
// look and where the chevron shows).
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { t } from "@rouge-kit/intl";
import {
  archive, clock, cloud, download, eject, ellipsis, fileText, folder, folderX, hardDrive, house, inbox, minusCircle, plus, send, star, trash,
} from "@rouge-kit/icons";
import { Sidebar, SidebarBadgeFormContext, type SidebarAction, type SidebarBadgeForm, type SidebarItem, type SidebarProps, type SidebarSection } from "./sidebar.tsx";
import { Preview } from "./preview.tsx";
import { SplitView } from "./splitView.tsx";
import { Row } from "./row.tsx";
import { ContextMenu } from "./contextMenu.tsx";
import type { MenuEntry } from "./menu-entry.ts";
import { Table, type TableColumn } from "./table.tsx";
import { WindowContent } from "./windowContent.tsx";
import { WindowFrame } from "./windowFrame.tsx";
import { Toolbar, ToolbarTitle } from "./toolbar.tsx";


//
// Constants.
//

export const SECTIONS: SidebarSection[] = [
  { id: "fav", title: "Favorites", items: [
    { id: "home", label: "Home", icon: house },
    { id: "recents", label: "Recents", icon: clock },
    { id: "documents", label: "Documents", icon: fileText, children: [
      { id: "reports", label: "Quarterly Reports and Budget Reviews", icon: folder, children: [
        { id: "q3", label: "Third Quarter", icon: folder },
        { id: "q4", label: "Fourth Quarter", icon: folder },
      ] },
      { id: "letters", label: "Letters", icon: folder },
    ] },
    { id: "downloads", label: "Downloads", icon: download, badge: 3 },
  ] },
  { id: "mail", title: "Mailboxes", items: [
    { id: "inbox", label: "Inbox", icon: inbox, badge: 128 },
    { id: "starred", label: "Starred", icon: star },
    { id: "sent", label: "Sent", icon: send },
    { id: "archive", label: "Archive", icon: archive, isDisabled: true },
    { id: "trash", label: "Trash", icon: trash },
  ] },
  { id: "places", title: "Locations", items: [
    { id: "disk", label: "Macintosh HD", icon: hardDrive },
    { id: "cloud", label: "Cloud Drive", icon: cloud },
  ] },
];

const ACTIONS: SidebarAction[] = [{ id: "more", label: "More", icon: ellipsis }];

// One action for every disk, named for each (the button's accessible name; only its icon shows).
// Two disks under one name are told apart by their badges, and `badgeLabel` says them aloud.
const DISKS: SidebarSection[] = [{ id: "disks", title: "Disks", items: [
  { id: "ssd", label: "Atlas 7", icon: hardDrive, badge: "Disk 1", badgeLabel: t`Disk 1` },
  { id: "usb", label: "Atlas 7", icon: hardDrive, badge: "Disk 2", badgeLabel: t`Disk 2` },
] }];
const EJECT: SidebarAction[] = [{ id: "eject", label: (item: SidebarItem) => t`Eject ${item.label}, ${item.badgeLabel}`, icon: eject }];

const states: [string, Partial<SidebarProps>, boolean][] = [
  ["Selected", {}, false],
  ["Keyboard Focus", { forceState: ["focus"] }, false],
  ["Inactive Window", {}, true],
  ["Actions Always Shown", { actionsShown: "always", actions: [{ id: "add", label: "Add", icon: plus }, ...ACTIONS] }, false],
];

// Favorites with a disk that is away: it opens nothing and keeps its menu.
const FAVORITES: SidebarSection[] = [{ id: "favorites", title: "Favorites", items: [
  { id: "home", label: "Home", icon: house },
  { id: "documents", label: "Documents", icon: fileText },
  { id: "downloads", label: "Downloads", icon: download },
  { id: "backup", label: "Backup", icon: hardDrive, isOpenable: false, badge: "Away", badgeLabel: t`Not connected` },
] }];
const rowEntries = (rows: readonly string[]): MenuEntry[] => (rows.length === 0 ? [] : [{ value: "remove", label: t`Remove from Favorites` }]);

// A long sidebar: 2,000 rows scroll with no JavaScript work, the scroll bar on.
const LONG: SidebarSection[] = Array.from({ length: 20 }, (_, s) => ({
  id: `s${s}`, title: `Project ${s + 1}`,
  items: Array.from({ length: 100 }, (_, i) => ({ id: `s${s}-${i}`, label: `Notebook ${s + 1}.${i + 1}`, icon: fileText, badge: i % 9 === 0 ? i : undefined })),
}));

const MOVABLE: readonly SidebarItem[] = [
  { id: "documents", label: "Documents", icon: fileText, isMovable: true, children: [
    { id: "invoices", label: "Invoices", icon: folder },
    { id: "letters", label: "Letters", icon: folder },
  ] },
  { id: "downloads", label: "Downloads", icon: download, isMovable: true },
  { id: "projects", label: "Projects", icon: folder, isMovable: true },
  { id: "backup", label: "Backup", icon: hardDrive, badge: "Away", badgeLabel: t`Not connected`, isMovable: true, isOpenable: false },
];
const FIXED: SidebarSection = { id: "locations", title: "Locations", items: [
  { id: "disk", label: "Rouge", icon: hardDrive },
  { id: "network", label: "Network", icon: cloud },
] };

const moved = (items: readonly SidebarItem[], id: string, before: string | null) => {
  const rest = items.filter(one => one.id !== id);
  const at = before === null ? rest.length : rest.findIndex(one => one.id === before);

  return [...rest.slice(0, at), ...items.filter(one => one.id === id), ...rest.slice(at)];
};

interface Listed {
  readonly id: string;
  readonly name: string;
  readonly modified: string;
}

const LISTED: readonly Listed[] = [
  { id: "documents", name: "Documents", modified: "Today at 09:14" },
  { id: "downloads", name: "Downloads", modified: "Yesterday at 18:02" },
  { id: "projects", name: "Projects", modified: "21 December 2026" },
  { id: "notes", name: "Notes.txt", modified: "18 December 2026" },
];
const LISTED_COLUMNS: readonly TableColumn<Listed>[] = [
  // The icons as Files' own list has them.
  { id: "name", title: "Name", value: one => one.name, isIconFilled: true, icon: one => one.name.endsWith(".txt") ? fileText : folder,
    iconTone: one => one.name.endsWith(".txt") ? "secondary" : "accent" },
  // A width of its own: a share of the window's lands its name on half a point (table-heading).
  { id: "modified", title: "Date Modified", value: one => one.modified, width: 200 },
];
const listedKey = (one: Listed) => one.id;

// A favorite whose folder is away, as Files draws it (T1972): a word at the row's end and the action
// that removes it (T1974).
const REMOVE: SidebarAction[] = [{ id: "remove", label: "Remove", icon: minusCircle }];
const BADGE_WORDS = [
  { language: "English", title: "Favorites", home: "Home", long: "Quarterly Reports and Budgets", photos: "Photos from the Old Drive", downloads: "Downloads", away: "Unavailable" },
  { language: "German", title: "Favoriten", home: "Persönlicher Ordner", long: "Quartalsberichte und Budgets", photos: "Fotos vom alten Laufwerk", downloads: "Downloads", away: "Nicht verfügbar" },
  { language: "Korean", title: "즐겨찾기", home: "홈", long: "분기별 보고서 및 예산 검토 자료", photos: "예전 드라이브의 사진 모음", downloads: "다운로드", away: "사용할 수 없음" },
] as const;
const BADGE_WIDTHS = [160, 200, 240] as const;
const BADGE_FORMS: [SidebarBadgeForm, string][] = [
  ["a", "A: the name keeps up to 80 pt, the word fades first"],
  ["b", "B: a word that does not fit whole is left out"],
  ["c", "C: name and word share the room"],
];

function awaySections(words: (typeof BADGE_WORDS)[number]): SidebarSection[] {
  return [{ id: "fav", title: words.title, items: [
    { id: "home", label: words.home, icon: house, actions: [] },
    { id: "vault", label: "Vault", icon: folderX, badge: words.away },
    { id: "long", label: words.long, icon: folderX, badge: words.away },
    { id: "photos", label: words.photos, icon: folder, badge: words.away, actions: [] },
    { id: "downloads", label: words.downloads, icon: download, badge: 12 },
    // As Files draws it once removal is in the row's menu: no button, and nothing to open.
    { id: "gone", label: "Vault", icon: folderX, badge: words.away, actions: [], isDisabled: true },
  ] }];
}

// Two volumes of one drive, and two disks under one name: the whole word where it fits, else the
// shorter one, else none (T2631).
const SHORT_WIDTHS = [296, 320] as const;
const EJECT_VOLUME: SidebarAction[] = [{ id: "eject", label: (item: SidebarItem) => t`Eject ${item.label}`, icon: eject }];
const VOLUMES: SidebarSection[] = [{ id: "volumes", title: "Disks", items: [
  { id: "studio", label: "Studio", icon: hardDrive, badge: "QEMU HARDDISK · Safe to unplug", shortBadge: "Safe to unplug" },
  { id: "archive", label: "Archive", icon: hardDrive, badge: "QEMU HARDDISK · Safe to unplug", shortBadge: "Safe to unplug" },
  { id: "first", label: "Untitled", icon: hardDrive, badge: "SanDisk Ultra USB 3.0 · Disk 1", shortBadge: "Disk 1" },
  { id: "second", label: "Untitled", icon: hardDrive, badge: "SanDisk Ultra USB 3.0 · Disk 2", shortBadge: "Disk 2" },
  { id: "photos", label: "Fotos", icon: hardDrive, badge: "Kann jetzt sicher entfernt werden, alle Dateien sind geschrieben", shortBadge: "Sicher entfernbar" },
  { id: "long", label: "Quarterly Reports and Budgets", icon: hardDrive, badge: "QEMU HARDDISK · Safe to unplug", shortBadge: "Safe to unplug" },
  { id: "none", label: "Scratch", icon: hardDrive, badge: "QEMU HARDDISK · Safe to unplug", shortBadge: "Safe to unplug", actions: [] },
] }];

//
// Style.
//

const Sheet = tiwi.view`
  flex
  flex-col
  gap-6
  p-6
`;

const Widths = tiwi(Row)`
  gap-4
`;

const Split = tiwi(Row)`
  h-full
`;

const SidePane = tiwi.view`
  flex
  flex-col
  h-full
`;

const AwayPane = tiwi.view`
  flex
  flex-col
  h-[220px]
  border-hairline
  border-line-1
`;

const ShortPane = tiwi(AwayPane)`
  h-[228px]
`;

const Note = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

// A sidebar sits on the window's sidebar material; here, the surface it is drawn on.
const Pane = tiwi.view`
  flex
  flex-col
  w-[220px]
  bg-surface-1
  rounded-lg
  corner-continuous
  border-hairline
  border-line-1
  overflow-hidden
`;

const TallPane = tiwi(Pane)`
  h-[560px]
`;

const StatePane = tiwi(Pane)`
  h-[400px]
`;

const ComparePane = tiwi(Pane)`
  h-[300px]
`;

const DiskPane = tiwi(Pane)`
  h-[120px]
`;

const MenuPane = tiwi(Pane)`
  h-[220px]
`;

const LongPane = tiwi(Pane)`
  h-[420px]
`;

const CompareNote = tiwi(Note)`
  w-[700px]
`;

const Overview = tiwi.view`
  flex
  flex-row
  gap-6
`;

const Notes = tiwi.view`
  flex
  flex-col
  gap-2
  w-[360px]
`;

const Panes = tiwi.view`
  flex
  flex-row
  gap-4
`;

const Labeled = tiwi.view`
  flex
  flex-col
  gap-2
`;

const Stack = tiwi.view`
  flex
  flex-col
  gap-3
`;

const ReorderBody = tiwi.view`
  flex
  flex-row
  w-full
  h-full
  min-h-0
`;

const ReorderSide = tiwi.view`
  flex
  flex-col
  w-[200px]
  shrink-0
  h-full
`;

//
// Component.
//

const Reorderable: FC = () => {
  const [items, setItems] = useState(MOVABLE);
  const entries = (rows: readonly string[]): MenuEntry[] => {
    const at = items.findIndex(one => one.id === rows[0]);

    return at < 0 ? [] : [
      { value: "remove", label: t`Remove from Favorites` },
      { separator: true },
      { value: "up", label: t`Move Up`, isDisabled: at === 0 },
      { value: "down", label: t`Move Down`, isDisabled: at === items.length - 1 },
    ];
  };
  const act = (value: string, rows: readonly string[]) => {
    if (value === "remove") {
      setItems(all => all.filter(one => one.id !== rows[0]));
      return;
    }
    const at = items.findIndex(one => one.id === rows[0]);
    const before = value === "up" ? items[at - 1]?.id : items[at + 2]?.id;
    setItems(all => moved(all, rows[0]!, before ?? null));
  };

  return (
    <WindowFrame title="Home" width={760} height={480} layout="unified" toolbar={<Toolbar label="Home"><ToolbarTitle title="Home" /></Toolbar>}>
      <ReorderBody>
        <ReorderSide>
          <ContextMenu label="Favorite" entries={entries} onAction={act} shouldFill testID="sb-reorder-menu">
            <Sidebar label="Places" testID="sb-reorder" defaultSelected="home" defaultExpanded={["documents"]}
              sections={[{ id: "favorites", title: "Favorites", items: [{ id: "home", label: "Home", icon: house }, ...items] }, FIXED]}
              onReorder={(id, before) => setItems(all => moved(all, id, before))} />
          </ContextMenu>
        </ReorderSide>
        <WindowContent>
          <Table columns={LISTED_COLUMNS} rows={LISTED} rowKey={listedKey} label="Home" />
        </WindowContent>
      </ReorderBody>
    </WindowFrame>
  );
};

//
// Entries.
//

export const Sidebars = entry("Sidebar", () => (
  <Overview>
    <TallPane><Sidebar label="Sidebar" sections={SECTIONS} defaultSelected="inbox" defaultExpanded={["documents"]} actions={ACTIONS} /></TallPane>
    <Notes>
      <Note>Click a row to select it; Up and Down move, Home and End go to the ends, typing selects by label; Right expands a row or enters it, Left collapses it or goes to its parent. A row that expands shows a chevron button after its label while the pointer is over it or while it is the keyboard's row; it expands and collapses without selecting. The More button shows on the selected row only (never on hover); the badge is a count in secondary ink. Archive is disabled: it cannot be selected and the keys pass over it.</Note>
      <DiskPane><Sidebar label="Disks" sections={DISKS} actions={EJECT} actionsShown="always" /></DiskPane>
      <Note>Measured on macOS (AppKit's source list and Finder): rows 24, 32 or 40 pt by sidebar size; 13 pt more indent per level; the selection inset 10 pt from both sides and as tall as the row; the selection gray while the list is not focused (white 17% in dark, black 8% in light), fainter in an inactive window. Ours: the 28 pt row with a 22 pt icon column, 3 pt inside the selection and the 13 pt label, as the reference app's; the selection fill-3 with primary ink (fill-2 in an inactive window); rows at rest in primary ink, secondary in an inactive window; the 8 pt continuous corner; headers 13 pt semibold in secondary ink at the bottom of a full row; the icons start where the headers' text does (16 pt in), with no column kept for disclosure (the owner); the focus ring (keyboard only) on the selected row, inside its shape, never around the list (the owner).</Note>
    </Notes>
  </Overview>
), { group: "Components/Sidebar", size: [640, 600] });

export const SidebarStates = entry("Sidebar: states", () => (
  <Preview>
    <Panes>
      {states.map(([name, p, inactive]) => (
        <Labeled key={name}>
          <Caption>{name}</Caption>
          <view inactive={inactive}>
            <StatePane><Sidebar label={name} sections={SECTIONS} defaultSelected="inbox" defaultExpanded={["documents"]} actions={p.actions ?? ACTIONS} actionsShown={p.actionsShown} forceState={p.forceState} testID={`sb-${name}`} /></StatePane>
          </view>
        </Labeled>
      ))}
    </Panes>
  </Preview>
), { group: "Components/Sidebar", size: [960, 500] });

// No row matches what is shown (T2560): the ring is on the first row, never around the sidebar, where
// it read as the focused divider beside it. Tab goes on to that divider.
export const SidebarBesideDivider = entry("Sidebar: focus beside a divider", () => (
  <Preview>
    <Panes>
      {(["fill", "accent"] as const).map(look => (
        <Labeled key={look}>
          <Caption>{look === "fill" ? "Fill (Tab: the divider)" : "Accent"}</Caption>
          <StatePane>
            <SplitView testID={`split-${look}`} panes={[
              { id: "places", label: "Places", width: 180, minWidth: 140, isSidebar: true, content: <Sidebar label="Places" sections={FAVORITES} selected="elsewhere" look={look} forceState={["focus"]} testID={`sb-beside-${look}`} /> },
              { id: "files", label: "Files", minWidth: 140, content: <Note>No row of the sidebar is this folder.</Note> },
            ]} />
          </StatePane>
        </Labeled>
      ))}
    </Panes>
  </Preview>
), { group: "Components/Sidebar", size: [760, 500] });

export const SidebarLooks = entry("Sidebar: selection look (compare)", () => (
  <Preview>
    <Stack>
      <CompareNote>For the owner to choose. Fill (the default, the reference app's): the selection is fill-3 with primary ink whether the list has the focus or not; the focus ring says where the keys go. Accent (macOS): the accent while the list has the focus, under the ink of higher contrast on it (accent-ink: near-black on this yellow), fill-3 when it does not. Both draw fill-2 in an inactive window. Tint (T127): a soft tint of the accent under primary ink, focused or not. Shown with the list focused by the keyboard.</CompareNote>
      <Panes>
        {(["fill", "accent", "tint"] as const).map((look) => (
          <Labeled key={look}>
            <Caption>{{ fill: "Fill, Focused", accent: "Accent, Focused", tint: "Tint, Focused" }[look]}</Caption>
            <ComparePane><Sidebar label={look} sections={SECTIONS} defaultSelected="inbox" defaultExpanded={["documents"]} actions={ACTIONS} look={look} forceState={["focus"]} testID={`sb-${look}`} /></ComparePane>
          </Labeled>
        ))}
        <Labeled>
          <Caption>Accent, Not Focused</Caption>
          <ComparePane><Sidebar label="accent rest" sections={SECTIONS} defaultSelected="inbox" defaultExpanded={["documents"]} actions={ACTIONS} look="accent" testID="sb-accent-rest" /></ComparePane>
        </Labeled>
      </Panes>
    </Stack>
  </Preview>
), { group: "Components/Sidebar", size: [1220, 470] });

export const SidebarChevrons = entry("Sidebar: where the chevron shows (compare)", () => (
  <Preview>
    <Stack>
      <CompareNote>For the owner to choose. A row that expands shows its chevron button only while the pointer is over it or while it is the keyboard's row (the owner's hover exception), pointing to the end when collapsed and down when expanded. At the end (the default): after the label, before the count and the actions so their columns line up on every row (at the row's end when it has neither), in a 22 pt button as the actions'; it keeps its place while hidden, so nothing moves when it shows (a long label truncates before it). In the icon's place: the chevron takes the icon's column while shown, and the icon comes back when the pointer leaves. Shown at rest, then with every chevron shown (as with the pointer over each row).</CompareNote>
      <Panes>
        {(["end", "icon"] as const).map((at) => [false, true].map((shown) => (
          <Labeled key={`${at}-${shown}`}>
            <Caption>{`${at === "end" ? "At the End" : "In the Icon's Place"}, ${shown ? "Shown" : "At Rest"}`}</Caption>
            <ComparePane><Sidebar label={at} sections={SECTIONS} defaultSelected="inbox" actions={ACTIONS} defaultExpanded={["documents"]} chevron={at} shouldRevealChevrons={shown} testID={`sb-chev-${at}-${shown ? "shown" : "rest"}`} /></ComparePane>
          </Labeled>
        )))}
      </Panes>
    </Stack>
  </Preview>
), { group: "Components/Sidebar", size: [960, 500] });

export const SidebarRowMenu = entry("Sidebar: the menu of a row", () => (
  <Preview>
    <MenuPane>
      <ContextMenu label="Favorite" entries={rowEntries} onAction={() => {}} defaultAt={[60, 160]} defaultRows={["backup"]} shouldFill testID="sb-menu">
        <Sidebar label="Favorites" sections={FAVORITES} defaultSelected="home" testID="sb-favorites" />
      </ContextMenu>
    </MenuPane>
  </Preview>
), { group: "Components/Sidebar", size: [360, 300] });

export const SidebarReorder = entry("Sidebar: rows in another order", () => (
  <Reorderable />
), { group: "Components/Sidebar", size: [820, 560] });

export const SidebarLong = entry("Sidebar: 2,000 rows", () => (
  <LongPane><Sidebar label="Projects" sections={LONG} defaultSelected="s0-3" testID="sb-long" /></LongPane>
), { group: "Components/Sidebar", size: [260, 460] });

export const SidebarLongBadge = entry("Sidebar: a long badge", () => (
  <Preview>
    <Sheet>
      {BADGE_FORMS.map(([form, title]) => (
        <SidebarBadgeFormContext.Provider key={form} value={form}>
          <Labeled>
            <Caption>{title}</Caption>
            <Widths>
              {BADGE_WORDS.flatMap(words => BADGE_WIDTHS.map(width => (
                <Labeled key={`${words.language}-${width}`}>
                  <Caption>{`${words.language}, ${width} pt`}</Caption>
                  <WindowFrame title="Vault" layout="unified" width={width + 64} height={242}>
                    <Split>
                      <SidePane style={{ w: width }}>
                        <Sidebar label={words.title} sections={awaySections(words)} selected="vault" actions={REMOVE} actionsShown="always" testID={`badge-${form}-${words.language}-${width}`} />
                      </SidePane>
                      <WindowContent />
                    </Split>
                  </WindowFrame>
                </Labeled>
              )))}
            </Widths>
          </Labeled>
        </SidebarBadgeFormContext.Provider>
      ))}
      {/* The selected row with a count beside its action. */}
      <Labeled>
        <Caption>A count on the selected row, 160 pt</Caption>
        <Widths>
          {BADGE_WORDS.map(words => (
            <WindowFrame key={words.language} title={words.downloads} layout="unified" width={224} height={242}>
              <Split>
                <SidePane style={{ w: 160 }}>
                  <Sidebar label={words.title} sections={awaySections(words)} selected="downloads" actions={REMOVE} actionsShown="always" testID={`badge-count-${words.language}`} />
                </SidePane>
                <WindowContent />
              </Split>
            </WindowFrame>
          ))}
        </Widths>
      </Labeled>
    </Sheet>
  </Preview>
), { group: "Components/Sidebar", size: [2960, 1560] });

// T2631's rows, beside the round's entry so that it shows what was posted and nothing else.
export const SidebarShortBadge = entry("Sidebar: a shorter badge", () => (
  <Preview>
    <Sheet>
      <Widths>
        {SHORT_WIDTHS.map(width => (
          <ShortPane key={width} style={{ w: width }}>
            <Sidebar label="Disks" sections={VOLUMES} selected="studio" actions={EJECT_VOLUME} actionsShown="always" testID={`badge-short-${width}`} />
          </ShortPane>
        ))}
      </Widths>
    </Sheet>
  </Preview>
), { group: "Components/Sidebar", size: [700, 280] });
