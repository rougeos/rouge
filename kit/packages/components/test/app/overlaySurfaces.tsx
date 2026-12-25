// Menus in a surface of their own (test/overlay_surfaces.py, T535's spike): a small window with
// a menu at its bottom right, which leaves the window when it opens in a popup, a button under
// where the menu falls in the window (a press outside must not reach it), and a button the check
// presses through the inspect interface to make the menu's rows longer a moment later, once open.
// For a person to try (T535's preview): a select at the bottom left, and a context menu with a
// submenu over the space between, to open near the window's right and bottom edges. Its
// submenu is its first item, so that the way to it crosses the rows below (the safe triangle);
// Wider makes the submenu's labels longer a moment later, as Longer does the menu's rows. Tick
// counts for a few seconds: whether the window goes on while the system's own menu is open (T624).
// Icons gives the context menu's items icons, and two destructive items after them, the second disabled.
// Cut takes away the space the context menu is on, and so the menu with it.
// With APP_BAR set a menu bar of two titles is at the top left, and with APP_SELECT_INSIDE set the
// button at the bottom right opens a popover with a select in it (T1550).
// With APP_STRIPES set it is instead the window behind (test/popup_blur.py): narrow stripes of red
// and blue, sharp where nothing blurs them. With APP_SCROLL set, the button at the bottom right opens a popover with a
// list that scrolls instead (a menu cannot scroll yet).
import { caseSensitive, clipboardPaste, copy, scissors, trash2 } from "@rouge-kit/icons";
import { useRef, useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, ContextMenu, Menu, MenuBar, Popover, Select, type MenuEntry } from "../../src/index.ts";

//
// Constants.
//

const SHORT: MenuEntry[] = [
  { value: "alpha", label: "Alpha" },
  { value: "bravo", label: "Bravo" },
  { value: "charlie", label: "Charlie" },
  { value: "delta", label: "Delta" },
  { value: "echo", label: "Echo" },
];
// The rows change this long after the press on Longer: the check presses it, then opens the
// menu, so the rows change while the menu is open and with no press meanwhile.
const LONGER_AFTER_MS = 1500;
// The submenu's labels change this long after the press on Wider: past a right-click the check
// makes again (3 s) and the hover that opens the submenu.
const WIDER_AFTER_MS = 4500;
// Stripes a point wide times four, enough to cover the window behind.
const STRIPES = Array.from({ length: 100 }, (_, i) => i);
// The popover's list: more than it shows, so that a flick glides.
const ROWS = Array.from({ length: 200 }, (_, i) => i);
// Tick counts TICKS times, one every TICK_MS.
const TICK_MS = 50;
const TICKS = 80;
const LONG: MenuEntry[] = [
  ...SHORT,
  { value: "foxtrot", label: "Foxtrot" },
  { value: "golf", label: "Golf" },
  { value: "hotel", label: "Hotel" },
  { value: "india", label: "India" },
];

const CLIPBOARD: MenuEntry[] = [
  { value: "cut", label: "Cut", shortcut: "Mod+X" },
  { value: "copy", label: "Copy", shortcut: "Mod+C" },
  { value: "paste", label: "Paste", shortcut: "Mod+V" },
];
const CLIPBOARD_ICONS: MenuEntry[] = [
  { value: "cut", label: "Cut", icon: scissors, shortcut: "Mod+X" },
  { value: "copy", label: "Copy", icon: copy, shortcut: "Mod+C" },
  { value: "paste", label: "Paste", icon: clipboardPaste, shortcut: "Mod+V" },
  { separator: true },
  { value: "delete", label: "Delete", icon: trash2, shortcut: "Mod+Backspace", isDestructive: true },
  { value: "delete-all", label: "Delete All", icon: trash2, isDestructive: true, isDisabled: true },
];
const TRANSFORM: MenuEntry[] = [
  { value: "upper", label: "Make Upper Case" },
  { value: "lower", label: "Make Lower Case" },
  { value: "title", label: "Capitalize" },
];
const TRANSFORM_WIDE: MenuEntry[] = [
  { value: "upper", label: "Make Upper Case, Everywhere in the Document" },
  { value: "lower", label: "Make Lower Case, Everywhere in the Document" },
  { value: "title", label: "Capitalize Every Word of the Selection" },
];

const SIZES = [
  { value: "small", label: "Small" },
  { value: "medium", label: "Medium" },
  { value: "large", label: "Large" },
  { value: "larger", label: "Larger" },
  { value: "largest", label: "Largest" },
];

const BAR = [{ title: "File", entries: [{ value: "file-one", label: "One" }] }, { title: "Edit", entries: [{ value: "edit-one", label: "One of Edit" }, { value: "edit-two", label: "Two of Edit" }] }];

//
// Props.
//

interface OutProps {
  readonly id: string;
  readonly v: unknown;
}

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  justify-between
  w-full
  h-full
  p-3
  bg-surface-1
`;

const Top = tiwi.view`
  flex
  flex-row
  gap-2
