// Two presses back to back (test/back_to_back.py; T440, T444): the first enables the control the
// second lands on, as the screen corners prototype's corner enables its top bar. The bar is
// disabled while the corner is square. The answer control makes the app answer a new corner at
// once, or after 150 ms of work on its thread, so that the time between a press and the app's
// answer is long enough to be met every time. The slow field's change handler works for 30 ms
// before it answers, for typing against a slow app (test/held_typing.py; T444).
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { SegmentedControl, TextInput } from "../../src/index.ts";

//
// Constants.
//

type Corner = "square" | "round" | "rounder";
type Bar = "a" | "b" | "c";
type Answer = "fast" | "slow";

const CORNERS: { value: Corner; label: string }[] = [
  { value: "square", label: "Square" },
  { value: "round", label: "Round" },
  { value: "rounder", label: "Rounder" },
];

const BARS: { value: Bar; label: string }[] = [
  { value: "a", label: "A" },
  { value: "b", label: "B" },
  { value: "c", label: "C" },
];

const ANSWERS: { value: Answer; label: string }[] = [
  { value: "fast", label: "At once" },
  { value: "slow", label: "After 150 ms" },
];

const SLOW_MS = 150;
const SLOW_FIELD_MS = 30;

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  items-start
  gap-4
  p-4
  w-full
  h-full
  bg-surface-1
`;

//
// Component.
//

const App: FC = () => {
  const [corner, setCorner] = useState<Corner>("square");
  const [bar, setBar] = useState<Bar>("a");
  const [answer, setAnswer] = useState<Answer>("fast");
  const [text, setText] = useState("");
  const onCorner = (v: Corner) => {
    const until = performance.now() + (answer === "slow" ? SLOW_MS : 0);
    while (performance.now() < until) {
      // The app's work before it answers.
    }
    setCorner(v);
  };
  const onText = (v: string) => {
    const until = performance.now() + SLOW_FIELD_MS;
    while (performance.now() < until) {
      // The app's work before it answers a change.
    }
    setText(v);
  };
  return (
    <Page>
      <SegmentedControl label="Corner" options={CORNERS} value={corner} onChange={onCorner} testID="b2b-corner" />
      <SegmentedControl label="Bar" options={BARS} value={bar} onChange={setBar} isDisabled={corner === "square"} testID="b2b-bar" />
      <SegmentedControl label="Answer" options={ANSWERS} value={answer} onChange={setAnswer} testID="b2b-answer" />
      <TextInput label="Slow field" value={text} onChange={onText} spelling="off" testID="b2b-slow-field" />
    </Page>
  );
};

render(<App />);
