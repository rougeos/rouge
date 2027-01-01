// Overlays: menus, the menu bar, the select, the context menu, the tooltip, the popover
// and the dialog, each shown open (components.md, sections 4 and 10 to 13; docs/overlays.md).
import { useState, type FC, type ReactNode } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import * as icons from "@rouge-kit/icons";
import { Row } from "./row.tsx";
import { Column } from "./column.tsx";
import { Text } from "./text.tsx";
import { Button } from "./button.tsx";
import { IconButton } from "./iconButton.tsx";
import { usePressable } from "./usePressable.ts";
import { ContextMenu } from "./contextMenu.tsx";
import { Menu } from "./menu.tsx";
import type { MenuEntry } from "./menu-entry.ts";
import { MenuBar } from "./menuBar.tsx";
import { Select } from "./select.tsx";
import { Dialog } from "./dialog.tsx";
import { Popover } from "./popover.tsx";
import { Tooltip } from "./tooltip.tsx";
import { TextInput } from "./textInput.tsx";
import { Checkbox } from "./checkbox.tsx";
import { RadioGroup } from "./radioGroup.tsx";
import { Preview } from "./preview.tsx";


//
// Constants.
//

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

const SUBMENU_NOTE = "A submenu opens 200 ms after its item is highlighted, by the pointer or the arrow keys (AppKit, measured: 207 to 215 ms); a press, Right, Return or Space open it at once with its first item highlighted. Its first row lines up with the item, and it lies 4 pt over the menu's edge (AppKit lays it 5 pt over, measured; the owner asked for a point of space on 2026-12-18 and replaced it with an overlap of 4 on 2026-12-21); at the window's end edge it opens at the menu's start edge instead (checked in a real window by the behavior test: a canvas stage is not the window, so it is not shown here). On the way to it the pointer may cross other items (the safe triangle): while it heads into the triangle between where it is and the submenu's near corners, the rows it crosses do not light and the submenu stays; a move out of the triangle (straight down the menu, say) hands the highlight to the row under the pointer at once, and stopping over a row on the way hands it over after 450 ms (AppKit: 420 to 500 ms). To try: open Align with the pointer, then go diagonally to Bottom Edges across Distribute and Lock; then the same but stop over Distribute (after 450 ms it takes over and its own submenu opens); then go straight down from Align. Left gives the keys back; Escape closes every level.";

const BAR: { title: string; entries: MenuEntry[] }[] = [
  { title: "File", entries: FILE },
  { title: "Edit", entries: [
    { value: "undo", label: "Undo", shortcut: "Mod+Z" }, { value: "redo", label: "Redo", shortcut: "Mod+Shift+Z" },
    { separator: true as const },
    { value: "cut", label: "Cut", shortcut: "Mod+X" }, { value: "copy", label: "Copy", shortcut: "Mod+C" }, { value: "paste", label: "Paste", shortcut: "Mod+V" },
  ] },
  { title: "Arrange", entries: ARRANGE },
];

const FORMATS = [
  { value: "pdf", label: "PDF" },
  { value: "png", label: "PNG" },
  { value: "md", label: "Markdown" },
];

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

// More items than any window has room for (docs/overlays.md, "A menu longer than its room").
const MANY_FONTS = Array.from({ length: 80 }, (_, i) => ({ value: `f${i + 1}`, label: `Font ${i + 1}` }));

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

// The Dropdowns page's menus (T337): icons with short labels and nothing else, every row with an
// icon, some rows with one, a check column with icons, and a menu bar of three.
const SHORT: MenuEntry[] = [
  { value: "file", label: "File", icon: icons.filePlus },
  { value: "folder", label: "Folder", icon: icons.folder },
  { value: "image", label: "Image", icon: icons.image },
  { value: "link", label: "Link", icon: icons.link },
];

