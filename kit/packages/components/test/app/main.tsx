// The controls under test (test/behaviour.py): each control with a readout of what it did, so the
// test drives them with real pointer and keyboard input and reads the result through the inspect
// interface.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { search } from "@rouge-kit/icons";
import { Button, IconButton, Switch, Checkbox, RadioGroup, SegmentedControl, TextInput, TextArea, Slider, WindowFrame, Menu, ContextMenu, Select, Tooltip, Dialog, type MenuEntry } from "../../src/index.ts";

//
// Constants.
//

const MENU: MenuEntry[] = [
  { value: "new", label: "New Folder" },
  { value: "off", label: "Offline", isDisabled: true },
  { value: "rename", label: "Rename" },
  { separator: true },
  { value: "duplicate", label: "Duplicate" },
  { value: "delete", label: "Delete", isDestructive: true },
];
const ARRANGE: MenuEntry[] = [
  { value: "front", label: "Bring to Front" },
  { value: "align", label: "Align", submenu: [
    { value: "start", label: "Start Edges" }, { value: "center", label: "Centers" }, { value: "end", label: "End Edges" },
    { value: "top", label: "Top Edges" }, { value: "bottom", label: "Bottom Edges" },
  ] },
  { value: "distribute", label: "Distribute", submenu: [{ value: "h", label: "Horizontally" }, { value: "v", label: "Vertically" }] },
  { value: "group", label: "Group" },
  { value: "lock", label: "Lock" },
];
const SIZES = [{ value: "small", label: "Small" }, { value: "medium", label: "Medium" }, { value: "large", label: "Large" }];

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

const Readout = tiwi.text`
  text-xs
`;

const Page = tiwi.view`
  flex
  flex-col
  gap-3
  p-6
  bg-surface-1
  w-full
  h-full
`;

const Buttons = tiwi.view`
  flex
  flex-row
  gap-2
  items-center
`;

const Toggles = tiwi.view`
  flex
  flex-row
  gap-4
  items-center
`;

const FieldBox = tiwi.view`
  w-64
`;

const Overlays = tiwi.view`
  flex
  flex-row
  gap-3
  items-center
`;

const ContextTarget = tiwi.view`
  w-24
  h-7
  bg-fill-2
  rounded-lg
`;

const Sliders = tiwi.view`
  flex
  flex-row
  gap-6
  items-center
`;

const SliderBox = tiwi.view`
  w-[218px]
`;

const SmallSliderBox = tiwi.view`
  w-24
`;

const Edges = tiwi.view`
  flex
  flex-row
  items-center
  justify-between
`;

const Column = tiwi.view`
  flex
  flex-col
`;

const StartColumn = tiwi.view`
  flex
  flex-col
  items-start
`;

const Row = tiwi.view`
  flex
  flex-row
`;

//
// Component.
//

const Out: FC<OutProps> = props => {
  const { id, v } = props;
  return <Readout testID={id} role="status" aria-label={`${id}=${String(v)}`}>{`${id}=${String(v)}`}</Readout>;
};