`;

const Target = tiwi.view`
  flex
  flex-col
  grow
  items-center
  justify-center
`;

const Hint = tiwi.text`
  text-xs
  text-secondary
`;

const Bottom = tiwi.view`
  flex
  flex-row
  justify-between
`;

const Readout = tiwi.text`
  text-xs
`;

const Scroller = tiwi.scroll`
  h-40
  w-40
`;

const Rows = tiwi.view`
  flex
  flex-col
`;

const Behind = tiwi.view`
  flex
  flex-row
  w-full
  h-full
`;

const Red = tiwi.view`
  w-1
  h-full
  shrink-0
  bg-[#ff0000]
`;

const Blue = tiwi.view`
  w-1
  h-full
  shrink-0
  bg-[#0000ff]
`;

//
// Component.
//

const Out: FC<OutProps> = props => {
  const { id, v } = props;
  return <Readout testID={id} role="status" aria-label={`${id}=${String(v)}`}>{`${id}=${String(v)}`}</Readout>;
};

const App: FC = () => {
  const [picked, setPicked] = useState("none");
  const [presses, setPresses] = useState(0);
  const [isLong, setIsLong] = useState(false);
  const [isWide, setIsWide] = useState(false);
  const [hasIcons, setHasIcons] = useState(false);
  const [isCut, setIsCut] = useState(false);
  const [ticks, setTicks] = useState(0);
  const [inside, setInside] = useState("medium");
  const [isScrollOpen, setIsScrollOpen] = useState(false);
  const timer = useRef<ReturnType<typeof setInterval>>(undefined);
  const tick = () => {
    clearInterval(timer.current);
    let n = 0;
    timer.current = setInterval(() => {
      setTicks((t) => t + 1);
      if (++n === TICKS) clearInterval(timer.current);
    }, TICK_MS);
  };
  const edit: MenuEntry[] = [
    { value: "transform", label: "Transformations", icon: hasIcons ? caseSensitive : undefined, submenu: isWide ? TRANSFORM_WIDE : TRANSFORM },
    { separator: true },
    ...(hasIcons ? CLIPBOARD_ICONS : CLIPBOARD),
  ];
  const onEdit = (value: string): void => {
    setPicked(value);
    setIsCut(value === "cut");
  };
  return (
    <Page>
      <Top>
        {/* Behind is pressed for real, so it comes after the buttons the checks press only through
            the inspect interface: on macOS, a window without its title bar keeps its own three
            buttons over this row's start. */}
        {process.env.APP_BAR ? <MenuBar menus={BAR} testID="bar" title={menu => <Button>{String(menu.title)}</Button>} onAction={setPicked} /> : <>
          <Button testID="longer" onPress={() => setTimeout(() => setIsLong(!isLong), LONGER_AFTER_MS)}>Longer</Button>
          <Button testID="wider" onPress={() => setTimeout(() => setIsWide(!isWide), WIDER_AFTER_MS)}>Wider</Button>
          <Button testID="behind" onPress={() => setPresses(presses + 1)}>Behind</Button>
          <Button testID="icons" onPress={() => setHasIcons(!hasIcons)}>Icons</Button>
        </>}
        <Out id="out-picked" v={picked} />
        <Out id="out-presses" v={presses} />
        {process.env.APP_SELECT_INSIDE && <Out id="out-inside" v={inside} />}
      </Top>
      {!isCut && (
        <ContextMenu label="Edit" entries={edit} onAction={onEdit} shouldFill testID="edge-context">
          <Target>
            <Hint>Right-click near an edge</Hint>
          </Target>
        </ContextMenu>
      )}
      <Bottom>
        <Select label="Size" options={SIZES} defaultValue="medium" width={120} onChange={setPicked} testID="edge-select" />
        <Button testID="tick" onPress={tick}>Tick</Button>
        <Out id="out-ticks" v={ticks} />
        {process.env.APP_SCROLL || process.env.APP_SELECT_INSIDE ? <Button testID="edge" onPress={() => setIsScrollOpen(true)}>Edge</Button> : <Menu testID="edge" label="Edge" entries={isLong ? LONG : SHORT} onAction={setPicked} trigger={<Button>Edge</Button>} />}
        {isScrollOpen && (
          <Popover label="Rows" anchor="edge" onClose={() => setIsScrollOpen(false)}>
            {process.env.APP_SELECT_INSIDE ? <Select label="Inside" options={SIZES} defaultValue="medium" width={120} onChange={setInside} testID="inside" /> : <Scroller>
              <Rows testID="rows">
                {ROWS.map((i) => <Readout key={i}>{`Row ${i}`}</Readout>)}
              </Rows>
            </Scroller>}
          </Popover>
        )}
      </Bottom>
    </Page>
  );
};

const Stripes: FC = () => (
  <Behind>
    {STRIPES.flatMap((i) => [<Red key={`r${i}`} />, <Blue key={`b${i}`} />])}
  </Behind>
);

render(process.env.APP_STRIPES ? <Stripes /> : <App />);