const DOC: MenuEntry[] = [
  { value: "new", label: "New Folder", icon: icons.folderPlus, shortcut: "Mod+Shift+N" },
  { value: "open", label: "Open", icon: icons.folderOpen, shortcut: "Mod+O" },
  { value: "rename", label: "Rename", icon: icons.pencil },
  { value: "duplicate", label: "Duplicate", icon: icons.copy, shortcut: "Mod+D" },
  { separator: true },
  { value: "share", label: "Share…", icon: icons.share },
  { value: "print", label: "Print…", icon: icons.printer, shortcut: "Mod+P", isDisabled: true },
  { separator: true },
  { value: "delete", label: "Move to Trash", icon: icons.trash2, shortcut: "Mod+Backspace", isDestructive: true },
];

const SOME: MenuEntry[] = [
  { value: "undo", label: "Undo", icon: icons.undo2, shortcut: "Mod+Z" },
  { value: "redo", label: "Redo", icon: icons.redo2, shortcut: "Mod+Shift+Z" },
  { separator: true },
  { value: "cut", label: "Cut", icon: icons.scissors, shortcut: "Mod+X" },
  { value: "copy", label: "Copy", icon: icons.copy, shortcut: "Mod+C" },
  { value: "paste", label: "Paste", icon: icons.clipboard, shortcut: "Mod+V" },
  { value: "match", label: "Paste and Match Style", shortcut: "Mod+Alt+Shift+V" },
  { separator: true },
  { value: "all", label: "Select All", shortcut: "Mod+A" },
  { value: "find", label: "Find…", icon: icons.search, shortcut: "Mod+F" },
];

const CHECKED: MenuEntry[] = [
  { value: "icons", label: "As Icons", icon: icons.layoutGrid, isChecked: false },
  { value: "list", label: "As List", icon: icons.list, isChecked: true },
  { value: "columns", label: "As Columns", icon: icons.columns3, isChecked: false },
  { separator: true },
  { value: "preview", label: "Show Preview", icon: icons.eye, isChecked: true },
  { value: "path", label: "Show Path Bar", isChecked: false },
  { value: "status", label: "Show Status Bar", isChecked: true },
];

const DROPDOWN_BAR: { title: string; entries: MenuEntry[] }[] = [
  { title: "File", entries: DOC },
  { title: "Edit", entries: SOME },
  { title: "View", entries: VIEW },
];

// Where the page's context menu opens: a point in its target, in the stage's points.
const CONTEXT_AT = [560, 520] as const;

//
// Props.
//

interface StageProps {
  readonly children: ReactNode;
}

interface BarTitleButtonProps {
  readonly label: string;
}

interface ExportFieldsProps {
  /** Prefixes the test ids. */
  readonly id: string;
}

//
// Style.
//

const StageView = tiwi.view`
  relative
  flex
  flex-col
  items-start
  gap-4
  p-8
`;

const Note = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
  w-[520px]
`;

const Line4 = tiwi(Row)`
  items-center
  gap-4
`;

const Line6 = tiwi(Row)`
  items-center
  gap-6
`;

const Top6 = tiwi(Row)`
  items-start
  gap-6
`;

const Labeled = tiwi(Column)`
  gap-2
`;

const MenuRoom = tiwi.view`
  h-[260px]
`;

const SubmenuRoom = tiwi.view`
  h-[250px]
`;

const BarRoom = tiwi.view`
  h-[200px]
`;

const OpenRoom = tiwi.view`
  h-[64px]
`;

const SelectRoom = tiwi.view`
  h-[140px]
`;

// What a long menu and its submenu cover, so that the note beside them is not under them.
const LongRoom = tiwi.view`
  shrink-0
  w-[440px]
`;

const ContextRoom = tiwi.view`
  h-[120px]
`;

const TooltipRoom = tiwi.view`
  h-10
`;

const Gap16 = tiwi.view`
  w-16
`;

const Gap24 = tiwi.view`
  w-24
`;

const Target = tiwi.view`
  w-72
  h-32
  rounded-xl
  corner-continuous
  bg-fill-1
  items-center
  justify-center
`;

const TagBox = tiwi.view`
  w-56
`;

const BarTitle = tiwi.view`
  flex
  flex-row
  items-center
  h-6
  px-2
  rounded-md
  corner-continuous
  active:bg-fill-2
  open:bg-fill-2
`;

const BarRow = tiwi.view`
  flex
  flex-row
  items-center
  h-7
  px-2
  gap-0.5
  self-stretch
  bg-material
  backdrop-material
  border-b-hairline
  border-line-1
