// Overlays: menus, the menu bar, the select, the context menu, the tooltip, the popover
// and the dialog, each shown open (components.md, sections 4 and 10 to 13; docs/overlays.md).
import { useState, type ReactNode } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import * as icons from "@rouge-kit/icons";
import { Row } from "./row.tsx";
import { Column } from "./column.tsx";
import { Text } from "./text.tsx";
import { Button } from "./button.tsx";
import { IconButton } from "./iconButton.tsx";
import { pressable } from "./pressable.ts";
import { ContextMenu } from "./contextMenu.tsx";
import { Menu, type MenuTriggerProps } from "./menu.tsx";
import type { MenuEntry } from "./menu-entry.ts";
import { MenuBar } from "./menuBar.tsx";
import { Select } from "./select.tsx";
import { Dialog } from "./dialog.tsx";
import { Popover } from "./popover.tsx";
import { Tooltip } from "./tooltip.tsx";
import { TextInput } from "./textInput.tsx";
import { Preview, useForced } from "./preview.tsx";

const StageView = tiwi.view`relative flex flex-col items-start gap-4 p-8`;
// Shown open in a preview: not modal, so the canvas keeps its own controls.
const Stage = ({ children }: { children: ReactNode }) => <Preview><StageView>{children}</StageView></Preview>;
const Note = tiwi.text`text-xs text-tertiary whitespace-normal w-[520px]`;

const FILE: MenuEntry[] = [
  { value: "new", label: "New Folder", icon: icons.folder, shortcut: "Mod+Shift+N" },
  { value: "rename", label: "Rename", icon: icons.pencil, shortcut: "Enter" },
  { value: "duplicate", label: "Duplicate", icon: icons.copy, shortcut: "Mod+D" },
  { separator: true },
  { group: "Share" },
  { value: "link", label: "Copy Link", icon: icons.link },
  { value: "export", label: "Export…", icon: icons.share, isDisabled: true },
  { separator: true },
  { value: "delete", label: "Move to Trash", icon: icons.trash2, shortcut: "Mod+Backspace", isDestructive: true },
];

export const MenuEntryOpen = entry("Menu", () => (
  <Stage>
    <Note>Rows of 24 pt, a regular control's height and text (13 / 18), in every menu, context menu, submenu and menu bar menu; an icon, label, shortcut and check column; a separator, a group label, a disabled row and a destructive one. Shortcuts in the tertiary text tone, lighter than the label. The highlight follows the pointer and the arrow keys; typing a label's first letters moves to it; Return or Space chooses; Escape, Tab or a press outside closes.</Note>
    <Row className="items-center gap-4">
      <Menu label="File" entries={FILE} onAction={() => {}} isInitiallyOpen testID="file"
        trigger={(t) => <Button {...t}>File</Button>} />
    </Row>
    <view className="h-[260px]" />
  </Stage>
), { group: "Components/Menu", size: [640, 540] });

const ARRANGE: MenuEntry[] = [
  { value: "front", label: "Bring to Front", shortcut: "Mod+Shift+]" },
  { value: "back", label: "Send to Back", shortcut: "Mod+Shift+[" },
  { separator: true },
  { value: "align", label: "Align", submenu: [
    { value: "start", label: "Start Edges", icon: icons.alignLeft },
    { value: "center", label: "Centers", icon: icons.alignCenter },
    { value: "end", label: "End Edges", icon: icons.alignRight },
    { separator: true },
    { value: "top", label: "Top Edges" },
    { value: "bottom", label: "Bottom Edges" },
  ] },
  { value: "distribute", label: "Distribute", submenu: [
    { value: "h", label: "Horizontally" },
    { value: "v", label: "Vertically" },
  ] },
  { value: "lock", label: "Lock", isDisabled: true, submenu: [{ value: "x", label: "X" }] },
  { separator: true },
  { value: "group", label: "Group", shortcut: "Mod+G" },
];

