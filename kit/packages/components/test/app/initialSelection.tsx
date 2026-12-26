// A text field that opens with part of its text selected (test/initial_selection.py, T639): rename
// fields in tree order, the first focused as it appears and the others reached with Tab. One is
// rendered again every 100 ms with a new range object, one gets its text from the app after it
// is made, one gets another text at Return, and the last is focused by a click. The render count
// is shown (test apps only).
import { useEffect, useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { TextInput } from "../../src/index.ts";

//
// Constants.
//

const NAME = "Book list.txt";
const FAMILY = "\u{1F469}\u200D\u{1F469}\u200D\u{1F467} trip.txt";
const ACCENT = "Cafe\u0301.txt";
const NO_DOT = "Makefile";
const OTHER = "Other list.txt";

//
// Props.
//

interface OutProps {
  readonly id: string;
  readonly v: string;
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

const FieldBox = tiwi.view`
  w-80
`;

//
// Component.
//

const Out: FC<OutProps> = props => {
  const { id, v } = props;
  return <Readout testID={id} role="status" aria-label={`${id}=${v}`}>{`${id}=${v}`}</Readout>;
};

const App: FC = () => {
  const [tick, setTick] = useState(0);
  const [later, setLater] = useState("");
  const [replaced, setReplaced] = useState(NAME);

  useEffect(() => {
    const timer = setInterval(() => setTick(n => n + 1), 100);
    return () => clearInterval(timer);
  }, []);
  useEffect(() => {
    const timer = setTimeout(() => setLater(NAME), 200);
    return () => clearTimeout(timer);
  }, []);

  return (
    <Page>
      <FieldBox><TextInput testID="name" label="Name" defaultValue={NAME} initialSelection={{ start: 0, end: NAME.lastIndexOf(".") }} shouldAutoFocus spelling="off" /></FieldBox>
      <FieldBox><TextInput testID="family" label="Family" defaultValue={FAMILY} initialSelection={{ start: 0, end: 3 }} spelling="off" /></FieldBox>
      <FieldBox><TextInput testID="accent" label="Accent" defaultValue={ACCENT} initialSelection={{ start: 0, end: 4 }} spelling="off" /></FieldBox>
      <FieldBox><TextInput testID="empty" label="Empty" defaultValue={NAME} initialSelection={{ start: 4, end: 4 }} spelling="off" /></FieldBox>
      <FieldBox><TextInput testID="past" label="Past" defaultValue={NAME} initialSelection={{ start: 5, end: 999 }} spelling="off" /></FieldBox>
      <FieldBox><TextInput testID="nodot" label="No dot" defaultValue={NO_DOT} initialSelection={{ start: 0, end: NO_DOT.lastIndexOf(".") }} spelling="off" /></FieldBox>
      <FieldBox><TextInput testID="rerender" label="Rerender" defaultValue={NAME} initialSelection={{ start: 0, end: 9 }} placeholder={`${tick}`} spelling="off" /></FieldBox>
      <FieldBox><TextInput testID="later" label="Later" value={later} onChange={setLater} initialSelection={{ start: 0, end: 9 }} spelling="off" /></FieldBox>
      <FieldBox><TextInput testID="replaced" label="Replaced" value={replaced} onChange={setReplaced} onSubmit={() => setReplaced(OTHER)} initialSelection={{ start: 0, end: 9 }} spelling="off" /></FieldBox>
      <FieldBox><TextInput testID="clicked" label="Clicked" defaultValue={NAME} initialSelection={{ start: 0, end: 9 }} spelling="off" /></FieldBox>
      <Out id="out-tick" v={`${tick}`} />
    </Page>
  );
};

render(<App />);