`;


// The Dropdowns page (T337): the open menus in two lines, each in a column wide enough for its
// menu.
const Judged = tiwi(Column)`
  gap-2
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

const DropdownLine = tiwi(Row)`
  items-start
  gap-8
`;

const DropdownColumn = tiwi(Column)`
  gap-2

  ${{
    width: {
      short: "w-[180px]",
      menu: "w-[300px]",
      submenu: "w-[400px]",
      bar: "w-[330px]",
      context: "w-[400px]",
    },
  }}
`;

// Room for the open menus under each line (overlays take none of their own).
const DropdownRoom = tiwi.view`
  ${{
    height: {
      top: "h-[240px]",
      bottom: "h-[88px]",
    },
  }}
`;

const ContextTarget = tiwi.view`
  w-[380px]
  h-24
  rounded-xl
  corner-continuous
  p-3
  bg-fill-1
  items-start
  justify-start
`;

// A dialog draws in place in a preview: over this box, the size of the entry's stage.
const DialogStage = tiwi.view`
  relative
  flex
  flex-col
  items-start
  p-8
  w-[592px]
  h-[352px]
`;


// The entry that judges the dialog's two guidelines (T286): three stages side by side.
const JudgeRow = tiwi(Row)`
  items-start
  gap-4
`;

const JudgeDialogStage = tiwi.view`
  relative
  w-[440px]
  h-[320px]
`;

// Files' smallest window.
const LowStage = tiwi.view`
  relative
  w-[680px]
  h-[360px]
`;

const JudgePopoverStage = tiwi(Column)`
  items-start
  gap-2
  w-72
  h-[320px]
`;

// The popover's form: as wide as the dialog's body would leave it room for.
const PopoverForm = tiwi(Column)`
  gap-2
  w-64
`;

const PopoverActions = tiwi(Row)`
  justify-end
  gap-2
  mt-2
`;


//
// Component.
//

// Shown open in a preview: not modal, so the canvas keeps its own controls.
const Stage: FC<StageProps> = props => {
  const { children } = props;
  return <Preview><StageView>{children}</StageView></Preview>;
};

const BarTitleButton: FC<BarTitleButtonProps> = props => {
  const { label } = props;
  const host = usePressable({ label });
  return <BarTitle {...host}><Text>{label}</Text></BarTitle>;
};

const PopoverDemo: FC = () => {
  const [open, setOpen] = useState(true);
  return (
    <Stage>
      <Line4>
        <Button testID="pop-trigger" isOpen={open} popup="dialog" onPress={() => setOpen(true)}>Details</Button>
      </Line4>
      {open ? (
        <Popover anchor="pop-trigger" label="Details" onClose={() => setOpen(false)} align="start" testID="pop">
          <Labeled>
            <Text $weight="medium">Quarterly report</Text>
            <Text $tone="secondary">Edited 2 hours ago</Text>
            <TagBox><TextInput label="Tag" placeholder="Add a tag" /></TagBox>
          </Labeled>
        </Popover>
      ) : null}
      <SelectRoom />
    </Stage>
  );
};

const DialogDemo: FC = () => {
  const [open, setOpen] = useState(true);
  return (
    <Preview><DialogStage>
      <Button onPress={() => setOpen(true)}>Open</Button>
      {open ? (
        <Dialog title="Rename" description="Names may use any character but a slash." confirmLabel="Rename" onConfirm={() => setOpen(false)} onCancel={() => setOpen(false)} testID="dialog">
          <TextInput label="Name" defaultValue="Quarterly report" />
        </Dialog>
      ) : null}
    </DialogStage></Preview>
  );
};

// The dialog comes a moment after the press, as a device's question would.
const UnaskedDemo: FC = () => {
  const [open, setOpen] = useState(true);
  return (
    <Preview><DialogStage>
      <Button onPress={() => setTimeout(() => setOpen(true), 2000)}>Ask in Two Seconds</Button>
      {open ? (
        <Dialog title="Pair This Device?" description="“Keyboard” wants to connect to this computer." confirmLabel="Pair" isUnasked hasNoDefaultButton onConfirm={() => setOpen(false)} onCancel={() => setOpen(false)} testID="dialog" />
      ) : null}
    </DialogStage></Preview>
  );
};

