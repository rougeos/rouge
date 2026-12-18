// List and table: the components, their states, a 10,000-row table, and the choices put to the
// owner (the selection's look, where the focus ring goes).
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { fileText, folder, image, music, video } from "@rouge-kit/icons";
import { useMemo, useState } from "react";
import { Table, type TableColumn, type TableProps, type TableSort } from "./table.tsx";
import { List, type ListItem } from "./list.tsx";
import { Preview } from "./preview.tsx";
import { WindowContent } from "./windowContent.tsx";
import { WindowFrame } from "./windowFrame.tsx";
import { Toolbar, ToolbarTitle } from "./toolbar.tsx";

const Note = tiwi.text`text-xs text-tertiary whitespace-normal`;
const Caption = tiwi.text`text-xs text-secondary`;
const Pane = tiwi.view`flex flex-col bg-surface-1 rounded-lg corner-continuous border-hairline border-line-1 overflow-hidden`;

export interface File { id: string; name: string; kind: string; size: number; modified: string; stamp: number; locked?: boolean }

const NAMES = ["Annual Report", "Budget", "Brochure", "Contract", "Draft", "Floor Plan", "Invoice", "Letter", "Minutes", "Notes", "Photo", "Poster", "Proposal", "Recording", "Schedule", "Summary"];
const KINDS = ["Document", "Spreadsheet", "Image", "Audio", "Folder"];
const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

export function files(n: number): File[] {
  return Array.from({ length: n }, (_, i) => ({
    id: `f${i}`,
    name: `${NAMES[i % NAMES.length]} ${Math.floor(i / NAMES.length) + 1}`,
    kind: KINDS[(i * 7) % KINDS.length]!,
    size: ((i * 7919) % 98000) + 12,
    modified: `${MONTHS[(i * 5) % 12]} ${(i * 3) % 28 + 1}, 2026`,
    stamp: ((i * 5) % 12) * 100 + (i * 3) % 28 + 1,
  }));
}

const fmtSize = (kb: number) => (kb >= 1000 ? `${(kb / 1000).toFixed(1)} MB` : `${kb} KB`);
export const COLUMNS: TableColumn<File>[] = [
  { id: "name", title: "Name", value: (f) => f.name, isSortable: true },
  { id: "modified", title: "Date Modified", value: (f) => f.modified, width: 130, isSortable: true },
  { id: "size", title: "Size", value: (f) => fmtSize(f.size), width: 84, isNumeric: true, isSortable: true },
  { id: "kind", title: "Kind", value: (f) => f.kind, width: 110, isSortable: true },
];

function sortFiles(rows: File[], sort: TableSort | null): File[] {
  if (!sort) return rows;
  const key = (f: File) => (sort.column === "size" ? f.size : sort.column === "modified" ? f.stamp : (f as any)[sort.column] as string);
  const out = [...rows].sort((a, b) => {
    const x = key(a), y = key(b);
    return x < y ? -1 : x > y ? 1 : 0;
  });
  return sort.direction === "ascending" ? out : out.reverse();
}

/** A table that sorts its rows when a header asks. */
export function FilesTable(p: Omit<TableProps<File>, "rows" | "rowKey" | "columns" | "label"> & { count?: number; data?: File[]; label?: string; initialSort?: TableSort | null }) {
  const base = useMemo(() => p.data ?? files(p.count ?? 40), [p.data, p.count]);
  const [sort, setSort] = useState<TableSort | null>(p.initialSort === undefined ? { column: "name", direction: "ascending" } : p.initialSort);
  const rows = useMemo(() => sortFiles(base, sort), [base, sort]);
  return (
    <Table label={p.label ?? "Files"} rows={rows} rowKey={(f) => f.id} columns={COLUMNS} isDisabled={(f) => !!f.locked}
      sort={sort ?? undefined} onSort={setSort} {...p} />
  );
}

const SOME = files(14).map((f, i) => (i === 5 ? { ...f, name: "Locked Archive", locked: true } : f));

