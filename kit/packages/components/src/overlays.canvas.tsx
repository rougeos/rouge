// Overlays: menus, the select in its two placements, the context menu, the tooltip, the popover
// and the dialog, each shown open (components.md, sections 4 and 10 to 13; docs/overlays.md).
import { useState, type ReactNode } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import * as icons from "@rouge-kit/icons";
import { Column, Row, Text } from "./layout.tsx";
import { Button, IconButton } from "./Button.tsx";
import { Menu, ContextMenu, Select, type MenuEntry } from "./menus.tsx";
import { Tooltip, Popover, Dialog } from "./overlays.tsx";
import { TextInput } from "./fields.tsx";
import { Preview } from "./preview.tsx";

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
  { value: "export", label: "Export…", icon: icons.share, disabled: true },
  { separator: true },
  { value: "delete", label: "Move to Trash", icon: icons.trash2, shortcut: "Mod+Backspace", destructive: true },
];

export const MenuEntryOpen = entry("Menu", () => (
  <Stage>
    <Note>Rows of 28 pt with an icon, label, shortcut and check column; a separator, a group label, a disabled row and a destructive one. The highlight follows the pointer and the arrow keys; typing a label's first letters moves to it; Return or Space chooses; Escape, Tab or a press outside closes.</Note>
    <Row $gap="4">
      <Menu label="File" entries={FILE} onAction={() => {}} defaultOpen testID="file"
        trigger={(t) => <Button {...t}>File</Button>} />
    </Row>
    <view className="h-[260px]" />
  </Stage>
), { group: "Components/Menu", size: [640, 480] });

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
  { value: "lock", label: "Lock", disabled: true, submenu: [{ value: "x", label: "X" }] },
  { separator: true },
  { value: "group", label: "Group", shortcut: "Mod+G" },
];

const SUBMENU_NOTE = "A submenu opens 200 ms after its item is highlighted, by the pointer or the arrow keys (AppKit, measured: 207 to 215 ms); a press, Right, Return or Space open it at once with its first item highlighted. Its first row lines up with the item, and it lies 5 pt over the menu's edge (AppKit: 5 pt); at the window's end edge it opens at the menu's start edge instead (checked in a real window by the behavior test: a canvas stage is not the window, so it is not shown here). On the way to it the pointer may cross other items: each move inside the triangle toward the submenu keeps it open for 450 ms (AppKit: 420 to 500 ms); a move away closes it at once. Left gives the keys back; Escape closes every level.";

export const MenuSubmenu = entry("Menu: submenu", () => (
  <Stage>
    <Note>{SUBMENU_NOTE}</Note>
    <Row $gap="4">
      <Menu label="Arrange" entries={ARRANGE} onAction={() => {}} defaultSubmenu="align" testID="arrange"
        trigger={(t) => <Button {...t}>Arrange</Button>} />
    </Row>
    <view className="h-[250px]" />
  </Stage>
), { group: "Components/Menu", size: [640, 560] });

const SIZES = [
  { value: "small", label: "Small" },
  { value: "medium", label: "Medium" },
  { value: "large", label: "Large" },
  { separator: true as const },
  { value: "custom", label: "Custom…" },
];

// The owner asked for both, side by side: the list below the trigger, and over it with the chosen
// item where the trigger's label is (the macOS pop-up button).
export const SelectPlacements = entry("Select: below and over", () => (
  <Stage>
    <Note>Both open with the chosen item highlighted and checked. Near the window's edges the list below flips above the trigger; the list over the trigger shifts up or down to stay inside the window, as on macOS. Its width is the trigger's plus the room to line the labels up.</Note>
    <Row $gap="6" $align="start">
      <Column $gap="2">
        <Text $weight="medium">Below the trigger</Text>
        <Text $tone="secondary">2 pt below, as wide or wider</Text>
        <view className="h-2" />
        <Select label="Size, below" options={SIZES} defaultValue="medium" width={140} defaultOpen testID="below" />
      </Column>
      <view className="w-16" />
      <Column $gap="2">
        <Text $weight="medium">Over the trigger (macOS)</Text>
        <Text $tone="secondary">the chosen row over the label</Text>
        <view className="h-2" />
        <Select label="Size, over" options={SIZES} defaultValue="medium" width={140} placement="over" defaultOpen testID="over" />
      </Column>
    </Row>
    <view className="h-[200px]" />
  </Stage>
), { group: "Components/Select", size: [720, 500] });