// A field, a select and a checkbox, given no size: large in a dialog, regular in a popover.
const ExportFields: FC<ExportFieldsProps> = props => {
  const { id } = props;
  return (
    <>
      <TextInput label="File Name" defaultValue="Quarterly Report" testID={`${id}-name`} />
      <Select label="Format" options={FORMATS} defaultValue="pdf" testID={`${id}-format`} />
      <Checkbox testID={`${id}-comments`}>Include comments</Checkbox>
    </>
  );
};

//
// Entries.
//

// The one page for every dropdown (T337; the owner, 2026-12-21: "I want one page for dropdowns,
// as I'm going to want to tweak the icon spacing."). Its row spacing was settled on this page.
export const Dropdowns = entry("Dropdowns", () => (
  <Stage>
    <Note>Every dropdown, open: menus, a submenu, a menu bar's menu, a context menu and a select. A row: 8 pt of padding, as a regular control's, the icon (14 pt) and 8 pt to the label; a row without an icon keeps the space, so labels line up. A shortcut, a check and a submenu's chevron end at the row's end padding; a row that can be checked draws no shortcut. A submenu lies 4 pt over its menu, its first row on its item (the owner settled these here, 2026-12-21).</Note>
    <DropdownLine>
      <DropdownColumn $width="short">
        <Caption>Icons, short labels</Caption>
        <Menu label="New" entries={SHORT} onAction={() => {}} isInitiallyOpen testID="dd-short" trigger={<Button>New</Button>} />
      </DropdownColumn>
      <DropdownColumn $width="menu">
        <Caption>An icon on every row</Caption>
        <Menu label="File" entries={DOC} onAction={() => {}} isInitiallyOpen testID="dd-all" trigger={<Button>File</Button>} />
      </DropdownColumn>
      <DropdownColumn $width="menu">
        <Caption>Icons on some rows</Caption>
        <Menu label="Edit" entries={SOME} onAction={() => {}} isInitiallyOpen testID="dd-some" trigger={<Button>Edit</Button>} />
      </DropdownColumn>
      <DropdownColumn $width="menu">
        <Caption>A check column and icons</Caption>
        <Menu label="View" entries={CHECKED} onAction={() => {}} isInitiallyOpen testID="dd-checks" trigger={<Button>View</Button>} />
      </DropdownColumn>
      <DropdownColumn $width="submenu">
        <Caption>A submenu</Caption>
        <Menu label="Arrange" entries={ARRANGE} onAction={() => {}} defaultSubmenu="align" testID="dd-sub" trigger={<Button>Arrange</Button>} />
      </DropdownColumn>
    </DropdownLine>
    <DropdownRoom $height="top" />
    <DropdownLine>
      <DropdownColumn $width="bar">
        <Caption>A menu bar's menu</Caption>
        <BarRow role="group" aria-label="Menu Bar">
          <MenuBar menus={DROPDOWN_BAR} onAction={() => {}} defaultOpen="View" testID="dd-bar" title={(m) => <BarTitleButton label={String(m.title)} />} />
        </BarRow>
      </DropdownColumn>
      <DropdownColumn $width="context">
        <Caption>A context menu</Caption>
        <ContextMenu label="Edit" entries={EDIT} onAction={() => {}} defaultAt={[CONTEXT_AT[0], CONTEXT_AT[1]]} testID="dd-context">
          <ContextTarget>
            <Text $tone="secondary">Right-click here</Text>
          </ContextTarget>
        </ContextMenu>
      </DropdownColumn>
      <DropdownColumn $width="menu">
        <Caption>A select</Caption>
        <OpenRoom />
        <Select label="Size" options={SIZES} defaultValue="medium" width={140} isInitiallyOpen testID="dd-select" />
      </DropdownColumn>
    </DropdownLine>
    <DropdownRoom $height="bottom" />
  </Stage>
), { group: "Components/Menu", size: [1680, 720], keywords: ["dropdown"] });