const SUBMENU_NOTE = "A submenu opens 200 ms after its item is highlighted, by the pointer or the arrow keys (AppKit, measured: 207 to 215 ms); a press, Right, Return or Space open it at once with its first item highlighted. Its first row lines up with the item, and it opens 1 pt past the menu's edge, so the two surfaces have a point of space between them (AppKit lays it 5 pt over the edge, measured; the owner asked for the space); at the window's end edge it opens at the menu's start edge instead (checked in a real window by the behavior test: a canvas stage is not the window, so it is not shown here). On the way to it the pointer may cross other items (the safe triangle): while it heads into the triangle between where it is and the submenu's near corners, the rows it crosses do not light and the submenu stays; a move out of the triangle (straight down the menu, say) hands the highlight to the row under the pointer at once, and stopping over a row on the way hands it over after 450 ms (AppKit: 420 to 500 ms). To try: open Align with the pointer, then go diagonally to Bottom Edges across Distribute and Lock; then the same but stop over Distribute (after 450 ms it takes over and its own submenu opens); then go straight down from Align. Left gives the keys back; Escape closes every level.";

export const MenuSubmenu = entry("Menu: submenu", () => (
  <Stage>
    <Note>{SUBMENU_NOTE}</Note>
    <Row className="items-center gap-4">
      <Menu label="Arrange" entries={ARRANGE} onAction={() => {}} defaultSubmenu="align" testID="arrange"
        trigger={(t) => <Button {...t}>Arrange</Button>} />
    </Row>
    <view className="h-[250px]" />
  </Stage>
), { group: "Components/Menu", size: [640, 700] });

const BAR: { title: string; entries: MenuEntry[] }[] = [
  { title: "File", entries: FILE },
  { title: "Edit", entries: [
    { value: "undo", label: "Undo", shortcut: "Mod+Z" }, { value: "redo", label: "Redo", shortcut: "Mod+Shift+Z" },
    { separator: true as const },
    { value: "cut", label: "Cut", shortcut: "Mod+X" }, { value: "copy", label: "Copy", shortcut: "Mod+C" }, { value: "paste", label: "Paste", shortcut: "Mod+V" },
  ] },
  { title: "Arrange", entries: ARRANGE },
];
const BarTitle = tiwi.view`flex flex-row items-center h-6 px-2 rounded-md corner-continuous active:bg-fill-2 open:bg-fill-2`;
function BarTitleButton({ label, t }: { label: string; t: MenuTriggerProps }) {
  return <BarTitle {...pressable({ ...t, label }, useForced(undefined))}><Text>{label}</Text></BarTitle>;
}
const BarRow = tiwi.view`flex flex-row items-center h-7 px-2 gap-0.5 self-stretch bg-frosted-2 border-b-hairline border-line-1`;

export const MenuBarOpen = entry("Menu bar", () => (
  <Stage>
    <Note>A press on a title opens its menu; a press on the open menu's title closes it. While a menu is open, the pointer on another title opens that menu in its place at once, with no press, and Left and Right (where the highlighted item has no submenu) move to the menu before or after, wrapping at the ends, with its first item highlighted, as on a Mac. With no menu open, the pointer over the titles opens nothing. A menu can also be used in one gesture, as on a Mac: press a title, drag into its menu with the button held (onto another title, that title's menu opens in its place), and release on an item to choose it; a release on the menu but on no item, back on a title, or after a click leaves the menu open; anywhere else it closes. To try: press File, drag to Close, release; then press, drag across to View, release on As Icons.</Note>
    <BarRow role="group" aria-label="Menu Bar">
      <MenuBar menus={BAR} onAction={() => {}} defaultOpen="Edit" testID="bar"
        title={(m, t) => <BarTitleButton label={m.title} t={t} />} />
    </BarRow>
    <view className="h-[200px]" />
  </Stage>
), { group: "Components/Menu", size: [640, 580] });

