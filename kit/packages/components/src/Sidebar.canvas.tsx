// Sidebar: a typical source list, its states, and the choices put to the owner (the row height,
// the selection look and where the chevron shows).
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import {
  archive, clock, cloud, download, ellipsis, fileText, folder, hardDrive, house, inbox, plus, send, star, trash,
} from "@rouge-kit/icons";
import { Sidebar, type SidebarAction, type SidebarProps, type SidebarSection } from "./Sidebar.tsx";
import { Preview } from "./preview.tsx";

const Note = tiwi.text`text-xs text-tertiary whitespace-normal`;
const Caption = tiwi.text`text-xs text-secondary`;
// A sidebar sits on the window's sidebar material; here, the surface it is drawn on.
const Pane = tiwi.view`flex flex-col w-[220px] bg-surface-1 rounded-lg corner-continuous border-hairline border-line-1 overflow-hidden`;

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
    { id: "archive", label: "Archive", icon: archive, disabled: true },
    { id: "trash", label: "Trash", icon: trash },
  ] },
  { id: "places", title: "Locations", items: [
    { id: "disk", label: "Macintosh HD", icon: hardDrive },
    { id: "cloud", label: "Cloud Drive", icon: cloud },
  ] },
];

const ACTIONS: SidebarAction[] = [{ id: "more", label: "More", icon: ellipsis }];

const base: Omit<SidebarProps, "label"> = { sections: SECTIONS, defaultSelected: "inbox", defaultExpanded: ["documents"], actions: ACTIONS };

export const Sidebars = entry("Sidebar", () => (
  <view className="flex flex-row gap-6">
    <Pane className="h-[560px]"><Sidebar label="Sidebar" {...base} /></Pane>
    <view className="flex flex-col gap-2 w-[360px]">
      <Note>Click a row to select it; Up and Down move, Home and End go to the ends, typing selects by label; Right expands a row or enters it, Left collapses it or goes to its parent. A row that expands shows a chevron button after its label while the pointer is over it or while it is the keyboard's row; it expands and collapses without selecting. The More button shows on the selected row only (never on hover); the badge is a count in tertiary ink. Archive is disabled: it cannot be selected and the keys pass over it.</Note>
      <Note>Measured on macOS (AppKit's source list and Finder): rows 24, 32 or 40 pt by sidebar size; 13 pt more indent per level; the selection inset 10 pt from both sides and as tall as the row; the selection gray while the list is not focused (white 17% in dark, black 8% in light), fainter in an inactive window. Ours: the 28 pt row with a 22 pt icon column, 3 pt inside the selection and the 13 pt label, as the reference app's; the selection fill-3 with primary ink (fill-2 in an inactive window); rows at rest in secondary ink; the 8 pt continuous corner; headers 13 pt semibold in tertiary ink at the bottom of a full row; the icons start where the headers' text does (16 pt in), with no column kept for disclosure (the owner); the focus ring (keyboard only) on the selected row, inside its shape, never around the list (the owner).</Note>
    </view>
  </view>
), { group: "Components/Sidebar", size: [640, 600] });

const states: [string, Partial<SidebarProps>, boolean][] = [
  ["Selected", {}, false],
  ["Keyboard Focus", { forceState: ["focus"] }, false],
  ["Inactive Window", {}, true],
  ["Actions Always Shown", { actionsShown: "always", actions: [{ id: "add", label: "Add", icon: plus }, ...ACTIONS] }, false],
];

export const SidebarStates = entry("Sidebar: states", () => (
  <Preview>
    <view className="flex flex-row gap-4">
      {states.map(([name, p, inactive]) => (
        <view key={name} className="flex flex-col gap-2">
          <Caption>{name}</Caption>
          <view inactive={inactive}>
            <Pane className="h-[400px]"><Sidebar label={name} {...base} {...p} testID={`sb-${name}`} /></Pane>
          </view>
        </view>
      ))}
    </view>
  </Preview>
), { group: "Components/Sidebar", size: [960, 500] });

export const SidebarRowHeights = entry("Sidebar: row height (compare)", () => (
  <view className="flex flex-col gap-3">
    <Note className="w-[700px]">For the owner to choose; 28 is the default until then. 24 is AppKit's small sidebar, 32 its medium (the default, and Finder's); 28 is the reference app's. The label stays 13 pt at every height (AppKit uses 11, 13 and 15 pt); the icon stays 16 pt.</Note>
    <view className="flex flex-row gap-4">
      {([24, 28, 32] as const).map((h) => (
        <view key={h} className="flex flex-col gap-2">
          <Caption>{`${h} pt`}</Caption>
          <Pane className="h-[440px]"><Sidebar label={`${h} pt`} {...base} rowHeight={h} testID={`sb-${h}`} /></Pane>
        </view>
      ))}
    </view>
  </view>
), { group: "Components/Sidebar", size: [740, 600] });