export const MenuEntryOpen = entry("Menu", () => (
  <Stage>
    <Note>Rows of 24 pt, a regular control's height and text (13 / 18), in every menu, context menu, submenu and menu bar menu; an icon, label, shortcut and an end column for a check or a submenu's chevron; a separator, a group label, a disabled row and a destructive one. Shortcuts in the secondary text tone, lighter than the label; a disabled row fades whole. The highlight follows the pointer and the arrow keys; typing a label's first letters moves to it; Return or Space chooses; Escape, Tab or a press outside closes.</Note>
    <Line4>
      <Menu label="File" entries={FILE} onAction={() => {}} isInitiallyOpen testID="file"
        trigger={<Button>File</Button>} />
    </Line4>
    <MenuRoom />
  </Stage>
), { group: "Components/Menu", size: [640, 540], keywords: ["dropdown"] });

const ALTERNATES: MenuEntry[] = [
  { value: "keep", label: "Keep in Dock", isChecked: true },
  { separator: true },
  { value: "quit", label: "Quit", alternate: { value: "forceQuit", label: "Force Quit", isDestructive: true } },
];

export const MenuAlternate = entry("Menu: Option held", () => (
  <Stage>
    <Note>An item may have an alternate, shown and chosen in its place while Option is held. The row is as wide as the wider of the two, so that nothing moves. Left: as it opens. Right: with Option held.</Note>
    <Line4>
      <Menu label="App" entries={ALTERNATES} onAction={() => {}} isInitiallyOpen testID="alternate-off" trigger={<Button>App</Button>} />
    </Line4>
    <MenuRoom />
    <Line4>
      <Menu label="App" entries={ALTERNATES} onAction={() => {}} isInitiallyOpen isInitiallyOptionHeld testID="alternate-on" trigger={<Button>App</Button>} />
    </Line4>
    <MenuRoom />
  </Stage>
), { group: "Components/Menu", size: [640, 800], keywords: ["alternate"] });

export const MenuSubmenu = entry("Menu: submenu", () => (
  <Stage>
    <Note>{SUBMENU_NOTE}</Note>
    <Line4>
      <Menu label="Arrange" entries={ARRANGE} onAction={() => {}} defaultSubmenu="align" testID="arrange"
        trigger={<Button>Arrange</Button>} />
    </Line4>
    <SubmenuRoom />
  </Stage>
), { group: "Components/Menu", size: [640, 700], keywords: ["dropdown"] });

export const MenuBarOpen = entry("Menu bar", () => (
  <Stage>
    <Note>A press on a title opens its menu; a press on the open menu's title closes it. While a menu is open, the pointer on another title opens that menu in its place at once, with no press, and Left and Right (where the highlighted item has no submenu) move to the menu before or after, wrapping at the ends, with its first item highlighted, as on a Mac. With no menu open, the pointer over the titles opens nothing. A menu can also be used in one gesture, as on a Mac: press a title, drag into its menu with the button held (onto another title, that title's menu opens in its place), and release on an item to choose it; a release on the menu but on no item, back on a title, or after a click leaves the menu open; anywhere else it closes. To try: press File, drag to Close, release; then press, drag across to View, release on As Icons.</Note>
    <BarRow role="group" aria-label="Menu Bar">
      <MenuBar menus={BAR} onAction={() => {}} defaultOpen="Edit" testID="bar"
        title={(m) => <BarTitleButton label={String(m.title)} />} />
    </BarRow>
    <BarRoom />
  </Stage>
), { group: "Components/Menu", size: [640, 580], keywords: ["dropdown"] });

// Names long enough to pass under an arrow.
const LONG_NAMES = ["Avenir Next Condensed", "American Typewriter", "Baskerville Old Face", "Big Caslon Display", "Bodoni Seventy-Two", "Century Schoolbook", "Franklin Gothic Medium", "Garamond Premier Pro", "Helvetica Neue Condensed", "Hoefler Text Ornaments", "Iowan Old Style Titling", "Letter Gothic Standard", "Lucida Sans Typewriter", "News Gothic Extended", "Palatino Linotype", "Rockwell Nova Condensed", "Source Serif Display", "Times New Roman", "Trebuchet Humanist", "Zapf Humanist Narrow"]
  .flatMap((name) => ["Regular", "Italic", "Semibold", "Bold Italic"].map((cut) => ({ value: `${name} ${cut}`, label: `${name} ${cut}` })));

