// T1893, a design round: how the segmented control's selection moves, each form under the other,
// each a real control. "Today" is the library's control; A, B and C are its copy
// (segmentedMotion.tsx).
//
// Knobs (for agents and checks; the controls set the same ones): length, the spring's time;
// chooser, a press or the app; pick, the place the app chooses (-1: the app's own round).
import { useEffect, useState, type FC } from "react";
import { entry, isSnapshot, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { layoutGrid, layoutList, galleryVertical, folder, share, trash } from "@rouge-kit/icons";
import { Column } from "./column.tsx";
import { Row } from "./row.tsx";
import { SegmentedControl, type SegmentOption } from "./segmentedControl.tsx";
import { SegmentedMotion, type SegmentedMotionForm } from "./segmentedMotion.tsx";
import { Toolbar, ToolbarSpace, ToolbarTitle } from "./toolbar.tsx";
import { WindowFrame } from "./windowFrame.tsx";
import type { ControlSize } from "./scale.ts";

//
// Types.
//

type Form = "today" | SegmentedMotionForm;

//
// Constants.
//

const DEFAULTS = {
  length: knob<string>("0.3", ["0.3", "0.2"]),
  chooser: knob<string>("press", ["press", "app"]),
  pick: knob<number>(-1, [-1, 0, 1, 2, 3, 4]),
};

const FORMS: readonly { form: Form; name: string }[] = [
  { form: "today", name: "Today" },
  { form: "slide", name: "A: one pill travels" },
  { form: "stretch", name: "B: it stretches toward where it goes" },
  { form: "fade", name: "C: no travel, a fade" },
];

const TWO = [
  { value: "0", label: "Day" },
  { value: "1", label: "Week" },
];

const UNEQUAL = [
  { value: "0", label: "All" },
  { value: "1", label: "Unread" },
  { value: "2", label: "Recently Added" },
];

const FIVE = [
  { value: "0", label: "Day" },
  { value: "1", label: "Week" },
  { value: "2", label: "Month" },
  { value: "3", label: "Quarter" },
  { value: "4", label: "Year" },
];

const EQUAL = [
  { value: "0", label: "Info" },
  { value: "1", label: "Sharing" },
  { value: "2", label: "Versions" },
];

const VIEWS = [
  { value: "0", label: "Icons", icon: layoutGrid, isIconOnly: true },
  { value: "1", label: "List", icon: layoutList, isIconOnly: true },
  { value: "2", label: "Gallery", icon: galleryVertical, isIconOnly: true },
];

const BOTH = [
  { value: "0", label: "Files", icon: folder },
  { value: "1", label: "Shared", icon: share },
  { value: "2", label: "Trash", icon: trash },
];

const OFF = [
  { value: "0", label: "Draw" },
  { value: "1", label: "Type", isDisabled: true },
  { value: "2", label: "Image" },
];

/** The places the app chooses in turn: next door, the far end, back. */
const ROUND = [0, 1, 4, 3, 0, 2];

//
// Props.
//

interface SampleProps {
  readonly form: Form;
  readonly name: string;
  readonly options: SegmentOption<string>[];
  readonly duration: number;
  /** The place the app chooses; undefined: presses choose. */
  readonly place?: number;
  readonly size?: ControlSize;
  readonly hasEqualSegments?: boolean;
}

interface BlockProps {
  readonly form: Form;
  readonly name: string;
  readonly duration: number;
  readonly place?: number;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-8
  p-6
`;

const Controls = tiwi(Row)`
  items-center
  gap-4
`;

const Blocks = tiwi(Column)`
  gap-2
`;

const Samples = tiwi(Row)`
  items-center
  gap-4
`;

const Heading = tiwi.text`
  text-sm
  font-medium
  text-primary
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

const Equal = tiwi.view`
  flex
  flex-col
  w-[320px]
`;

//
// Component.
//

const Sample: FC<SampleProps> = props => {
  const { form, name, options, duration, place, size, hasEqualSegments } = props;
  const value = place === undefined ? undefined : options[Math.min(place, options.length - 1)]!.value;
  const testID = `${form}-${name}`;

  return form === "today"
    ? <SegmentedControl label={name} options={options} value={value} defaultValue="0" size={size} hasEqualSegments={hasEqualSegments} testID={testID} />
    : <SegmentedMotion form={form} duration={duration} label={name} options={options} value={value} defaultValue="0" size={size} hasEqualSegments={hasEqualSegments} testID={testID} />;
};

const Block: FC<BlockProps> = props => {
  const { form, name, duration, place } = props;
  const common = { form, duration, place };

  return (
    <Blocks testID={`block-${form}`}>
      <Heading>{name}</Heading>
      <WindowFrame
        title={name}
        width={640}
        height={90}
        toolbar={
          <Toolbar label={name}>
            <ToolbarTitle title="Documents" />
            <ToolbarSpace />
            <Sample {...common} name="bar-views" options={VIEWS} />
            <Sample {...common} name="bar-text" options={UNEQUAL} />
          </Toolbar>
        }
      />
      <Samples>
        <Sample {...common} name="two" options={TWO} />
        <Sample {...common} name="unequal" options={UNEQUAL} />
        <Sample {...common} name="five" options={FIVE} />
      </Samples>
      <Samples>
        <Equal>
          <Sample {...common} name="equal" options={EQUAL} hasEqualSegments />
        </Equal>
        <Sample {...common} name="both" options={BOTH} />
        <Sample {...common} name="off" options={OFF} />
      </Samples>
      <Samples>
        <Sample {...common} name="small" options={FIVE} size="small" />
        <Sample {...common} name="large" options={BOTH} size="large" />
        <Sample {...common} name="large-views" options={VIEWS} size="large" />
      </Samples>
    </Blocks>
  );
};

//
// Entries.
//

export const SegmentedSelectionMoves = entry("Segmented control: the selection moves (compare)", () => {
  const { length, chooser, pick } = useKnobs(DEFAULTS);
  const [step, setStep] = useState(0);
  const isApp = chooser === "app";
  useEffect(() => {
    if (!isApp || pick >= 0 || isSnapshot()) return;
    const timer = setInterval(() => setStep((s) => s + 1), 1200);
    return () => clearInterval(timer);
  }, [isApp, pick]);
  const place = pick >= 0 ? pick : isApp ? ROUND[step % ROUND.length] : undefined;

  return (
    <Page>
      <Controls>
        <Caption>Length</Caption>
        <SegmentedControl label="Length" options={[{ value: "0.3", label: "0.3 s" }, { value: "0.2", label: "0.2 s" }]} value={length} size="small" testID="length" onChange={(v) => setKnobs({ length: v })} />
        <Caption>Chosen by</Caption>
        <SegmentedControl label="Chosen by" options={[{ value: "press", label: "Your press" }, { value: "app", label: "The app" }]} value={chooser} size="small" testID="chooser" onChange={(v) => setKnobs({ chooser: v })} />
      </Controls>
      {FORMS.map((f) => <Block key={f.form} form={f.form} name={f.name} duration={Number(length)} place={place} />)}
    </Page>
  );
}, { group: "Components/Segmented control", size: "content" });
