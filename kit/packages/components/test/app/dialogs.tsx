// A dialog's controls and title (test/dialogs.py, T286; components.md, section 13): the same set of
// sized controls, given no size, in a dialog, in a popover beside it, in a popover opened inside
// the dialog, and in the window's content; beside them, each control with its size written out
// (large, regular and small), whose heights the others are measured against. One control in the
// dialog is given an explicit small size, which must win. And two dialogs whose titles must be one
// line each: one long enough to wrap at the dialog's width, one short.
import { type FC, type ReactNode } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import * as icons from "@rouge-kit/icons";
import {
  Button, Checkbox, Column, Dialog, IconButton, Popover, Preview, RadioGroup, Row, SegmentedControl, Select, Slider, Switch,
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
  h-[680px]
`;

const TitleStageBox = tiwi.view`
  relative
  w-[400px]
  h-[180px]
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
        <StageBox>
          <Dialog title="New Document" isWide onConfirm={() => {}} onCancel={() => {}} testID="dlf">
            <Controls id="dialog" />
            <TextInput label="Explicit" size="small" testID="dialog-explicit" />
            <Button testID="dialog-more">More</Button>
            <Popover anchor="dialog-more" label="Inner" side="end" onClose={() => {}} testID="inner">
              <TextInput label="Inner" testID="inner-field" />
            </Popover>
          </Dialog>
        </StageBox>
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