// Both are as tall as the snapshot's window, the room a menu is held to there, so that a picture
// shows both ends of the list.
export const MenuLong = entry("Menu: long", () => (
  <Stage>
    <Top6>
      <LongRoom>
        <Menu label="Typeface" entries={LONG_NAMES} onAction={() => {}} isInitiallyOpen testID="long"
          trigger={<Button>Typeface</Button>} />
      </LongRoom>
      <LongRoom>
        <Labeled>
          <Text $weight="medium">Font</Text>
          <OpenRoom />
          <Select label="Font" options={MANY_FONTS} defaultValue="f60" width={140} isInitiallyOpen testID="long-beside" />
        </Labeled>
      </LongRoom>
      <Labeled><Note>A menu and a select's list longer than their room scroll. At an end with more, the rows in the arrow's room are masked out and the menu's own ground is under the arrow; the two come in together over a row of scroll, and go at the end. Scroll with two fingers or a wheel, rest the pointer on an arrow, or use the arrow keys.</Note></Labeled>
    </Top6>
  </Stage>
), { group: "Components/Menu", size: [1512, 1096], keywords: ["dropdown", "scroll"] });

// The list opens over its trigger, as AppKit's pop-up button: the chosen row over the trigger,
// its label where the trigger's is.
export const SelectOpen = entry("Select: open", () => (
  <Stage>
    <Note>The list opens over its trigger, as a pop-up button on a Mac: the chosen row lies over the trigger with its label exactly where the trigger's label is, and the list goes on above and below it. Its rows are the trigger's height and text (24 pt and 13 / 18 at the regular size; 20 pt and 12 / 16 at small), so the label does not move or change size. Where the window has no room above or below, the list shifts to stay inside it and the chosen row is no longer over the trigger, as AppKit moves a pop-up menu onto the screen. The list is as wide as the trigger and 4 pt at each side, so the chosen row is the trigger's shape.</Note>
    <Top6>
      <Labeled>
        <Text $weight="medium">Regular</Text>
        <OpenRoom />
        <Select label="Size" options={SIZES} defaultValue="medium" width={140} isInitiallyOpen testID="over" />
      </Labeled>
      <Gap16 />
      <Labeled>
        <Text $weight="medium">Small</Text>
        <OpenRoom />
        <Select label="Size, small" options={SIZES} defaultValue="medium" width={120} size="small" isInitiallyOpen testID="over-small" />
      </Labeled>
    </Top6>
    <SelectRoom />
  </Stage>
), { group: "Components/Select", size: [720, 540], keywords: ["dropdown"] });

export const SelectClosed = entry("Select", () => (
  <Stage>
    <Line4>
      <Select label="Size" options={SIZES} defaultValue="medium" />
      <Select label="Font" options={LONG} defaultValue="i" />
      <Select label="Size, small" options={SIZES} defaultValue="small" size="small" />
      <Select label="Size, disabled" options={SIZES} defaultValue="medium" isDisabled />
      <Select label="Size, focused" options={SIZES} defaultValue="medium" forceState={["focus"]} />
    </Line4>
  </Stage>
), { group: "Components/Select", size: "content", keywords: ["dropdown"] });

export const ContextMenuOpen = entry("Context menu", () => (
  <Stage>
    <ContextMenu label="Edit" entries={EDIT} onAction={() => {}} defaultAt={[180, 110]} defaultSubmenu="transform" testID="context">
      <Target>
        <Text $tone="secondary">Right-click here</Text>
      </Target>
    </ContextMenu>
    <ContextRoom />
  </Stage>
), { group: "Components/Menu", size: [720, 380], keywords: ["dropdown"] });

