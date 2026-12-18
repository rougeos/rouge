// The menus under test in their own window (test/behaviour.py, the `menus` part): a menu bar, a
// menu with a submenu, a context menu with shortcuts and a submenu, selects of two sizes and at
// the window's top and bottom edges, and a tooltip with a shortcut. Each with a readout of what it
// did, driven with real pointer and keyboard input and read through the inspect interface.
import { useState } from "react";
import { render } from "@rouge-kit/react";
import { Button, ContextMenu, Menu, MenuBar, Select, Tooltip, pressable, useForced, type MenuEntry, type MenuTriggerProps } from "../../src/index.ts";

const FILE: MenuEntry[] = [
  { value: "new", label: "New Window", shortcut: "Mod+N" },
  { value: "open", label: "Open…", shortcut: "Mod+O" },
  { separator: true },
  { value: "close", label: "Close", shortcut: "Mod+W" },
];
const EDIT: MenuEntry[] = [
  { value: "undo", label: "Undo", shortcut: "Mod+Z" },
  { value: "redo", label: "Redo", isDisabled: true },
  { separator: true },
  { value: "copy", label: "Copy", shortcut: "Mod+C" },
  { value: "find", label: "Find", submenu: [{ value: "find-next", label: "Find Next" }, { value: "find-prev", label: "Find Previous" }, { value: "find-sel", label: "Use Selection for Find" }] },
  { value: "spelling", label: "Spelling" },
];
const VIEW: MenuEntry[] = [
  { group: "Show" },
  { value: "list", label: "As List", isChecked: true },
  { value: "icons", label: "As Icons", isChecked: false },
];
const BAR = [{ title: "File", entries: FILE }, { title: "Edit", entries: EDIT }, { title: "View", entries: VIEW }];
const CTX: MenuEntry[] = [
  { value: "cut", label: "Cut", shortcut: "Mod+X" },
  { value: "copy", label: "Copy", shortcut: "Mod+C" },
  { separator: true },
  { value: "case", label: "Transformations", submenu: [{ value: "upper", label: "Make Upper Case" }, { value: "lower", label: "Make Lower Case" }, { value: "title", label: "Capitalize" }] },
  { value: "paste", label: "Paste" },
];
const SIZES = [{ value: "small", label: "Small" }, { value: "medium", label: "Medium" }, { value: "large", label: "Large" }];
// The safe triangle (T141): a submenu on the first row, longer than the menu below it, with a
// nested submenu on its own first row, and rows (one disabled) under it to cross.
const TRI: MenuEntry[] = [
  { value: "align", label: "Align", submenu: [
    { value: "more", label: "More Options", submenu: [
      { value: "m1", label: "First" }, { value: "m2", label: "Second" }, { value: "m3", label: "Third" }, { value: "m4", label: "Fourth" },
    ] },
    { value: "start", label: "Start Edges" }, { value: "center", label: "Centers" }, { value: "end", label: "End Edges" },
    { value: "top", label: "Top Edges" }, { value: "bottom", label: "Bottom Edges" },
  ] },
  { value: "distribute", label: "Distribute", submenu: [{ value: "h", label: "Horizontally" }, { value: "v", label: "Vertically" }] },
  { value: "off", label: "Offline", isDisabled: true },
  { value: "group", label: "Group" },
  { value: "lock", label: "Lock" },
  { value: "hide", label: "Hide" },
];
const MANY = Array.from({ length: 9 }, (_, i) => ({ value: `v${i}`, label: `Option ${i + 1}` }));

function Out({ id, v }: { id: string; v: unknown }) {
  return <text testID={id} role="status" aria-label={`${id}=${String(v)}`} className="text-xs">{`${id}=${String(v)}`}</text>;
}

function Title({ label, t }: { label: string; t: MenuTriggerProps }) {
  return (
    <view className="flex flex-row items-center h-6 px-2 rounded-md active:bg-fill-2 open:bg-fill-2" {...pressable({ ...t, label }, useForced(undefined))}>
      <text>{label}</text>
    </view>
  );
}

function App() {
  const [bar, setBar] = useState("");
  const [menu, setMenu] = useState("");
  const [ctx, setCtx] = useState("");
  const [sel, setSel] = useState("medium");
  const [sm, setSm] = useState("medium");
  const [top, setTop] = useState("v8");
  const [bottom, setBottom] = useState("v0");
  const [tri, setTri] = useState("");
  return (
    <view className="flex flex-col w-full h-full bg-surface-1">
      <view className="flex flex-row items-center h-7 px-2 gap-0.5 bg-surface-2" testID="bar" role="group" aria-label="Menu Bar">
        <MenuBar menus={BAR} onAction={setBar} testID="bar" title={(m, t) => <Title label={m.title} t={t} />} />
        <view className="grow" />
        <Select testID="top" label="Top" options={MANY} value={top} onChange={setTop} width={120} />
      </view>
      <view className="flex flex-col gap-4 p-6 grow">
        <view className="flex flex-row gap-3 items-center">
          <Menu testID="menu" label="Actions" entries={EDIT} onAction={setMenu} trigger={(t) => <Button {...t}>Actions</Button>} />
          <Select testID="sel" label="Size" options={SIZES} value={sel} onChange={setSel} width={110} />
          <Select testID="sm" label="Size, small" options={SIZES} value={sm} onChange={setSm} size="small" width={110} />
          <Tooltip label="New Folder" shortcut="Mod+Shift+N" testID="tip"><Button testID="tip-btn">Hover</Button></Tooltip>
        </view>
        <view className="flex flex-row justify-between">
          <Menu testID="tri" label="Arrange" entries={TRI} onAction={setTri} trigger={(t) => <Button {...t}>Arrange</Button>} />
          <Menu testID="trie" label="Arrange, end" entries={TRI} onAction={setTri} align="end" trigger={(t) => <Button {...t}>Arrange at the End</Button>} />
        </view>
        <ContextMenu testID="ctx" label="Edit" entries={CTX} onAction={setCtx}>
          <view className="w-48 h-16 bg-fill-2 rounded-lg" />
        </ContextMenu>
        <view className="flex flex-col">
          <Out id="out-bar" v={bar} />
          <Out id="out-menu" v={menu} />
          <Out id="out-ctx" v={ctx} />
          <Out id="out-sel" v={sel} />
          <Out id="out-sm" v={sm} />
          <Out id="out-top" v={top} />
          <Out id="out-bottom" v={bottom} />
          <Out id="out-tri" v={tri} />
        </view>
        <view className="grow" />
        <Select testID="bottom" label="Bottom" options={MANY} value={bottom} onChange={setBottom} width={120} />
      </view>
    </view>
  );
}

render(<App />);