const SIZES = [
  { value: "small", label: "Small" },
  { value: "medium", label: "Medium" },
  { value: "large", label: "Large" },
  { separator: true as const },
  { value: "custom", label: "Custom…" },
];

const LONG = [
  { value: "a", label: "Arial" }, { value: "b", label: "Baskerville" }, { value: "c", label: "Courier" },
  { value: "d", label: "Didot" }, { value: "f", label: "Futura" }, { value: "g", label: "Georgia" },
  { value: "h", label: "Helvetica" }, { value: "i", label: "Inter" },
];

// The list opens over its trigger, as AppKit's pop-up button: the chosen row over the trigger,
// its label where the trigger's is.
export const SelectOpen = entry("Select: open", () => (
  <Stage>
    <Note>The list opens over its trigger, as a pop-up button on a Mac: the chosen row lies over the trigger with its label exactly where the trigger's label is, and the list goes on above and below it. Its rows are the trigger's height and text (24 pt and 13 / 18 at the regular size; 20 pt and 12 / 16 at small), so the label does not move or change size. Where the window has no room above or below, the list shifts to stay inside it and the chosen row is no longer over the trigger, as AppKit moves a pop-up menu onto the screen. The list is as wide as the trigger plus the room to line the labels up.</Note>
    <Row className="items-start gap-6">
      <Column className="gap-2">
        <Text $weight="medium">Regular</Text>
        <view className="h-[64px]" />
        <Select label="Size" options={SIZES} defaultValue="medium" width={140} isInitiallyOpen testID="over" />
      </Column>
      <view className="w-16" />
      <Column className="gap-2">
        <Text $weight="medium">Small</Text>
        <view className="h-[64px]" />
        <Select label="Size, small" options={SIZES} defaultValue="medium" width={120} size="small" isInitiallyOpen testID="over-small" />
      </Column>
    </Row>
    <view className="h-[140px]" />
  </Stage>
), { group: "Components/Select", size: [720, 540] });

const VIEW: MenuEntry[] = [
  { value: "icons", label: "As Icons", icon: icons.layoutGrid, shortcut: "Mod+1" },
  { value: "list", label: "As List", icon: icons.list, shortcut: "Mod+2", isChecked: true },
  { value: "gallery", label: "As Gallery", icon: icons.image, shortcut: "Mod+3", isDisabled: true },
  { separator: true },
  { group: "Arrange" },
  { value: "sort", label: "Sort By", icon: icons.arrowUpDown, submenu: [
    { value: "name", label: "Name", isChecked: true },
    { value: "date", label: "Date Modified", isChecked: false },
    { value: "size", label: "Size", isChecked: false },
  ] },
  { value: "preview", label: "Show Preview", icon: icons.eye, shortcut: "Mod+Shift+P" },
];

export const SelectClosed = entry("Select", () => (
  <Stage>
    <Row className="items-center gap-4">
      <Select label="Size" options={SIZES} defaultValue="medium" />
      <Select label="Font" options={LONG} defaultValue="i" />
      <Select label="Size, small" options={SIZES} defaultValue="small" size="small" />
      <Select label="Size, disabled" options={SIZES} defaultValue="medium" isDisabled />
      <Select label="Size, focused" options={SIZES} defaultValue="medium" forceState={["focus"]} />
    </Row>
  </Stage>
), { group: "Components/Select", size: "content" });

const EDIT: MenuEntry[] = [
  { value: "cut", label: "Cut", shortcut: "Mod+X" },
  { value: "copy", label: "Copy", shortcut: "Mod+C" },
  { value: "paste", label: "Paste", shortcut: "Mod+V" },
  { separator: true },
  { value: "all", label: "Select All", shortcut: "Mod+A" },
  { value: "transform", label: "Transformations", submenu: [
    { value: "upper", label: "Make Upper Case", shortcut: "Mod+Shift+U" },
    { value: "lower", label: "Make Lower Case" },
    { value: "title", label: "Capitalize" },
  ] },
];