export const TooltipOpen = entry("Tooltip", () => (
  <Stage>
    <Note>A regular control's height, corner, text and side padding: 24 pt, radius 9, 13 / 18, 8 pt (it was 27 pt, radius 10, 8 by 4 pt); a shortcut's key caps keep their size (16 pt). Opens after 700 ms of rest on the trigger, at once on another trigger within 400 ms of one closing, and closes when the pointer leaves. 2 pt from the trigger, centered.</Note>
    <TooltipRoom />
    <Line6>
      <Tooltip label="Share" isInitiallyOpen><IconButton icon={icons.share} label="Share" /></Tooltip>
      <Gap16 />
      <Tooltip label="New Folder" shortcut="Mod+Shift+N" isInitiallyOpen><IconButton icon={icons.folder} label="New Folder" /></Tooltip>
      <Gap24 />
      <Tooltip label="Below, when there is no room above" side="bottom" isInitiallyOpen><Button>Below</Button></Tooltip>
      <Gap24 />
      <Tooltip label="Keeps the versions of this file for thirty days, then removes the oldest" side="bottom" isInitiallyOpen><Button>Two Lines</Button></Tooltip>
    </Line6>
  </Stage>
), { group: "Components/Tooltip", size: [720, 260] });

export const PopoverOpen = entry("Popover", () => <PopoverDemo />, { group: "Components/Popover", size: [480, 280], moving: ["pop"] });

export const DialogOpen = entry("Dialog", () => <DialogDemo />, { group: "Components/Dialog", size: [640, 400] });
export const DialogLoss = entry("Dialog: what the main button loses", () => (
  <Preview>
    <Stage>
      <Note>Cancel is no dialog’s main button (the owner, 2027-01-01). Where the person asked for the loss by name (loss="chosen"), the button stays the main one. Where they did not (loss="warned"), no button is the default, Return does nothing and the button is red. The third picture is not what is built: it is the other answer to how a warning looks (T2938).</Note>
      <JudgeRow>
        <Judged>
          <Caption>Chosen by name</Caption>
          <JudgeDialogStage>
            <Dialog title="Empty the Trash?" description="42 items will be deleted. You can’t undo this." confirmLabel="Empty Trash" loss="chosen" onConfirm={() => {}} onCancel={() => {}} testID="loss-chosen" />
          </JudgeDialogStage>
        </Judged>
        <Judged>
          <Caption>Warned of</Caption>
          <JudgeDialogStage>
            <Dialog title="Replace File?" description="“Report.pdf” already exists. Replacing it will erase its current contents." confirmLabel="Replace" loss="warned" onConfirm={() => {}} onCancel={() => {}} testID="loss-warned" />
          </JudgeDialogStage>
        </Judged>
        <Judged>
          <Caption>The other answer to T2938, not built</Caption>
          <JudgeDialogStage>
            <Dialog title="Replace File?" description="“Report.pdf” already exists. Replacing it will erase its current contents." confirmLabel="Replace" loss="chosen" onConfirm={() => {}} onCancel={() => {}} testID="loss-other" />
          </JudgeDialogStage>
        </Judged>
      </JudgeRow>
    </Stage>
  </Preview>
), { group: "Components/Dialog", size: [1420, 500] });

export const DialogRegular = entry("Dialog: regular controls", () => (
  <Preview><DialogStage>
    <Dialog title="Add Environment" size="regular" confirmLabel="Add" alternate={{ label: "Use Defaults", onPress: () => {} }} onConfirm={() => {}} onCancel={() => {}} testID="dialog">
      <TextInput label="Name" defaultValue="Website" />
      <Select label="Base Image" options={[{ value: "a", label: "Ubuntu" }, { value: "b", label: "Debian" }]} defaultValue="a" />
      <Button>Add a Folder…</Button>
    </Dialog>
  </DialogStage></Preview>
), { group: "Components/Dialog", size: [640, 400] });

export const DialogUnasked = entry("Dialog: comes by itself, no default", () => <UnaskedDemo />, { group: "Components/Dialog", size: [640, 400] });