export const Tables = entry("Table", () => (
  <view className="flex flex-row gap-6">
    <view className="flex flex-col w-[560px] h-[380px]"><FilesTable isFramed data={SOME} defaultSelected={["f2", "f1", "f8"]} testID="table" /></view>
    <view className="flex flex-col gap-2 w-[300px]">
      <Note>Click selects a row; Shift-click selects from the anchor, Command-click (Control elsewhere) toggles a row; Up and Down move, with Shift they extend from the anchor, with Option they go to the ends; Command-A selects all; typing selects by name. Home, End and the Page keys scroll and leave the selection, as AppKit's. A click on a header sorts by it, again to reverse; the app sorts, the table shows the chevron. Locked Archive is disabled. Numbers align to the end with digits of equal width.</Note>
      <Note>Measured on macOS (NSTableView, inset style, and Finder's list view): rows 24 pt; the header 28 pt with 11 pt titles in line with the cells' text; a 1 pt separator 16 pt tall at each column's end; the selection inset 10 pt from the sides, adjacent selected rows merged into one shape; no lines between rows. Ours: rows 20, 24 or 28 pt by control size; header titles 12 pt in secondary ink; the selection fill-3 (fill-2 in an inactive window) with the 8 pt continuous corner; the chevron a 16 pt Lucide chevron at stroke 2.</Note>
    </view>
  </view>
), { group: "Components/List and Table", size: [920, 420] });

const LIST: ListItem[] = [
  { id: "inbox", title: "Annual Report", subtitle: "Edited Yesterday", icon: fileText, accessory: "2.4 MB" },
  { id: "photos", title: "Summer Photos", subtitle: "248 Items", icon: image, accessory: "1.1 GB" },
  { id: "music", title: "Recordings", subtitle: "12 Items", icon: music, accessory: "340 MB" },
  { id: "video", title: "Product Video", subtitle: "Shared With You", icon: video, accessory: "88 MB" },
  { id: "folder", title: "Archive", subtitle: "Locked", icon: folder, isDisabled: true },
  { id: "notes", title: "Meeting Notes With a Title Long Enough to Truncate", subtitle: "Edited Today", icon: fileText, accessory: "14 KB" },
];
const PLAIN: ListItem[] = LIST.map(({ subtitle: _s, ...i }) => i);
const PEOPLE: ListItem[] = [
  { id: "p1", title: "Maya Okafor", subtitle: "Looks good to me. Two small notes on the second page.", avatar: "MO", accessory: "4:39 PM" },
  { id: "p2", title: "Theo Lindqvist", subtitle: "The train is delayed again, so I'll be on the next one.", avatar: "TL", accessory: "4:28 PM", badge: 2, badgeLabel: "2 unread" },
  { id: "p3", title: "Priya Raman", subtitle: "Good luck today!", avatar: "PR", accessory: "Yesterday" },
  { id: "p4", title: "Lucia Ferreira", subtitle: "It's the one on the corner, across from the bakery.", avatar: "LF", accessory: "Monday", badge: 12, badgeLabel: "12 unread" },
  { id: "p5", title: "Jonah Becker", subtitle: "Talk soon.", avatar: "JB", accessory: "1/8/26" },
];

export const Lists = entry("List", () => (
  <view className="flex flex-row gap-6">
    <view className="flex flex-col gap-2">
      <Caption>One Line</Caption>
      <Pane className="w-[300px] h-[200px]"><List label="Files" items={PLAIN} defaultSelected={["photos"]} testID="list-plain" /></Pane>
    </view>
    <view className="flex flex-col gap-2">
      <Caption>With Subtitles, Multiple Selection</Caption>
      <Pane className="w-[300px] h-[280px]"><List label="Files" items={LIST} selectionMode="multiple" defaultSelected={["photos", "music"]} testID="list-two" /></Pane>
    </view>
    <view className="flex flex-col gap-2">
      <Caption>People, Accessory on the Title Line</Caption>
      <Pane className="w-[300px] h-[280px]"><List label="Conversations" items={PEOPLE} defaultSelected={["p2"]} accessoryPlacement="title" look="accent" testID="list-people" /></Pane>
    </view>
    <view className="flex flex-col gap-2 w-[240px]">
      <Note>A list box: an icon, a title, an optional subtitle and an accessory at the end in secondary ink with digits of equal width. The same selection and keys as the table. Ours: 24 pt rows (40 with subtitles, a 13 pt title over a 12 pt subtitle); the icon 16 pt in a 22 pt column, as the sidebar's. A person's row (ours): initials in a 32 pt disc, 52 pt rows, the accessory on the title's line, and a count in an accent capsule (16 pt, 11 pt semibold figures) at the end of the subtitle's line, announced with the name ("Theo Lindqvist, 2 unread").</Note>
    </view>
  </view>
), { group: "Components/List and Table", size: [1230, 340] });

const states: [string, Partial<TableProps<File>>, boolean][] = [
  ["Not Focused", {}, false],
  ["Keyboard Focus", { forceState: ["focus"] }, false],
  ["Inactive Window", {}, true],
];

export const TableStates = entry("Table: states", () => (
  <Preview>
    <view className="flex flex-col gap-4">
      <view className="flex flex-row gap-4">
        {states.map(([name, p, inactive]) => (
          <view key={name} className="flex flex-col gap-2">
            <Caption>{name}</Caption>
            <view inactive={inactive}>
              <view className="flex flex-col w-[480px] h-[220px]"><FilesTable isFramed data={SOME} defaultSelected={["f2", "f1", "f8"]} {...p} testID={`ts-${name}`} /></view>
            </view>
          </view>
        ))}
      </view>
      <view className="flex flex-row gap-4">
        <view className="flex flex-col gap-2">
          <Caption>Empty</Caption>
          <view className="flex flex-col w-[480px] h-[160px]"><FilesTable isFramed data={[]} testID="ts-empty" /></view>
        </view>
        <view className="flex flex-col gap-2">
          <Caption>Unsorted, Small</Caption>
          <view className="flex flex-col w-[480px] h-[160px]"><FilesTable isFramed data={SOME} initialSort={null} size="small" defaultSelected={["f1"]} testID="ts-small" /></view>
        </view>
        <view className="flex flex-col gap-2">
          <Caption>Sorted by Size, Descending, Large</Caption>
          <view className="flex flex-col w-[480px] h-[160px]"><FilesTable isFramed data={SOME} initialSort={{ column: "size", direction: "descending" }} size="large" testID="ts-large" /></view>
        </view>
      </view>
    </view>
  </Preview>
), { group: "Components/List and Table", size: [1520, 500] });

export const TableLong = entry("Table: 10,000 rows", () => (
  <view className="flex flex-col w-[620px] h-[420px]"><FilesTable isFramed count={10000} defaultSelected={["f3"]} testID="table-long" /></view>
), { group: "Components/List and Table", size: [660, 460] });

// Resizable columns (T191): the widths are this entry's state, shown under the table, so the app
// is seen to own them; the table keeps none.
const RESIZE_START = { name: 200, modified: 150, size: 84 };
type ResizeWidths = typeof RESIZE_START;
const resizableColumns = (w: ResizeWidths): TableColumn<File>[] => [
  { ...COLUMNS[0]!, width: w.name, isResizable: true },
  { ...COLUMNS[1]!, width: w.modified, isResizable: true },
  { ...COLUMNS[2]!, width: w.size, isResizable: true, maxWidth: 160 },
  COLUMNS[3]!,
];
const Readout = tiwi.text`text-xs text-secondary tabular-nums`;

function ResizableTable() {
  const [widths, setWidths] = useState<ResizeWidths>(RESIZE_START);
  const [sort, setSort] = useState<TableSort | null>({ column: "name", direction: "ascending" });
  const data = useMemo(() => files(10000), []);
  const rows = useMemo(() => sortFiles(data, sort), [data, sort]);
  return (
    <view className="flex flex-col gap-3">
      <view className="flex flex-col w-[680px] h-[360px]">
        <Table label="Files" rows={rows} rowKey={(f) => f.id} columns={resizableColumns(widths)} sort={sort ?? undefined} onSort={setSort} isFramed
          onColumnResize={(column, width) => setWidths((w) => ({ ...w, [column]: width }))} testID="table-resize" />
      </view>
      <Readout testID="table-resize-widths">{`Name ${widths.name} pt, Date Modified ${widths.modified} pt, Size ${widths.size} pt (at most 160), Kind takes the rest`}</Readout>
      <Note className="w-[680px]">Drag the separator at a column's end (a 7 pt zone around it, the column-resize cursor over it and through the drag): the column follows the pointer, the columns after it move, the ones before keep their widths. The widths above are this entry's state: the table reports every change and draws what it is given, so it keeps nothing. A column stops at its title and sort mark, Size at 160, and Name where Kind would go below its own minimum: the table does not scroll sideways. 10,000 rows: the rows follow the header in the same frame without being rendered again.</Note>
    </view>
  );
}

export const TableResizable = entry("Table: resizable columns", () => <ResizableTable />, { group: "Components/List and Table", size: [720, 580] });

export const TableLooks = entry("Table: selection look (compare)", () => (
  <Preview>
    <view className="flex flex-col gap-3">
      <Note className="w-[820px]">For the owner to choose, as for the sidebar. Fill (the default): fill-3 with primary ink whether the table has the focus or not. Accent (macOS): the accent while the table has the focus, under the ink of higher contrast on it (accent-ink: near-black on this yellow, where white would be 1.9:1), fill-3 when it does not. Tint (T127): a soft tint of the accent under the usual ink, focused or not. Shown with the table focused by the keyboard, then accent unfocused.</Note>
      <view className="flex flex-row flex-wrap gap-4" style={{ w: 1480 }}>
        {(["fill", "accent", "tint"] as const).map((look) => (
          <view key={look} className="flex flex-col gap-2">
            <Caption>{{ fill: "Fill, Focused", accent: "Accent, Focused", tint: "Tint, Focused" }[look]}</Caption>
            <view className="flex flex-col w-[480px] h-[240px]"><FilesTable isFramed data={SOME} look={look} forceState={["focus"]} defaultSelected={["f2", "f1", "f8"]} testID={`tl-${look}`} /></view>
          </view>
        ))}
        <view className="flex flex-col gap-2">
          <Caption>Accent, Not Focused</Caption>
          <view className="flex flex-col w-[480px] h-[240px]"><FilesTable isFramed data={SOME} look="accent" defaultSelected={["f2", "f1", "f8"]} testID="tl-accent-rest" /></view>
        </view>
      </view>
    </view>
  </Preview>
), { group: "Components/List and Table", size: [1520, 720] });

// The focus ring and the selection's look (T164; this was the compare entry "where the focus ring
// goes", never put to the owner: the owner's rule answers it for the accent).
const RING_CASES = [
  { look: "fill", sel: true, caption: "Gray: the Ring on the Keyboard's Row" },
  { look: "accent", sel: true, caption: "Accent: No Ring, the Accent Shows the Focus" },
  { look: "accent", sel: false, caption: "Accent, Nothing Selected: the Ring Around the List" },
] as const;

export const FocusRingPlacements = entry("Lists: the focus ring and the selection", () => (
  <Preview>
    <view className="flex flex-col gap-3">
      <Note className="w-[800px]">The owner, 2026-12-18: "For item lists that have a very clear keyboard focus state already (the item selection becomes accent when focused) we don't need the list to have an outline on keyboard focus." Shown focused from the keyboard. Gray (and Tint) look the same with and without the focus, so the ring stays on the keyboard's row: it is the only sign. Accent turns the selection to the accent while the list has the focus, so no ring is drawn on it (a cursor moved off the selection still gets one). With nothing selected no row shows the focus, so the list keeps a ring around itself: today the renderer's default one (3 pt, the system's blue), not our focus ring (an open question for the owner). To try: Tab into a list in the Messages prototype (Accent), then into the Files table (Gray).</Note>
      {RING_CASES.map((c) => (
        <view key={`${c.look}-${c.sel}`} className="flex flex-row gap-4">
          <view className="flex flex-col gap-2">
            <Caption>{`${c.caption}: Table`}</Caption>
            <view className="flex flex-col w-[480px] h-[160px]"><FilesTable isFramed data={SOME} look={c.look} forceState={["focus"]} defaultSelected={c.sel ? ["f1", "f2"] : []} testID={`fr-t-${c.look}${c.sel ? "" : "-none"}`} /></view>
          </view>
          <view className="flex flex-col gap-2">
            <Caption>{`${c.caption}: List`}</Caption>
            <Pane className="w-[300px] h-[160px]"><List label="Files" items={PLAIN} look={c.look} className="py-1" forceState={["focus"]} defaultSelected={c.sel ? ["photos"] : []} testID={`fr-l-${c.look}${c.sel ? "" : "-none"}`} /></Pane>
          </view>
        </view>
      ))}
    </view>
  </Preview>
), { group: "Components/List and Table", size: [860, 760] });

// A table's edges (T126): filling its area, the header from the area's top edge to edge, the
// area's rounded clip its corners (a window's content card); and framed, set in a page with its
// own edge. A press on a corner header fills the corner (kit-canvas state "#te-card-h-name" press).
export const TableEdges = entry("Table: edges", () => (
  <view className="flex flex-row gap-12">
    <view className="flex flex-col gap-2">
      <Caption>Filling its area: a window's content card</Caption>
      <WindowFrame title="Documents" width={720} height={300} layout="unified" toolbar={<Toolbar label="Documents"><ToolbarTitle title="Documents" /></Toolbar>}>
        <view className="flex flex-row w-full h-full">
          <view className="w-[100px] shrink-0" />
          <WindowContent><FilesTable data={SOME} defaultSelected={["f2"]} testID="te-card" /></WindowContent>
        </view>
      </WindowFrame>
    </view>
    <view className="flex flex-col gap-2 w-[560px]">
      <Caption>Framed: set in a page</Caption>
      <view className="flex flex-col gap-3 p-5 bg-surface-1 rounded-lg corner-continuous">
        <text className="text-xs text-secondary whitespace-normal">A table among other content keeps its own edge (framed): the surface in a hairline, its 10 pt corners clipping the header's press.</text>
        <view className="flex flex-col h-[200px]"><FilesTable data={SOME} isFramed defaultSelected={["f1"]} testID="te-framed" /></view>
      </view>
      <Note>No outer margin: the header runs edge to edge, its first and last cells holding the 10 pt that keep the titles in line with the cells' text, so a press on a corner header fills the corner up to the area's rounded edge. The rows keep the selection's 10 pt inset (AppKit's inset table, measured).</Note>
    </view>
  </view>
), { group: "Components/List and Table", size: "content", padding: 24, background: "sunken" });
