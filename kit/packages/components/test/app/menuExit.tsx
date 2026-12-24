// How a closed menu leaves (test/menu_exit.py, T760): a menu bar, a menu whose list opens over a
// button that counts its presses, a select, a popover, a context menu over an area with a text
// field beside it, and a menu whose choice opens a dialog. Below them, the layer's own rule with
// plain overlays whose fade is slow enough to take a picture of: a red one that leaves as a blue
// one opens over part of it, in the same batch or in the one after, and one that goes with the line
// it is in.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, ContextMenu, Dialog, Menu, MenuBar, Popover, Select, TextInput, type MenuEntry } from "../../src/index.ts";

//
// Constants.
//

const ENTRIES: MenuEntry[] = [
  { value: "one", label: "One" },
  { value: "two", label: "Two" },
  { value: "three", label: "Three" },
  { value: "more", label: "More", submenu: [{ value: "inner", label: "Inner" }, { value: "other", label: "Other" }] },
];
const MENUS = [
  { title: "File", entries: ENTRIES },
  { title: "Edit", entries: ENTRIES },
];
/** A fade slow enough for a picture in the middle of it. */
const SLOW = { motion: { d: 2, b: 0 } };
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

const Page = tiwi.view`
  relative
  flex
  flex-col
  w-full
  h-full
  gap-3
  p-4
  bg-surface-1
`;

const Line = tiwi.view`
  flex
  flex-row
  gap-3
  items-center
`;

// The menu's list opens over what is under its trigger. The select is here and not in the first
// line, where the window's top edge would hold its list in place whichever row is chosen.
const Under = tiwi.view`
  flex
  flex-row
  items-start
  gap-3
  h-32
`;

const Target = tiwi.view`
  w-64
  h-28
  bg-fill-2
`;

const Anchor = tiwi.view`
  absolute
  top-[300px]
  start-[40px]
  size-0
`;

const Leaving = tiwi.view`
  w-32
  h-32
  bg-[#ff0000]
  exit-fade
`;

// Laid out by its own style, as a dialog is, over a corner of the red one.
const Opening = tiwi.view`
  absolute
  top-[300px]
  start-[40px]
  w-16
  h-16
  bg-[#0000ff]
`;

const Readout = tiwi.text`
  text-xs
`;

//
// Component.
//

const Out: FC<OutProps> = props => {
  const { id, v } = props;
  return <Readout testID={id} role="status" aria-label={`${id}=${String(v)}`}>{`${id}=${String(v)}`}</Readout>;
};

const App: FC = () => {
  const [picked, setPicked] = useState("");
  const [size, setSize] = useState("medium");
  const [name, setName] = useState("");
  const [presses, setPresses] = useState(0);
  const [isPopoverOpen, setIsPopoverOpen] = useState(false);
  const [isAsking, setIsAsking] = useState(false);
  const [plain, setPlain] = useState("");
  return (
    <Page>
      <Line>
        <MenuBar testID="bar" menus={MENUS} onAction={setPicked} title={m => <Button variant="light">{String(m.title)}</Button>} />
        <Menu testID="ask" label="Ask" entries={ENTRIES} onAction={() => setIsAsking(true)} trigger={<Button>Ask</Button>} />
        <Button testID="pop-trigger" onPress={() => setIsPopoverOpen(true)}>Details</Button>
        <Button testID="plain-old" onPress={() => setPlain("old")}>Old</Button>
        <Button testID="plain-new" onPress={() => setPlain("new")}>New</Button>
        <Button testID="plain-page" onPress={() => setPlain("page")}>Page</Button>
        <Button testID="plain-none" onPress={() => setPlain("")}>None</Button>
      </Line>
      <Menu testID="menu" label="Actions" entries={ENTRIES} onAction={setPicked} trigger={<Button>Actions</Button>} />
      <Under>
        <Button testID="count" onPress={() => setPresses(n => n + 1)}>Count</Button>
        <ContextMenu testID="ctx" label="Edit" entries={ENTRIES} onAction={setPicked}>
          <Target testID="ctx-target" />
        </ContextMenu>
        <TextInput testID="name" label="Name" value={name} onChange={setName} />
        <Select testID="sel" label="Size" options={SIZES} value={size} onChange={setSize} width={110} />
      </Under>
      {isPopoverOpen ? (
        <Popover anchor="pop-trigger" label="Details" onClose={() => setIsPopoverOpen(false)} testID="pop">
          <Readout>Details</Readout>
        </Popover>
      ) : undefined}
      {isAsking ? <Dialog title="Rename" onConfirm={() => setIsAsking(false)} onCancel={() => setIsAsking(false)} testID="dlg" /> : undefined}
      <Anchor testID="plain-at" />
      {plain === "old" ? <Leaving testID="plain-red" role="group" aria-label="Old" style={SLOW} overlay={{ anchor: "plain-at", side: "bottom", align: "start", gap: 0 }} /> : undefined}
      {plain === "page" ? (
        <Line testID="plain-line">
          <Leaving testID="plain-paged" role="group" aria-label="Paged" style={SLOW} overlay={{ anchor: "plain-at", side: "bottom", align: "start", gap: 0 }} />
        </Line>
      ) : undefined}
      {plain === "new" ? <Opening testID="plain-blue" role="group" aria-label="New" overlay={{}} /> : undefined}
      <Out id="out-picked" v={picked} />
      <Out id="out-size" v={size} />
      <Out id="out-name" v={name} />
      <Out id="out-presses" v={presses} />
    </Page>
  );
};

render(<App />);