export const DialogGuidelines = entry("Dialog: large controls, a fixed title", () => (
  <Stage>
    <Note>The owner, 2026-12-21: “in dialogs (not small popovers), let's use the large controls. Also, let's have the title stay on one line (fixed), and let's have the variable part (e.g. file name) be in the description.” A control in a dialog that is given no size is large (28 pt, 13 pt text), the dialog's own buttons too; the same form in a popover keeps the regular size (24 pt). The title is a short fixed phrase on one line, cut at its end if an app passes one too long; the file's name is in the description.</Note>
    <JudgeRow>
      <JudgeDialogStage>
        <Dialog title="Delete File?" description="“Quarterly Report, Final Version, Reviewed by Finance and Legal.pdf” will be deleted. You can't undo this." confirmLabel="Delete" loss="chosen" onConfirm={() => {}} onCancel={() => {}} testID="guide-delete" />
      </JudgeDialogStage>
      <JudgeDialogStage>
        <Dialog title="Export" description="“Quarterly Report” will be saved as a copy." confirmLabel="Export" onConfirm={() => {}} onCancel={() => {}} testID="guide-export">
          <ExportFields id="guide-dialog" />
        </Dialog>
      </JudgeDialogStage>
      <JudgePopoverStage>
        <Button isOpen popup="dialog" testID="guide-pop-trigger">Export…</Button>
        <Popover anchor="guide-pop-trigger" label="Export" align="start" onClose={() => {}} testID="guide-pop">
          <PopoverForm>
            <ExportFields id="guide-popover" />
            <PopoverActions>
              <Button isCancel>Cancel</Button>
              <Button variant="primary">Export</Button>
            </PopoverActions>
          </PopoverForm>
        </Popover>
      </JudgePopoverStage>
    </JudgeRow>
  </Stage>
), { group: "Components/Dialog", size: [1300, 540], moving: ["guide-pop"] });

export const DialogSecondChoice = entry("Dialog: a second choice", () => (
  <Preview>
    <JudgeRow>
      <JudgeDialogStage>
        <Dialog title="Open With" description="Choose an app for “Quarterly Report.txt”." confirmLabel="Open Once" alternate={{ label: "Always Open", onPress: () => {} }} onConfirm={() => {}} onCancel={() => {}} testID="choice-open">
          <RadioGroup label="App" defaultValue="0" options={[{ value: "0", label: "Text Editor" }, { value: "1", label: "Web" }]} />
        </Dialog>
      </JudgeDialogStage>
      <JudgeDialogStage>
        <Dialog title="Change Extension?" description="“Notes.txt” may open in another app as “Notes.md”." confirmLabel="Use “.md”" cancelLabel="Keep Editing" alternate={{ label: "Keep “.txt”", onPress: () => {} }} onConfirm={() => {}} onCancel={() => {}} testID="choice-extension" />
      </JudgeDialogStage>
      <JudgeDialogStage>
        <Dialog title="Öffnen mit" description="Wähle eine App für „Bericht.txt“." confirmLabel="Einmal öffnen" cancelLabel="Abbrechen" alternate={{ label: "Immer mit dieser App öffnen", onPress: () => {} }} onConfirm={() => {}} onCancel={() => {}} testID="choice-german" />
      </JudgeDialogStage>
    </JudgeRow>
    <Note>The second choice stands at the left end; Cancel and the default stay together at the right. In a row too narrow for all three it has a line of its own above them.</Note>
  </Preview>
), { group: "Components/Dialog", size: [1400, 420] });

export const DialogLow = entry("Dialog: a low window", () => (
  <Preview>
    <LowStage>
      <Dialog title="Open With" description="Choose an app for “Quarterly Report.txt”." confirmLabel="Open Once" onConfirm={() => {}} onCancel={() => {}} testID="low">
        <Text $tone="secondary">Plain text document</Text>
        <RadioGroup label="App" defaultValue="0" options={["Text Editor", "Files", "Web", "Terminal", "Notes", "Pictures", "Music", "Mail", "Calendar"].map((label, i) => ({ value: String(i), label }))} />
        <Checkbox>Always use this app</Checkbox>
      </Dialog>
    </LowStage>
    <Note>In a window of 680 by 360 the panel keeps 16 pt above and below. The title and the buttons stay in view; what is between them scrolls, and fades where there is more.</Note>
  </Preview>
), { group: "Components/Dialog", size: [728, 480] });
