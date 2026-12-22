// What closes when the window stops being the focused one (test/focus_dismiss.py, T560): a menu,
// a popover, a select and a context menu, each opened by the check; a dialog, which stays, with a
// select inside it, which closes; a button whose presses are counted, so that the check can see
// that nothing else was pressed; and a mark whose width follows the window's activation
// (`inactive:`), which the check reads from the inspect tree.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, ContextMenu, Dialog, Menu, Popover, Select, type MenuEntry } from "../../src/index.ts";

//
// Constants.
//

const ENTRIES: MenuEntry[] = [
  { value: "one", label: "One" },
  { value: "two", label: "Two" },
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

const Page = tiwi.view`
  flex
  flex-col
  w-full
  h-full
  gap-3
  p-4
  bg-surface-1
`;

const Controls = tiwi.view`
  flex
  flex-row
  flex-wrap
  gap-3
  items-center
`;

const ContextTarget = tiwi.view`
  w-32
  h-10
  bg-fill-2
  rounded-lg
`;

// 8 points wide while the window is active, 24 while it is not.
const Activation = tiwi.view`
  w-2
  h-2
  inactive:w-6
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
  const [inner, setInner] = useState("medium");
  const [isPopoverOpen, setIsPopoverOpen] = useState(false);
  const [isDialogOpen, setIsDialogOpen] = useState(false);
  const [presses, setPresses] = useState(0);
  const [dialogEnd, setDialogEnd] = useState("");
  return (
    <Page>
      <Controls>
        <Menu testID="menu" label="Actions" entries={ENTRIES} onAction={setPicked} trigger={<Button>Actions</Button>} />
        <Button testID="pop-trigger" onPress={() => setIsPopoverOpen(true)}>Details</Button>
        <Select testID="sel" label="Size" options={SIZES} value={size} onChange={setSize} width={110} />
        <Button testID="dialog-open" onPress={() => setIsDialogOpen(true)}>Dialog</Button>
        <Button testID="count" onPress={() => setPresses(n => n + 1)}>Count</Button>
        <Activation testID="activation" />
      </Controls>
      <ContextMenu testID="ctx" label="Edit" entries={ENTRIES} onAction={setPicked}>
        <ContextTarget testID="ctx-target" />
      </ContextMenu>
      {isPopoverOpen ? (
        <Popover anchor="pop-trigger" label="Details" onClose={() => setIsPopoverOpen(false)} testID="pop">
          <Readout>Details</Readout>
        </Popover>
      ) : undefined}
      {isDialogOpen ? (
        <Dialog title="Rename" onConfirm={() => { setDialogEnd("confirm"); setIsDialogOpen(false); }} onCancel={() => { setDialogEnd("cancel"); setIsDialogOpen(false); }} testID="dlg">
          <Select testID="inner" label="Size" options={SIZES} value={inner} onChange={setInner} width={110} />
        </Dialog>
      ) : undefined}
      <Out id="out-picked" v={picked} />
      <Out id="out-size" v={size} />
      <Out id="out-presses" v={presses} />
      <Out id="out-dialog" v={dialogEnd} />
    </Page>
  );
};

render(<App />);
