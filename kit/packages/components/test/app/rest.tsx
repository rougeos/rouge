// An app that has nothing to do, or something (test/rest.py; T1086): a field, a text that scrolls, a
// card to drag, and by REST_DOES one thing that goes on until the button is pressed:
//
//   moves     a ring that the renderer turns: the app's thread has nothing to do
//   commits   a number on screen, another every 300 ms
//   computes  60 ms of work every 300 ms, which changes nothing on screen
//
// The app's thread is told of the field's text, the button and the card, not of the pointer over the
// page nor of the text's scrolling: those only the backend sees.
import { useEffect, useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Draggable, TextInput } from "../../src/index.ts";

//
// Constants.
//

const DOES = process.env.REST_DOES ?? "";
const LINES = Array.from({ length: 200 }, (_, i) => `Line ${i + 1}`).join("\n");
const EVERY_MS = 300;
const WORK_MS = 60;

const compute = () => {
  const end = performance.now() + WORK_MS;
  while (performance.now() < end);
};

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  gap-3
  p-4
  w-full
  h-full
  bg-surface-1
`;

const Scrolled = tiwi.scroll`
  h-40
  w-full
`;

const Lines = tiwi.text`
  text-sm
`;

const Room = tiwi.view`
  relative
  w-full
  h-24
  bg-surface-2
`;

const Card = tiwi(Draggable)`
  w-24
  h-12
  bg-fill-3
`;

const Turning = tiwi.view`
  size-6
  rounded-full
  border-2
  border-line-2
  animate-spin
`;

//
// Component.
//

const App: FC = () => {
  const [text, setText] = useState("");
  const [goesOn, setGoesOn] = useState(true);
  const [count, setCount] = useState(0);
  useEffect(() => {
    if (!goesOn || (DOES !== "commits" && DOES !== "computes")) return;
    const timer = setInterval(DOES === "commits" ? () => setCount(n => n + 1) : compute, EVERY_MS);
    return () => clearInterval(timer);
  }, [goesOn]);

  return (
    <Page>
      <TextInput label="Field" value={text} onChange={setText} spelling="off" testID="field" />
      <Button testID="stop" onPress={() => setGoesOn(false)}>{`Stop ${count}`}</Button>
      <Scrolled testID="scrolled"><Lines>{LINES}</Lines></Scrolled>
      <Room><Card testID="card" label="Card" place={[8, 8]} /></Room>
      {goesOn && DOES === "moves" && <Turning testID="ring" />}
    </Page>
  );
};

render(<App />);
