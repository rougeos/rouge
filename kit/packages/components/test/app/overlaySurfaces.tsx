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
// With APP_STRIPES set it is instead the window behind (test/popup_blur.py): narrow stripes of red
// and blue, sharp where nothing blurs them. With APP_SCROLL set, the button at the bottom right opens a popover with a
// list that scrolls instead (a menu cannot scroll yet). With APP_FIELD set, it opens a popover with
// text fields: one there at once, a secure one that arrives a moment later, and some in the rows
// of what scrolls (T2043). Bare opens a popover with no field, to time the other against; Outer
// one that closes as the focus leaves it, from which Inner, as it closes, opens a second popover with a field.
// Plain opens one whose two fields ask for no focus. The window has a field of its own. Buttons and
// Listed open one each whose first focus is a button, and a list; Rowed one with a field in each row
// of a virtualised list.
import { caseSensitive, clipboardPaste, copy, scissors, trash2 } from "@rouge-kit/icons";
import { useEffect, useRef, useState, type FC } from "react";
import { HostNode, native, render, usePassword, VirtualList } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, ContextMenu, Menu, Popover, Select, TextInput, List, type MenuEntry } from "../../src/index.ts";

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
// The second field of APP_FIELD's popover is there this long after the press that opens it.
const LATE_AFTER_MS = 2000;
const FIELD_ROWS = [0, 1, 2];
const LISTED = [{ id: "a", title: "Ash" }, { id: "b", title: "Birch" }];
const SECRET = "b".repeat(20);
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

