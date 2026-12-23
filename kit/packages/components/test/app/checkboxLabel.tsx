// Checkboxes, switches and radios whose labels are too long for their column (test/checkbox_label.py, T870):
// a column 412 points wide with a long confirmation at each size, the same in German and with one
// word longer than the line, a switch and a radio group beside them; one-line labels at each size; and rows
// sized to their content, which must not wrap.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Checkbox, Column, RadioGroup, Row, Switch, type ControlSize } from "../../src/index.ts";

//
// Constants.
//

const SIZES: readonly ControlSize[] = ["small", "regular", "large"];
const ENGLISH = "I’ve saved the sample recovery key and kept it somewhere safe.";
const GERMAN = "Ich habe den Wiederherstellungsschlüssel gespeichert und bewahre ihn an einem sicheren Ort auf, zu dem nur ich Zugang habe.";
const WORD = "Donaudampfschifffahrtsgesellschaftskapitänsmützenverwaltungsprogrammbenutzer";
const SHORT = ["Wi-Fi", "Remember", "Show all", "Include comments", "Keep the extension", "Il", "WWW", "Ärger", "100 %", "Fünf, sechs"];

//
// Style.
//

const Page = tiwi(Row)`
  items-start
  gap-8
  p-4
  w-full
  h-full
  bg-surface-1
`;

const Narrow = tiwi(Column)`
  w-[412px]
  shrink-0
  gap-2
`;

const Hugging = tiwi(Column)`
  items-start
  shrink-0
  gap-1
`;

const Line = tiwi(Row)`
  items-start
  gap-3
`;

//
// Component.
//

const App: FC = () => {
  const [isAgreed, setIsAgreed] = useState(false);
  return (
    <Page>
      <Narrow testID="column">
        <Checkbox size="large" isChecked={isAgreed} onChange={setIsAgreed} testID="agree">{GERMAN}</Checkbox>
        {SIZES.map((size) => <Checkbox key={size} size={size} isInitiallyChecked testID={`english-${size}`}>{ENGLISH}</Checkbox>)}
        <Checkbox size="large" isInitiallyChecked testID="word">{WORD}</Checkbox>
        {SIZES.map((size) => <Checkbox key={size} size={size} isInitiallyChecked testID={`one-${size}`}>Remember</Checkbox>)}
        <Switch size="large" isInitiallyChecked testID="switch">{GERMAN}</Switch>
        <Switch size="large" testID="switch-word">{WORD}</Switch>
        {SIZES.map((size) => <Switch key={size} size={size} testID={`switch-one-${size}`}>Remember</Switch>)}
        <RadioGroup label="Key" size="large" options={[{ value: "long", label: GERMAN }, { value: "word", label: WORD }]} defaultValue="long" testID="radio" />
      </Narrow>
      <Hugging>
        {SIZES.map((size) => (
          <Line key={size}>
            {SHORT.map((label, i) => <Checkbox key={label} size={size} testID={`hug-${size}-${i}`}>{label}</Checkbox>)}
            {SHORT.slice(0, 5).map((label, i) => <Switch key={label} size={size} testID={`hug-${size}-${i + 10}`}>{label}</Switch>)}
          </Line>
        ))}
      </Hugging>
    </Page>
  );
};

render(<App />);