export const SidebarLooks = entry("Sidebar: selection look (compare)", () => (
  <Preview>
    <view className="flex flex-col gap-3">
      <Note className="w-[700px]">For the owner to choose. Fill (the default, the reference app's): the selection is fill-3 with primary ink whether the list has the focus or not; the focus ring says where the keys go. Accent (macOS): the accent while the list has the focus, under the ink of higher contrast on it (accent-ink: near-black on this yellow), fill-3 when it does not. Both draw fill-2 in an inactive window. Tint (T127): a soft tint of the accent under primary ink, focused or not. Shown with the list focused by the keyboard.</Note>
      <view className="flex flex-row gap-4">
        {(["fill", "accent", "tint"] as const).map((look) => (
          <view key={look} className="flex flex-col gap-2">
            <Caption>{{ fill: "Fill, Focused", accent: "Accent, Focused", tint: "Tint, Focused" }[look]}</Caption>
            <Pane className="h-[300px]"><Sidebar label={look} {...base} look={look} forceState={["focus"]} testID={`sb-${look}`} /></Pane>
          </view>
        ))}
        <view className="flex flex-col gap-2">
          <Caption>Accent, Not Focused</Caption>
          <Pane className="h-[300px]"><Sidebar label="accent rest" {...base} look="accent" testID="sb-accent-rest" /></Pane>
        </view>
      </view>
    </view>
  </Preview>
), { group: "Components/Sidebar", size: [1220, 470] });

export const SidebarChevrons = entry("Sidebar: where the chevron shows (compare)", () => (
  <Preview>
    <view className="flex flex-col gap-3">
      <Note className="w-[700px]">For the owner to choose. A row that expands shows its chevron button only while the pointer is over it or while it is the keyboard's row (the owner's hover exception), pointing to the end when collapsed and down when expanded. At the end (the default): after the label, before the count and the actions so their columns line up on every row (at the row's end when it has neither), in a 22 pt button as the actions'; it keeps its place while hidden, so nothing moves when it shows (a long label truncates before it). In the icon's place: the chevron takes the icon's column while shown, and the icon comes back when the pointer leaves. Shown at rest, then with every chevron shown (as with the pointer over each row).</Note>
      <view className="flex flex-row gap-4">
        {(["end", "icon"] as const).map((at) => [false, true].map((shown) => (
          <view key={`${at}-${shown}`} className="flex flex-col gap-2">
            <Caption>{`${at === "end" ? "At the End" : "In the Icon's Place"}, ${shown ? "Shown" : "At Rest"}`}</Caption>
            <Pane className="h-[300px]"><Sidebar label={at} {...base} defaultExpanded={["documents"]} chevron={at} revealChevrons={shown} testID={`sb-chev-${at}-${shown ? "shown" : "rest"}`} /></Pane>
          </view>
        )))}
      </view>
    </view>
  </Preview>
), { group: "Components/Sidebar", size: [960, 500] });

// A long sidebar: 2,000 rows scroll with no JavaScript work, the scroll bar on.
const LONG: SidebarSection[] = Array.from({ length: 20 }, (_, s) => ({
  id: `s${s}`, title: `Project ${s + 1}`,
  items: Array.from({ length: 100 }, (_, i) => ({ id: `s${s}-${i}`, label: `Notebook ${s + 1}.${i + 1}`, icon: fileText, badge: i % 9 === 0 ? i : undefined })),
}));

export const SidebarLong = entry("Sidebar: 2,000 rows", () => (
  <Pane className="h-[420px]"><Sidebar label="Projects" sections={LONG} defaultSelected="s0-3" testID="sb-long" /></Pane>
), { group: "Components/Sidebar", size: [260, 460] });
