// A dialog's controls and title (test/dialogs.py, T286; components.md, section 13): the same set of
// sized controls, given no size, in a dialog, in a popover beside it, in a popover opened inside
// the dialog, and in the window's content; beside them, each control with its size written out
// (large, regular and small), whose heights the others are measured against. One control in the
// dialog is given an explicit small size, which must win. A second dialog with `size="regular"` holds
// the same (T2953). Each of the two has a popover, a menu and a select's list open inside it, and a
// third pair has a second choice and no default button, not wide. And two dialogs whose titles must be one
// line each: one long enough to wrap at the dialog's width, one short.
import { type FC, type ReactNode } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import * as icons from "@rouge-kit/icons";
import {
  Button, Checkbox, Column, Dialog, IconButton, Menu, Popover, Preview, RadioGroup, Row, SegmentedControl, Select, Slider, Switch,
  TextArea, TextInput, type ControlSize,
} from "../../src/index.ts";

//
// Constants.
//

const OPTIONS = [{ value: "a", label: "Alpha" }, { value: "b", label: "Beta" }];

// Long enough to wrap twice at a dialog's width, were it allowed to.
const LONG_TITLE = "Move “Quarterly Report, Final Version, Reviewed by Finance and Legal.pdf” to the Trash?";

//
// Props.
//

interface FormProps {
  /** Prefixes the dialog's test ids, and those of what opens inside it. */
  readonly id: string;
  /** The dialog's `size`; none given, it is its default. */
  readonly size?: "regular";
  /** Prefixes the test ids of its sized controls. */
  readonly controls: string;
}

interface ChoiceProps {
  readonly id: string;
  readonly size?: "regular";
}

interface ControlsProps {
  /** Prefixes every control's test id. */
  readonly id: string;
  /** Written on every control; none given, each takes the size of where it is. */
  readonly size?: ControlSize;
}

interface StageProps {
  readonly children: ReactNode;
}

//
// Style.
//

const Page = tiwi(Row)`
  items-start
  gap-4
  p-4
  w-full
  h-full
  bg-surface-1
`;

const Side = tiwi(Column)`
  gap-4
`;

const Stack = tiwi(Column)`
  items-start
  gap-2
  w-48
`;

// A dialog draws in place in a preview: over this box.
const StageBox = tiwi.view`
  relative
  w-[560px]
  h-[900px]
`;

const TitleStageBox = tiwi.view`
  relative
  w-[400px]
  h-[180px]
`;

const ChoiceStageBox = tiwi.view`
  relative
  w-[560px]
  h-[200px]
`;

const Twins = tiwi(Row)`
  items-start
  gap-2
`;

const PopoverRoom = tiwi.view`
  h-[520px]
`;

//
// Component.
//

const Controls: FC<ControlsProps> = props => {
  const { id, size } = props;
  return (
    <>
      <Button size={size} testID={`${id}-button`}>Button</Button>
      <IconButton icon={icons.share} label="Share" size={size} testID={`${id}-icon`} />
      <TextInput label="Name" defaultValue="Report" size={size} testID={`${id}-field`} />
      <Select label="Kind" options={OPTIONS} defaultValue="a" size={size} testID={`${id}-select`} />
      <SegmentedControl label="View" options={OPTIONS} defaultValue="a" size={size} testID={`${id}-segments`} />
      <Checkbox size={size} testID={`${id}-check`}>Remember</Checkbox>
      <RadioGroup label="Pick" options={OPTIONS} defaultValue="a" size={size} testID={`${id}-radios`} />
      <Switch size={size} testID={`${id}-switch`}>Wi-Fi</Switch>
      <Slider label="Level" defaultValue={0.5} size={size} testID={`${id}-slider`} />
      <TextArea label="Notes" isGrowing size={size} testID={`${id}-area`} />
    </>
  );
};

// A wide dialog with every sized control, a second choice, and a popover, a menu and a select's list
// open inside it.
const Form: FC<FormProps> = props => {
  const { id, size, controls } = props;
  return (
    <StageBox>
      <Dialog title="New Document" size={size} isWide alternate={{ label: "Import", onPress: () => {} }} onConfirm={() => {}} onCancel={() => {}} testID={id}>
        <Controls id={controls} />
        <TextInput label="Explicit" size="small" testID={`${controls}-explicit`} />
        <Button testID={`${controls}-more`}>More</Button>
        <Popover anchor={`${controls}-more`} label="Inner" side="end" onClose={() => {}} testID={`${id}-inner`}>
          <TextInput label="Inner" testID={`${id}-inner-field`} />
        </Popover>
        <Menu label="Actions" entries={[{ value: "a", label: "Alpha" }]} isInitiallyOpen onAction={() => {}} testID={`${id}-actions-button`} trigger={<Button>Actions</Button>} />
        <Select label="Format" options={OPTIONS} defaultValue="a" isInitiallyOpen testID={`${id}-format`} />
      </Dialog>
    </StageBox>
  );
};

// Not wide, a second choice and no default button.
const Choice: FC<ChoiceProps> = props => {
  const { id, size } = props;
  return (
    <ChoiceStageBox>
      <Dialog title="Pair This Device?" size={size} hasNoDefaultButton alternate={{ label: "Block", onPress: () => {} }} confirmLabel="Pair" onConfirm={() => {}} onCancel={() => {}} testID={id} />
    </ChoiceStageBox>
  );
};

const Stage: FC<StageProps> = props => {
  const { children } = props;
  return <TitleStageBox>{children}</TitleStageBox>;
};

const App: FC = () => {
  return (
    <Preview>
      <Page>
        <Side>
          <Twins>
            <Stack><Controls id="large" size="large" /></Stack>
            <Stack><Controls id="regular" size="regular" /></Stack>
            <Stack><Controls id="small" size="small" /></Stack>
            <Stack><Controls id="window" /></Stack>
          </Twins>
          <Stage><Dialog title={LONG_TITLE} onConfirm={() => {}} onCancel={() => {}} testID="dl-long" /></Stage>
          <Stage><Dialog title="Rename" onConfirm={() => {}} onCancel={() => {}} testID="dl-short" /></Stage>
        </Side>
        <Form id="dlf" controls="dialog" />
        <Form id="drf" controls="dr" size="regular" />
        <Side>
          <Choice id="dln" />
          <Choice id="drn" size="regular" />
        </Side>
        <Stack>
          <Button testID="pop-trigger">Details</Button>
          <Popover anchor="pop-trigger" label="Details" align="start" onClose={() => {}} testID="pop">
            <Controls id="popover" />
          </Popover>
          <PopoverRoom />
        </Stack>
      </Page>
    </Preview>
  );
};

render(<App />);
