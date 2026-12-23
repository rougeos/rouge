// A field whose room gets shorter while it is written in (test/shorter_field.py, T900): a notice
// comes under a text that scrolls, as a failed save's does in an app of notes, or above it; beside
// it a form with a field on its last row. A room goes on at the same offset but for its caret.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Row } from "../../src/index.ts";

//
// Constants.
//

const TEXT = Array.from({ length: 60 }, (_, i) => `Line ${i + 1} of the text`).join("\n");
const ROWS = Array.from({ length: 20 }, (_, i) => `Row ${i + 1}`);

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  w-full
  h-full
  bg-surface-1
`;

const Rooms = tiwi.view`
  flex
  flex-row
  flex-1
  min-h-0
`;

const Room = tiwi.view`
  flex
  flex-col
  flex-1
  min-h-0
`;

const Text = tiwi.input`
  w-full
  min-h-full
  max-h-full
  text-[15px]
  leading-[20px]
  text-primary-solid
`;

const Form = tiwi.view`
  flex
  flex-col
  flex-1
  min-h-0
  overflow-y-auto
`;

const FormRow = tiwi.text`
  shrink-0
  h-[30px]
  text-sm
`;

const Last = tiwi.input`
  shrink-0
  w-full
  h-[30px]
  text-[13px]
  text-primary-solid
`;

const Notice = tiwi.text`
  shrink-0
  h-[70px]
  text-sm
`;

//
// Component.
//

const App: FC = () => {
  const [isUnder, setIsUnder] = useState(false);
  const [isAbove, setIsAbove] = useState(false);

  return (
    <Page>
      <Row>
        <Button testID="do-under" onPress={() => setIsUnder(on => !on)}>Under</Button>
        <Button testID="do-above" onPress={() => setIsAbove(on => !on)}>Above</Button>
      </Row>
      {isAbove && <Notice testID="above">Not saved</Notice>}
      <Rooms>
        <Room>
          <Text testID="text" role="textbox" aria-label="Text" multiline spelling="off" defaultValue={TEXT} />
        </Room>
        <Form testID="form">
          {ROWS.map(row => <FormRow key={row}>{row}</FormRow>)}
          <Last testID="last" role="textbox" aria-label="Last" spelling="off" />
        </Form>
      </Rooms>
      {isUnder && <Notice testID="under">Not saved</Notice>}
    </Page>
  );
};

render(<App />);
