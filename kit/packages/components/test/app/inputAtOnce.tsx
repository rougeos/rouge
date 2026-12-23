// Keys and clicks made while a ring turns in the window (test/input_at_once.py; T908). The ring is
// turned by the renderer, so the window draws at every refresh and the app has nothing to do. Each
// key and each press is noted on standard error with the time it reached the app (wall clock, ms),
// for the check to set against when it made them. The area holds a long text that the app gives
// back at every change, to type into fast.
import { writeSync } from "node:fs";
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { TextArea, TextInput } from "../../src/index.ts";

//
// Constants.
//

const LONG = Array.from({ length: 300 }, (_, n) => `Line ${n} of a long text, as long as a paragraph in a letter or a note.`).join("\n");

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  items-start
  gap-3
  p-4
  w-full
  h-full
  bg-surface-1
`;

const Box = tiwi.view`
  w-24
  h-6
  rounded-md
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
  const [long, setLong] = useState(LONG);
  const note = (kind: string) => writeSync(2, `${JSON.stringify({ atOnce: kind, at: Date.now() })}\n`);
  const onText = (value: string) => {
    note("key");
    setText(value);
  };
  const onTap = () => note("click");
  return (
    <Page>
      <TextInput label="Field" value={text} onChange={onText} spelling="off" testID="once-field" />
      <Box testID="once-tap" role="button" aria-label="Tap" onPress={onTap} />
      <TextArea label="Long" value={long} onChange={setLong} spelling="off" maxLines={8} testID="once-long" />
      <Turning />
    </Page>
  );
};

render(<App />);