export const ContextMenuOpen = entry("Context menu", () => (
  <Stage>
    <ContextMenu label="Edit" entries={EDIT} onAction={() => {}} defaultAt={[180, 110]} defaultSubmenu="transform" testID="context">
      <view className="w-72 h-32 rounded-xl corner-continuous bg-fill-1 items-center justify-center">
        <Text $tone="secondary">Right-click here</Text>
      </view>
    </ContextMenu>
    <view className="h-[120px]" />
  </Stage>
), { group: "Components/Menu", size: [720, 380] });

export const TooltipOpen = entry("Tooltip", () => (
  <Stage>
    <Note>A regular control's height, corner, text and side padding: 24 pt, radius 9, 13 / 18, 8 pt (it was 27 pt, radius 10, 8 by 4 pt); a shortcut's key caps keep their size (16 pt). Opens after 700 ms of rest on the trigger, at once on another trigger within 400 ms of one closing, and closes when the pointer leaves. 2 pt from the trigger, centered.</Note>
    <view className="h-10" />
    <Row className="items-center gap-6">
      <Tooltip label="Share" isInitiallyOpen><IconButton icon={icons.share} label="Share" /></Tooltip>
      <view className="w-16" />
      <Tooltip label="New Folder" shortcut="Mod+Shift+N" isInitiallyOpen><IconButton icon={icons.folder} label="New Folder" /></Tooltip>
      <view className="w-24" />
      <Tooltip label="Below, when there is no room above" side="bottom" isInitiallyOpen><Button>Below</Button></Tooltip>
    </Row>
  </Stage>
), { group: "Components/Tooltip", size: [720, 260] });

function PopoverDemo() {
  const [open, setOpen] = useState(true);
  return (
    <Stage>
      <Row className="items-center gap-4">
        <Button testID="pop-trigger" isOpen={open} popup="dialog" onPress={() => setOpen(true)}>Details</Button>
      </Row>
      {open ? (
        <Popover anchor="pop-trigger" label="Details" onClose={() => setOpen(false)} align="start">
          <Column className="gap-2">
            <Text $weight="medium">Quarterly report</Text>
            <Text $tone="secondary">Edited 2 hours ago</Text>
            <view className="w-56"><TextInput label="Tag" placeholder="Add a tag" /></view>
          </Column>
        </Popover>
      ) : null}
      <view className="h-[140px]" />
    </Stage>
  );
}
export const PopoverOpen = entry("Popover", () => <PopoverDemo />, { group: "Components/Popover", size: [480, 280] });

// A dialog draws in place in a preview: over this box, the size of the entry's stage.
const DialogStage = tiwi.view`relative flex flex-col items-start p-8 w-[592px] h-[352px]`;

function DialogDemo({ destructive }: { destructive?: boolean }) {
  const [open, setOpen] = useState(true);
  return (
    <Preview><DialogStage>
      <Button onPress={() => setOpen(true)}>Open</Button>
      {open ? (
        destructive ? (
          <Dialog title="Move “Quarterly report” to the Trash?" description="You can restore it from the Trash until it is emptied." confirmLabel="Move to Trash" isDestructive onConfirm={() => setOpen(false)} onCancel={() => setOpen(false)} testID="dialog" />
        ) : (
          <Dialog title="Rename" description="Names may use any character but a slash." confirmLabel="Rename" onConfirm={() => setOpen(false)} onCancel={() => setOpen(false)} testID="dialog">
            <TextInput label="Name" defaultValue="Quarterly report" />
          </Dialog>
        )
      ) : null}
    </DialogStage></Preview>
  );
}
export const DialogOpen = entry("Dialog", () => <DialogDemo />, { group: "Components/Dialog", size: [640, 400] });
export const DialogDestructive = entry("Dialog: destructive", () => <DialogDemo destructive />, { group: "Components/Dialog", size: [640, 400] });
