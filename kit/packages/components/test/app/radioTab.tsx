// Where Tab enters a group of options, and arrow keys pressed faster than the app answers
// (test/radio_tab.py, T915): groups with an option chosen, with none, and with a disabled one
// chosen, between two buttons. "Change" chooses other options as an app does by itself. The last
// group's app takes ANSWER_MS to accept a choice, as one that asks a service first.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, RadioGroup, SegmentedControl } from "../../src/index.ts";

//
// Constants.
//

const ANSWER_MS = 500;
const LETTERS = ["a", "b", "c", "d", "e", "f"].map((value) => ({ value, label: `Option ${value}` }));
const SEGMENTS = LETTERS.slice(0, 4);
const FIRST_OFF = SEGMENTS.map((o) => ({ ...o, isDisabled: o.value === "c" }));

//
// Style.
//

const Page = tiwi(Column)`
  items-start
  gap-2
  p-4
  w-full
  h-full
  bg-surface-1
`;

// Read by the check only.
const Asked = tiwi.view`
  w-0
  h-0
`;

//
// Component.
//

const App: FC = () => {
  const [radio, setRadio] = useState("c");
  const [segment, setSegment] = useState("c");
  const [slow, setSlow] = useState("a");
  const [asked, setAsked] = useState("");

  const change = () => {
    setRadio("e");
    setSegment("b");
  };
  const ask = (value: string) => {
    setAsked((before) => before + value);
    setTimeout(() => setSlow(value), ANSWER_MS);
  };

  return (
    <Page>
      <Button testID="change" onPress={change}>Change</Button>
      <RadioGroup label="Radio" options={LETTERS} value={radio} onChange={setRadio} testID="radio" />
      <SegmentedControl label="Segments" options={SEGMENTS} value={segment} onChange={setSegment} testID="segment" />
      <RadioGroup label="None" options={SEGMENTS} testID="none" />
      <RadioGroup label="Off" options={FIRST_OFF} defaultValue="c" testID="off" />
      <Button testID="end">End</Button>
      <RadioGroup label="Slow" options={LETTERS} value={slow} onChange={ask} testID="slow" />
      <Asked role="status" aria-label={`out-asked=${asked}`} testID="out-asked" />
    </Page>
  );
};

render(<App />);