const App: FC = () => {
  const [presses, setPresses] = useState(0);
  const [defaults, setDefaults] = useState(0);
  const [disabled, setDisabled] = useState(0);
  const [icon, setIcon] = useState(0);
  const [sw, setSw] = useState(false);
  const [cb, setCb] = useState(false);
  const [radio, setRadio] = useState("a");
  const [seg, setSeg] = useState("one");
  const [text, setText] = useState("");
  const [submitted, setSubmitted] = useState("");
  const [cancelled, setCancelled] = useState(0);
  const [area, setArea] = useState("");
  const [cancels, setCancels] = useState(0);
  const [closes, setCloses] = useState(0);
  const [refused, setRefused] = useState(0);
  const [zooms, setZooms] = useState(0);
  const [search2, setSearch2] = useState("");
  const [menu, setMenu] = useState("");
  const [sel, setSel] = useState("medium");
  const [selo, setSelo] = useState("medium");
  const [ctx, setCtx] = useState("");
  const [dlg, setDlg] = useState(false);
  const [dlgOut, setDlgOut] = useState("");
  const [sl, setSl] = useState(50);
  const [slEnd, setSlEnd] = useState(0);
  const [tk, setTk] = useState(2);
  const [arr, setArr] = useState("");
  return (
    <Page>
      <Row>
        <WindowFrame testID="win" title="Window" width={300} height={52} onClose={() => setCloses((n) => n + 1)} />
        <WindowFrame
          testID="stays"
          title="Stays"
          isClosable={false}
          isMinimizable={false}
          width={300}
          height={52}
          onClose={() => setRefused((n) => n + 1)}
          onMinimize={() => setRefused((n) => n + 1)}
          onZoom={() => setZooms((n) => n + 1)}
        />
      </Row>
      <Buttons>
        <Button testID="btn" onPress={() => setPresses((n) => n + 1)}>Press Me</Button>
        <Button testID="btn-default" variant="primary" isDefault onPress={() => setDefaults((n) => n + 1)}>Default</Button>
        <Button testID="btn-disabled" isDisabled onPress={() => setDisabled((n) => n + 1)}>Disabled</Button>
        <IconButton testID="icon-btn" icon={search} label="Search" onPress={() => setIcon((n) => n + 1)} />
        <Button testID="btn-cancel" variant="light" isCancel onPress={() => setCancels((n) => n + 1)}>Cancel</Button>
      </Buttons>
      <Toggles>
        <Switch testID="switch" label="Wi-Fi" isChecked={sw} onChange={setSw} />
        <Switch testID="switch-l">Bluetooth</Switch>
        <Checkbox testID="checkbox" isChecked={cb} onChange={setCb}>Remember Me</Checkbox>
        <Checkbox testID="mixed" isMixed>Some</Checkbox>
      </Toggles>
      <RadioGroup testID="radios" label="Size" value={radio} onChange={setRadio} options={[{ value: "a", label: "Small" }, { value: "b", label: "Medium" }, { value: "c", label: "Large" }]} />
      <SegmentedControl testID="segments" label="View" value={seg} onChange={setSeg} options={[{ value: "one", label: "One" }, { value: "two", label: "Two" }, { value: "three", label: "Three" }]} />
      <FieldBox><TextInput testID="field" label="Name" placeholder="Name" value={text} onChange={setText} onSubmit={setSubmitted} onCancel={() => setCancelled((n) => n + 1)} /></FieldBox>
      <FieldBox><TextInput testID="search" label="Search" value={search2} spelling="off" isClearable onChange={setSearch2} /></FieldBox>
      <FieldBox><TextArea testID="area" label="Notes" value={area} onChange={setArea} /></FieldBox>
      <Overlays>
        <Menu testID="menu" label="Actions" entries={MENU} onAction={setMenu} trigger={<Button>Actions</Button>} />
        <Select testID="sel" label="Size" options={SIZES} value={sel} onChange={setSel} width={110} />
        <Select testID="selo" label="Size, small" options={SIZES} value={selo} onChange={setSelo} size="small" width={110} />
        <Tooltip label="Help" testID="tip"><Button testID="tip-btn">Hover</Button></Tooltip>
        <Button testID="dlg-open" onPress={() => setDlg(true)}>Rename…</Button>
        <ContextMenu testID="ctx" label="Edit" entries={[{ value: "cut", label: "Cut" }, { value: "copy", label: "Copy" }]} onAction={setCtx}>
          <ContextTarget />
        </ContextMenu>
      </Overlays>
      <Sliders>
        <SliderBox><Slider testID="slider" label="Volume" min={0} max={100} step={1} value={sl} onChange={setSl} onChangeEnd={() => setSlEnd((n) => n + 1)} /></SliderBox>
        <SliderBox><Slider testID="ticks" label="Level" min={0} max={4} ticks={5} shouldSnapToTicks value={tk} onChange={setTk} /></SliderBox>
        <SmallSliderBox><Slider testID="slider-off" label="Off" isDisabled defaultValue={0.5} /></SmallSliderBox>
      </Sliders>
      <Edges>
        <Menu testID="arr" label="Arrange" entries={ARRANGE} onAction={setArr} trigger={<Button>Arrange</Button>} />
        <Menu testID="arr-edge" label="Arrange, edge" entries={ARRANGE} onAction={setArr} align="end" trigger={<Button>Edge</Button>} />
      </Edges>
      {dlg ? (
        <Dialog testID="dlg" title="Rename" onConfirm={() => { setDlg(false); setDlgOut("confirm"); }} onCancel={() => { setDlg(false); setDlgOut("cancel"); }}>
          <TextInput testID="dlg-field" label="Name" defaultValue="Report" />
        </Dialog>
      ) : null}
      <Column>
        <Out id="out-presses" v={presses} />
        <Out id="out-defaults" v={defaults} />
        <Out id="out-disabled" v={disabled} />
        <Out id="out-icon" v={icon} />
        <Out id="out-switch" v={sw} />
        <Out id="out-checkbox" v={cb} />
        <Out id="out-radio" v={radio} />
        <Out id="out-seg" v={seg} />
        <Out id="out-text" v={text} />
        <Out id="out-submitted" v={submitted} />
        <Out id="out-cancelled" v={cancelled} />
        <Out id="out-area" v={area.length} />
        <Out id="out-cancels" v={cancels} />
        <Row>
          <Out id="out-closes" v={closes} />
          <Out id="out-refused" v={`${refused}+${zooms}`} />
        </Row>
        <Out id="out-search" v={search2} />
        <Out id="out-menu" v={menu} />
        <Out id="out-sel" v={sel} />
        <Out id="out-selo" v={selo} />
        <Out id="out-ctx" v={ctx} />
        <Out id="out-dlg" v={dlgOut} />
        <Out id="out-slider" v={sl} />
        <Out id="out-slider-end" v={slEnd} />
        <Out id="out-ticks" v={tk} />
        <Out id="out-arr" v={arr} />
      </Column>
      <StartColumn>
        <Switch testID="switch-c">Play sounds</Switch>
      </StartColumn>
      <Row>
        <Column>
          <TextInput testID="field-c" label="Report" placeholder="Untitled report" />
        </Column>
      </Row>
    </Page>
  );
};

render(<App />);