const FocusArea = tiwi.view`
  flex
  flex-col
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

const Tall = tiwi.view`
  h-32
  w-48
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
  const [isScrollOpen, setIsScrollOpen] = useState(false);
  const [isFieldOpen, setIsFieldOpen] = useState(false);
  const [isLate, setIsLate] = useState(false);
  const [typed, setTyped] = useState("");
  const [isBareOpen, setIsBareOpen] = useState(false);
  const [isOuterOpen, setIsOuterOpen] = useState(false);
  const [isInnerOpen, setIsInnerOpen] = useState(false);
  const [inner, setInner] = useState("");
  const [told, setTold] = useState("");
  const [isPlainOpen, setIsPlainOpen] = useState(false);
  const [plain, setPlain] = useState("");
  const [windowTyped, setWindowTyped] = useState("");
  const [isButtonsOpen, setIsButtonsOpen] = useState(false);
  const [buttonsTold, setButtonsTold] = useState("");
  const [isListedOpen, setIsListedOpen] = useState(false);
  const [isRowedOpen, setIsRowedOpen] = useState(false);
  const [rowed, setRowed] = useState("");
  const [listedTold, setListedTold] = useState("");
  const [innerTold, setInnerTold] = useState("");
  const asked = usePassword();
  // What the app asks of the Asking popover: the focus as it opens, later, and as it closes.
  const [isAskingOpen, setIsAskingOpen] = useState(false);
  const [isArriving, setIsArriving] = useState(false);
  const [asking, setAsking] = useState("");
  const [found, setFound] = useState("unasked");
  const early = usePassword();
  const third = useRef<HostNode>(null);
  useEffect(() => {
    if (isAskingOpen) early.focus();
  }, [isAskingOpen]);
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
  const openFields = (): void => {
    setTold("");
    setIsFieldOpen(true);
    setTimeout(() => setIsLate(true), LATE_AFTER_MS);
  };
  return (
    <Page>
      <Top>
        {/* Behind is pressed for real, so it comes after the buttons the checks press only through
            the inspect interface: on macOS, a window without its title bar keeps its own three
            buttons over this row's start. */}
        <Button testID="longer" onPress={() => setTimeout(() => setIsLong(!isLong), LONGER_AFTER_MS)}>Longer</Button>
        <Button testID="wider" onPress={() => setTimeout(() => setIsWide(!isWide), WIDER_AFTER_MS)}>Wider</Button>
        <Button testID="behind" onPress={() => setPresses(presses + 1)}>Behind</Button>
        <Button testID="icons" onPress={() => setHasIcons(!hasIcons)}>Icons</Button>
        <Out id="out-picked" v={picked} />
        <Out id="out-presses" v={presses} />
      </Top>
      {process.env.APP_FIELD && (
        <Top>
          <Button testID="bare" onPress={() => setIsBareOpen(true)}>Bare</Button>
          <Button testID="outer" onPress={() => setIsOuterOpen(true)}>Outer</Button>
          <Button testID="plain" onPress={() => setIsPlainOpen(true)}>Plain</Button>
          <Out id="out-window" v={windowTyped} />
        </Top>
      )}
      {process.env.APP_FIELD && (
        <Top>
          <Button testID="buttons" onPress={() => setIsButtonsOpen(true)}>Buttons</Button>
          <Button testID="listed" onPress={() => setIsListedOpen(true)}>Listed</Button>
          <Button testID="rowed" onPress={() => setIsRowedOpen(true)}>Rowed</Button>
          <Button testID="asking" onPress={() => setIsAskingOpen(true)}>Asking</Button>
          <Button testID="arriving" onPress={() => { setIsLate(false); setAsking(""); setIsArriving(true); }}>Arriving</Button>
        </Top>
      )}
      {process.env.APP_FIELD && <TextInput label="Window" testID="field-window" spelling="off" onChange={setWindowTyped} />}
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
        {process.env.APP_FIELD ? (
          <Button testID="edge" onPress={openFields}>Edge</Button>
        ) : process.env.APP_SCROLL ? (
          <Button testID="edge" onPress={() => setIsScrollOpen(true)}>Edge</Button>
        ) : (
          <Menu testID="edge" label="Edge" entries={isLong ? LONG : SHORT} onAction={setPicked} trigger={<Button>Edge</Button>} />
        )}
        {isFieldOpen && (
          <Popover label="Fields" anchor="edge" onClose={() => setIsFieldOpen(false)}>
            {/* Inside: what is outside a popover is not in the tree while it is open. */}
            <Out id="out-typed" v={typed} />
            {/* What the app is told of the first field's focus: + as it takes it, - as it loses it. */}
            <Out id="out-told" v={told} />
            <FocusArea onFocusWithin={(isWithin) => setTold((before) => before + (isWithin ? "+" : "-"))}>
              <TextInput label="Name" testID="field-first" shouldAutoFocus spelling="off" onChange={setTyped} />
            </FocusArea>
            {/* What is typed here is never shown: only whether it is what the check types. */}
            {isLate && <TextInput label="Secret" isSecure testID="field-late" onChange={(v) => setTyped(`secret:${v.length}:${v === SECRET}`)} />}
            <Scroller>
              <Rows>
                {FIELD_ROWS.map((i) => <TextInput key={i} label={`Row ${i}`} testID={`field-row-${i}`} spelling="off" onChange={setTyped} />)}
              </Rows>
            </Scroller>
            {/* Asked for by the app, as `Tx::focus` does. */}
            <Button testID="focus-asked" onPress={() => asked.focus()}>Ask</Button>
            <TextInput label="Asked" isSecure password={asked} testID="field-asked" />
            <Out id="out-asked" v={asked.isEmpty ? "empty" : "some"} />
          </Popover>
        )}
        {isPlainOpen && (
          <Popover label="Plain" anchor="plain" onClose={() => setIsPlainOpen(false)}>
            <Out id="out-plain" v={plain} />
            <TextInput label="One" testID="field-one" spelling="off" onChange={(v) => setPlain(`one:${v}`)} />
            <TextInput label="Two" testID="field-two" spelling="off" onChange={(v) => setPlain(`two:${v}`)} />
          </Popover>
        )}
        {isButtonsOpen && (
          <Popover label="Buttons" anchor="buttons" onClose={() => setIsButtonsOpen(false)}>
            <Out id="out-buttons-told" v={buttonsTold} />
            <FocusArea onFocusWithin={(isWithin) => setButtonsTold((before) => before + (isWithin ? "+" : "-"))}>
              <Button testID="in-buttons">In</Button>
            </FocusArea>
          </Popover>
        )}
        {isListedOpen && (
          <Popover label="Listed" anchor="listed" onClose={() => setIsListedOpen(false)}>
            <Out id="out-listed-told" v={listedTold} />
            <FocusArea onFocusWithin={(isWithin) => setListedTold((before) => before + (isWithin ? "+" : "-"))}>
              {/* A list takes its height from what is around it, and one of no height no focus. */}
              <Tall>
                <List testID="listed-list" label="Trees" items={LISTED} shouldAutoFocus />
              </Tall>
            </FocusArea>
          </Popover>
        )}
        {isAskingOpen && (
          <Popover label="Asking" anchor="asking" onClose={() => setIsAskingOpen(false)}>
            <Out id="out-asking" v={asking} />
            <Out id="out-early" v={early.isEmpty ? "empty" : "some"} />
            <Out id="out-found" v={found} />
            <TextInput label="First" testID="asking-first" shouldAutoFocus spelling="off" onChange={(v) => setAsking(`first:${v}`)} />
            <TextInput label="Early" isSecure password={early} testID="asking-early" />
            <FocusArea ref={third}>
              <TextInput label="Third" testID="asking-third" spelling="off" onChange={(v) => setAsking(`third:${v}`)} />
            </FocusArea>
            <Button testID="ask-third" onPress={() => void native.focusFirst(third).then((is) => setFound(String(is)))}>Third</Button>
            {/* Asked in the same handler that closes the popover. */}
            <Button testID="ask-closing" onPress={() => { early.focus(); setIsAskingOpen(false); }}>Close</Button>
          </Popover>
        )}
        {isArriving && (
          <Popover label="Arriving" anchor="asking" onClose={() => setIsArriving(false)}>
            <Out id="out-arrived" v={asking} />
            {/* What has the focus goes as the field arrives: nothing has it then. */}
            {isLate
              ? <TextInput label="Arrived" testID="arrived" shouldAutoFocus spelling="off" onChange={(v) => setAsking(`arrived:${v}`)} />
              : <TextInput key="before" label="Before" testID="before" shouldAutoFocus spelling="off" onSubmit={() => setIsLate(true)} />}
          </Popover>
        )}
        {isRowedOpen && (
          <Popover label="Rowed" anchor="rowed" onClose={() => setIsRowedOpen(false)}>
            <Out id="out-rowed" v={rowed} />
            <Tall>
              <VirtualList items={FIELD_ROWS} rowHeight={32} getKey={(i) => i} renderRow={(i) => (
                <TextInput label={`In row ${i}`} testID={`field-inrow-${i}`} spelling="off" onChange={(v) => setRowed(`${i}:${v}`)} />
              )} />
            </Tall>
          </Popover>
        )}
        {isBareOpen && (
          <Popover label="Bare" anchor="bare" onClose={() => setIsBareOpen(false)}>
            <Readout>Bare</Readout>
          </Popover>
        )}
        {isOuterOpen && (
          <Popover label="Outer" anchor="outer" onClose={() => setIsOuterOpen(false)}>
            <FocusArea onFocusWithin={(isWithin) => !isWithin && setIsOuterOpen(false)}>
              <TextInput label="Outer" testID="field-outer" shouldAutoFocus spelling="off" />
              {/* It leaves as the other opens: in a surface of its own it does not lose its focus to another
                  popover, which would not get the keyboard while this one holds it. */}
              <Button testID="open-inner" onPress={() => { setIsOuterOpen(false); setIsInnerOpen(true); }}>Inner</Button>
            </FocusArea>
          </Popover>
        )}
        {isInnerOpen && (
          <Popover label="Inner" anchor="edge" onClose={() => setIsInnerOpen(false)}>
            <Out id="out-inner" v={inner} />
            <Out id="out-inner-told" v={innerTold} />
            <FocusArea onFocusWithin={(isWithin) => setInnerTold((before) => before + (isWithin ? "+" : "-"))}>
              <TextInput label="Inner" testID="field-inner" shouldAutoFocus spelling="off" onChange={setInner} />
            </FocusArea>
          </Popover>
        )}
        {isScrollOpen && (
          <Popover label="Rows" anchor="edge" onClose={() => setIsScrollOpen(false)}>
            <Scroller>
              <Rows testID="rows">
                {ROWS.map((i) => <Readout key={i}>{`Row ${i}`}</Readout>)}
              </Rows>
            </Scroller>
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
