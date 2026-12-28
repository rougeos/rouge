// Elements with an accessible description beside their name, and without (test/description.py, T544):
// an empty state named by its title and described by its sentence, a button whose description
// changes when it is pressed, one with a name alone, and a status and a button named by a long text
// of their own. And a password field, which a button fills, with a status that says how many letters it
// has (T984). And a menu with two headings over rows of the same name, with a status that says which was
// chosen (T1912). With WINDOW_TITLE its window is a `<Window>` of that title, which two buttons change and take
// away (T820).
import { useState, type FC } from "react";
import { render, Window } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, Menu, Text, TextInput, type MenuEntry } from "../../src/index.ts";

//
// Constants.
//

const SENTENCE = "At the end of each day, each area’s coordinator writes a report. They show here as they are written.";
// Two bytes a letter after the first, so that byte 400 is in the middle of one.
const LONG_STATUS = `a${"ä".repeat(300)}`;
const LONG_BUTTON = `b${"ö".repeat(300)}`;
const SECRET = "Kumquat7";
const TITLE = process.env.WINDOW_TITLE;
// A row after a separator is under no heading.
const APPS: MenuEntry[] = [
  { group: "Messages is not answering" },
  { value: "messages", label: "Force Quit" },
  { separator: true },
  { group: "Photos is not answering" },
  { value: "photos", label: "Force Quit" },
  { separator: true },
  { value: "settings", label: "Settings" },
];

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

const Corner = tiwi(Column)`
  absolute
  top-4
  right-4
  items-end
  gap-2
`;

//
// Component.
//

const App: FC = () => {
  const [isSaved, setIsSaved] = useState(false);
  const [password, setPassword] = useState("");
  const [title, setTitle] = useState(TITLE);
  const [chosen, setChosen] = useState("none");

  const page = (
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
      <Corner>
        <Menu label="Apps" entries={APPS} align="end" testID="apps" trigger={<Button>Apps</Button>} onAction={setChosen} />
        <Item role="status" aria-label={`Chosen: ${chosen}`} testID="chosen">
          <Text>{chosen}</Text>
        </Item>
      </Corner>
      {TITLE !== undefined && (
        <>
          <Item role="button" aria-label="Rename" onPress={() => setTitle("Pictures")} testID="rename">
            <Text>Rename</Text>
          </Item>
          <Item role="button" aria-label="No Title" onPress={() => setTitle(undefined)} testID="no-title">
            <Text>No Title</Text>
          </Item>
        </>
      )}
    </Page>
  );
  if (TITLE === undefined) return page;
  return <Window id="folder" title={title} onClose={() => {}}>{page}</Window>;
};

render(<App />);
