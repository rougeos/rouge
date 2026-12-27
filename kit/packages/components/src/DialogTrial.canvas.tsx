// T1612: the line height of a dialog's description and the gaps that go with it, on a window, for
// the owner to choose. Goes, with dialog-trial.ts, once they have.
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Dialog } from "./dialog.tsx";
import { DialogTrialContext, type DialogTrial } from "./dialog-trial.ts";
import { Preview } from "./preview.tsx";
import { RadioGroup } from "./radioGroup.tsx";
import { SegmentedControl } from "./segmentedControl.tsx";
import { WindowContent } from "./windowContent.tsx";
import { WindowFrame } from "./windowFrame.tsx";

//
// Types.
//

type Kind = "short" | "warning" | "choices" | "long";

//
// Constants.
//

const OPTIONS: readonly DialogTrial[] = [
  { line: 16, above: 8, between: 12, below: 16 },
  { line: 18, above: 10, between: 14, below: 18 },
  { line: 19, above: 10, between: 14, below: 18 },
  { line: 20, above: 10, between: 16, below: 20 },
];

const HEIGHTS: Record<Kind, number> = { short: 160, warning: 240, choices: 290, long: 250 };

const APPS = [
  { value: "sketchbook", label: "Sketchbook" },
  { value: "plans", label: "Floor Planner" },
  { value: "preview", label: "Preview" },
];

const WARNING = "These files belong to Sketchbook, which reads and writes them itself. Changing, moving or deleting one by hand can stop it from opening, or lose your drawings.";

const TERMS = "Harbor Sync keeps a copy of the folders you choose on every computer signed in to your account. A change made on one is sent to the others as soon as they are reachable. Files removed here are removed everywhere, and are kept for thirty days in case you want them back. When two computers change the same file, both versions are kept and the older one is renamed. Large files are sent while the computer is on power and on a network without a data limit. You can pause syncing at any time, choose other folders, or sign out, which leaves your files where they are. Harbor Sync never reads what is in your files to show you anything else.";

//
// Props.
//

interface SampleProps {
  readonly kind: Kind;
  readonly testID: string;
}

interface StageProps {
  readonly kind: Kind;
  readonly testID: string;
}

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  gap-3
  p-4
`;

const Line = tiwi.view`
  flex
  flex-row
  gap-3
`;

const Caption = tiwi.text`
  w-[400px]
  text-xs
  text-secondary
`;

const Desk = tiwi.view`
  relative
  w-[400px]
`;

const Over = tiwi.view`
  absolute
  inset-0
  rounded-window
  corner-continuous
  overflow-hidden
`;

//
// Component.
//

const Sample: FC<SampleProps> = props => {
  const { kind, testID } = props;
  const none = () => {};
  if (kind === "short") return <Dialog title="Move to Trash?" description="“Harbor.jpg” will be moved to the Trash." confirmLabel="Move to Trash" isDestructive testID={testID} onConfirm={none} onCancel={none} />;
  if (kind === "warning") return <Dialog title="Open App Data?" description={WARNING} confirmLabel="Open Anyway" isDestructive testID={testID} onConfirm={none} onCancel={none} />;
  if (kind === "long") return <Dialog title="Turn On Harbor Sync?" description={TERMS} confirmLabel="Turn On" testID={testID} onConfirm={none} onCancel={none} />;
  return (
    <Dialog title="Open With" description="Choose an app for “Kitchen.plan”." confirmLabel="Open" testID={testID} onConfirm={none} onCancel={none}>
      <RadioGroup label="Apps" options={APPS} defaultValue="plans" />
    </Dialog>
  );
};

const Stage: FC<StageProps> = props => {
  const { kind, testID } = props;
  return (
    <Desk style={{ h: HEIGHTS[kind] }}>
      <WindowFrame title="Files" layout="unified" width={400} height={HEIGHTS[kind]}>
        <WindowContent isAlone />
      </WindowFrame>
      <Over>
        <Preview>
          <Sample kind={kind} testID={testID} />
        </Preview>
      </Over>
    </Desk>
  );
};

const Compare: FC = () => {
  const [shown, setShown] = useState("all");
  const options = OPTIONS.filter(o => shown === "all" || shown === String(o.line));

  return (
    <Page>
      <SegmentedControl
        label="Line height"
        options={[{ value: "all", label: "Side by Side" }, ...OPTIONS.map(o => ({ value: String(o.line), label: o.line === 16 ? "16 (13 as it comes)" : String(o.line) }))]}
        value={shown}
        onChange={setShown}
        testID="line"
      />
      <Line>
        {options.map(o => <Caption key={o.line}>{`${o.line === 16 ? "13 as it comes: line 16" : `Line ${o.line}`}, ${o.above} under the title, ${o.below} above the buttons`}</Caption>)}
      </Line>
      {(Object.keys(HEIGHTS) as Kind[]).map(kind => (
        <Line key={kind}>
          {options.map(o => (
            <DialogTrialContext.Provider key={o.line} value={o}>
              <Stage kind={kind} testID={`${kind}-${o.line}`} />
            </DialogTrialContext.Provider>
          ))}
        </Line>
      ))}
    </Page>
  );
};

//
// Entries.
//

export const DialogLineHeight = entry("Dialog: line height (compare)", () => <Compare />, { group: "Components/Dialog", size: "content", background: "sunken" });
