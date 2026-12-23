// Elements with an accessible description beside their name, and without (test/description.py, T544):
// an empty state named by its title and described by its sentence, a button whose description
// changes when it is pressed, one with a name alone, and a status and a button named by a long text
// of their own. And a password field, which a button fills, with a status that says how many letters it
// has (T984).
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Column, Text, TextInput } from "../../src/index.ts";

//
// Constants.
//

const SENTENCE = "At the end of each day, each area’s coordinator writes a report. They show here as they are written.";
// Two bytes a letter after the first, so that byte 400 is in the middle of one.
const LONG_STATUS = `a${"ä".repeat(300)}`;
const LONG_BUTTON = `b${"ö".repeat(300)}`;
const SECRET = "Kumquat7";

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

const Item = tiwi.view`
  p-2
  bg-fill-2
`;

//
// Component.
//

const App: FC = () => {
  const [isSaved, setIsSaved] = useState(false);
  const [password, setPassword] = useState("");
  return (
    <Page>
      <Item role="status" aria-label="No Reports Yet" aria-description={SENTENCE} testID="empty">
        <Text>No Reports Yet</Text>
        <Text>{SENTENCE}</Text>
      </Item>
      <Item role="button" aria-label="Save" aria-description={isSaved ? "Saved" : "Not saved yet"} onPress={() => setIsSaved(true)} testID="save">
        <Text>Save</Text>
      </Item>
      <Item role="button" aria-label="Plain" onPress={() => {}} testID="plain">
        <Text>Plain</Text>
      </Item>
      <Item role="status" testID="long-status">
        <Text>{LONG_STATUS}</Text>
      </Item>
      <Item role="button" onPress={() => {}} testID="long-button">
        <Text>{LONG_BUTTON}</Text>
      </Item>
      <TextInput label="Password for Ada" value={password} placeholder="Password" isSecure testID="password" onChange={setPassword} />
      <Item role="status" aria-label={`${password.length} letters`} testID="letters">
        <Text>{password.length}</Text>
      </Item>
      <Item role="button" aria-label="Fill" onPress={() => setPassword(SECRET)} testID="fill">
        <Text>Fill</Text>
      </Item>
    </Page>
  );
};

render(<App />);
