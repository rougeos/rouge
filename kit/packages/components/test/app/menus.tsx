// The menus under test in their own window (test/behaviour.py, the `menus` part): a menu bar, a
// menu with a submenu, a context menu with shortcuts and a submenu, selects of two sizes and at
// the window's top and bottom edges, and a tooltip with a shortcut. Each with a readout of what it
// did, driven with real pointer and keyboard input and read through the inspect interface.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, ContextMenu, Dialog, Menu, MenuBar, Select, Tooltip, usePressable, type MenuEntry } from "../../src/index.ts";

//
// Constants.
//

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
// Rows that can be checked, given shortcuts they must not draw, and a submenu: the check sits at
// the row's end, in the one end column it shares with the chevron (T337).
const VIEW: MenuEntry[] = [
  { group: "Show" },
  { value: "list", label: "As List", shortcut: "Mod+1", isChecked: true },
  { value: "icons", label: "As Icons", shortcut: "Mod+2", isChecked: false },
  { value: "sort", label: "Sort By", submenu: [{ value: "name", label: "Name" }, { value: "date", label: "Date" }] },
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

// A menu in a dialog, for the keyboard (T1756). Its first item cannot be chosen.
const ASKED: MenuEntry[] = [
  { value: "off", label: "Unavailable", isDisabled: true },
  { value: "first", label: "First Choice" },
  { value: "second", label: "Second Choice" },
];

//
// Props.
//

interface OutProps {
  readonly id: string;
  readonly v: unknown;
}

interface TitleProps {
  readonly label: string;
}

//
// Style.
//

const Readout = tiwi.text`
  text-xs
`;

const TitleBox = tiwi.view`
  flex
  flex-row
  items-center
  h-6
  px-2
  rounded-md
  active:bg-fill-2
  open:bg-fill-2
`;

const Page = tiwi.view`
  flex
  flex-col
  w-full
  h-full
  bg-surface-1
`;

const BarRow = tiwi.view`
  flex
  flex-row
  items-center
  h-7
  px-2
  gap-0.5
  bg-surface-2
`;

const Spacer = tiwi.view`
  grow
`;

const Body = tiwi.view`
  flex
  flex-col
  gap-4
  p-6
  grow
`;

const Controls = tiwi.view`
  flex
  flex-row
  gap-3
  items-center
`;

const Edges = tiwi.view`
  flex
  flex-row
  justify-between
`;

const ContextTarget = tiwi.view`
  w-48
  h-16
  bg-fill-2
  rounded-lg
`;

const Readouts = tiwi.view`
  flex
  flex-col
`;

//
// Component.
//

const Out: FC<OutProps> = props => {
  const { id, v } = props;
  return <Readout testID={id} role="status" aria-label={`${id}=${String(v)}`}>{`${id}=${String(v)}`}</Readout>;
};

const Title: FC<TitleProps> = props => {
  const { label } = props;
  const host = usePressable({ label });
  return (
    <TitleBox {...host}>
      <text>{label}</text>
    </TitleBox>
  );
};

const App: FC = () => {
  const [bar, setBar] = useState("");
  const [menu, setMenu] = useState("");
  const [ctx, setCtx] = useState("");
  const [sel, setSel] = useState("medium");
  const [sm, setSm] = useState("medium");
  const [top, setTop] = useState("v8");
  const [bottom, setBottom] = useState("v0");
  const [tri, setTri] = useState("");
  const [isAsking, setIsAsking] = useState(false);
  const [asked, setAsked] = useState("");
  const [answer, setAnswer] = useState("");
  const answered = (v: string) => {
    setAnswer(v);
    setIsAsking(false);
  };
  return (
    <Page>
      <BarRow testID="bar" role="group" aria-label="Menu Bar">
        <MenuBar menus={BAR} onAction={setBar} testID="bar" title={(m) => <Title label={String(m.title)} />} />
        <Spacer />
        <Select testID="top" label="Top" options={MANY} value={top} onChange={setTop} width={120} />
      </BarRow>
      <Body>
        <Controls>
          <Menu testID="menu" label="Actions" entries={EDIT} onAction={setMenu} trigger={<Button>Actions</Button>} />
          <Select testID="sel" label="Size" options={SIZES} value={sel} onChange={setSel} width={110} />
          <Select testID="sm" label="Size, small" options={SIZES} value={sm} onChange={setSm} size="small" width={110} />
          <Tooltip label="New Folder" shortcut="Mod+Shift+N" testID="tip"><Button testID="tip-btn">Hover</Button></Tooltip>
          <Button testID="ask" onPress={() => setIsAsking(true)}>Ask</Button>
        </Controls>
        <Edges>
          <Menu testID="tri" label="Arrange" entries={TRI} onAction={setTri} trigger={<Button>Arrange</Button>} />
          <Menu testID="trie" label="Arrange, end" entries={TRI} onAction={setTri} align="end" trigger={<Button>Arrange at the End</Button>} />
        </Edges>
        <ContextMenu testID="ctx" label="Edit" entries={CTX} onAction={setCtx}>
          <ContextTarget />
        </ContextMenu>
        <Readouts>
          <Out id="out-bar" v={bar} />
          <Out id="out-menu" v={menu} />
          <Out id="out-ctx" v={ctx} />
          <Out id="out-sel" v={sel} />
          <Out id="out-sm" v={sm} />
          <Out id="out-top" v={top} />
          <Out id="out-bottom" v={bottom} />
          <Out id="out-tri" v={tri} />
          <Out id="out-answer" v={answer} />
        </Readouts>
        <Spacer />
        <Select testID="bottom" label="Bottom" options={MANY} value={bottom} onChange={setBottom} width={120} />
      </Body>
      {isAsking ? (
        <Dialog title="Options" testID="ask-dlg" onConfirm={() => answered("confirm")} onCancel={() => answered("cancel")}>
          <Menu testID="asked" label="More" entries={ASKED} onAction={setAsked} trigger={<Button>More</Button>} />
          {/* In the dialog: what is outside a modal is not read. */}
          <Out id="out-asked" v={asked} />
        </Dialog>
      ) : undefined}
    </Page>
  );
};

render(<App />);