const VIEW: MenuEntry[] = [
  { value: "icons", label: "As Icons", icon: icons.layoutGrid, shortcut: "Mod+1" },
  { value: "list", label: "As List", icon: icons.list, shortcut: "Mod+2", checked: true },
  { value: "gallery", label: "As Gallery", icon: icons.image, shortcut: "Mod+3", disabled: true },
  { separator: true },
  { group: "Arrange" },
  { value: "sort", label: "Sort By", icon: icons.arrowUpDown, submenu: [
    { value: "name", label: "Name", checked: true },
    { value: "date", label: "Date Modified", checked: false },
    { value: "size", label: "Size", checked: false },
  ] },
  { value: "preview", label: "Show Preview", icon: icons.eye, shortcut: "Mod+Shift+P" },
];

// The owner asked for both row heights side by side: one matching the 28 pt (large) button, one
// matching the 24 pt (regular) one.
export const MenuRowHeights = entry("Menu: row height (compare)", () => (
  <Stage>
    <Note>Rows as tall as a button of the same size. At 28 pt: the 18 pt line with 5 pt above and below. At 24 pt: 3 pt above and below. At both (ours): the 14 pt icon and check mark, the 8 pt row radius and 4 pt inset from the surface, the surface's 4 pt padding, the separator's 4 pt above and below, a group label as tall as a row with its line 1 pt below the middle, and a submenu's first row on its item with 5 pt of overlap. The default stays 28 until the owner picks.</Note>
    <Row $gap="6" $align="start">
      {(["large", "regular"] as const).map((sz) => (
        <view key={sz} className="flex flex-col items-start gap-2 w-[540px]">
          <Text $weight="medium">{sz === "large" ? "28 pt Rows, Beside a 28 pt Button" : "24 pt Rows, Beside a 24 pt Button"}</Text>
          <Row $gap="2">
            <Menu label="View" entries={VIEW} onAction={() => {}} defaultSubmenu="sort" rowSize={sz} testID={`rows-${sz}`}
              trigger={(t) => <Button {...t} size={sz}>View</Button>} />
            <Button size={sz}>Share</Button>
          </Row>
          <view className="h-[230px]" />
          <Row $gap="2">
            <Select label={`Size, ${sz}`} options={SIZES} defaultValue="medium" width={140} size={sz} rowSize={sz} defaultOpen testID={`rows-select-${sz}`} />
          </Row>
          <view className="h-[130px]" />
        </view>
      ))}
    </Row>
  </Stage>
), { group: "Components/Menu", size: [1200, 700] });

export const SelectClosed = entry("Select", () => (
  <Stage>
    <Row $gap="4">
      <Select label="Size" options={SIZES} defaultValue="medium" />
      <Select label="Size, over" options={SIZES} defaultValue="custom" placement="over" />
      <Select label="Size, small" options={SIZES} defaultValue="small" size="small" />
      <Select label="Size, disabled" options={SIZES} defaultValue="medium" disabled />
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
];

export const ContextMenuOpen = entry("Context menu", () => (
  <Stage>
    <ContextMenu label="Edit" entries={EDIT} onAction={() => {}} defaultAt={[180, 110]} testID="context">
      <view className="w-72 h-32 rounded-xl corner-continuous bg-fill-1 items-center justify-center">
        <Text $tone="secondary">Right-click here</Text>
      </view>
    </ContextMenu>
    <view className="h-[120px]" />
  </Stage>
), { group: "Components/Menu", size: [560, 360] });

export const TooltipOpen = entry("Tooltip", () => (
  <Stage>
    <Note>Opens after 700 ms of rest on the trigger, at once on another trigger within 400 ms of one closing, and closes when the pointer leaves. 2 pt from the trigger, centered.</Note>
    <view className="h-10" />
    <Row $gap="6">
      <Tooltip label="Share" defaultOpen><IconButton icon={icons.share} label="Share" /></Tooltip>
      <view className="w-16" />
      <Tooltip label="New Folder" shortcut="Mod+Shift+N" defaultOpen><IconButton icon={icons.folder} label="New Folder" /></Tooltip>
      <view className="w-24" />
      <Tooltip label="Below, when there is no room above" side="bottom" defaultOpen><Button>Below</Button></Tooltip>
    </Row>
  </Stage>
), { group: "Components/Tooltip", size: [720, 260] });

function PopoverDemo() {
  const [open, setOpen] = useState(true);
  return (
    <Stage>
      <Row $gap="4">
        <Button testID="pop-trigger" open={open} popup="dialog" onPress={() => setOpen(true)}>Details</Button>
      </Row>
      {open ? (
        <Popover anchor="pop-trigger" label="Details" onClose={() => setOpen(false)} align="start">
          <Column $gap="2">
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
          <Dialog title="Move “Quarterly report” to the Trash?" description="You can restore it from the Trash until it is emptied." confirmLabel="Move to Trash" destructive onConfirm={() => setOpen(false)} onCancel={() => setOpen(false)} testID="dialog" />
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
