// Spell checking in text fields (test/spelling.py, T317): the same sentence, with one misspelled
// word, in each kind of field. Marked: a text area (on by default) and a text input asked for it.
// Not marked: a text input not asked (single-line fields are off by default), a text area turned
// off, a password field asked for it, a search field, a field holding one token, and a host input
// that is secure and asks for checking (the core refuses it, whatever the component does). A text
// area of right words only. A button turns one text area's checking off and on again.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, SearchField, TextArea, TextInput } from "../../src/index.ts";

//
// Constants.
//

// Every word but "wrnog" is in the fixture dictionary (test/fixtures/hunspell).
const SENTENCE = "a right word and a wrnog word";

//
// Style.
//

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

const HostField = tiwi.input`
  w-80
  border
  border-line-0
`;

//
// Component.
//

const App: FC = () => {
  const [isToggledOn, setIsToggledOn] = useState(true);

  return (
    <Page>
      <FieldBox><TextArea testID="area" label="Area" defaultValue={SENTENCE} minLines={2} maxLines={2} /></FieldBox>
      <FieldBox><TextArea testID="area-right" label="Area right" defaultValue="the right words" minLines={2} maxLines={2} /></FieldBox>
      <FieldBox><TextArea testID="area-off" label="Area off" defaultValue={SENTENCE} isSpellChecked={false} minLines={2} maxLines={2} /></FieldBox>
      <FieldBox><TextArea testID="area-toggled" label="Area toggled" defaultValue={SENTENCE} isSpellChecked={isToggledOn} minLines={2} maxLines={2} /></FieldBox>
      <Button testID="toggle" onPress={() => setIsToggledOn((v) => !v)}>Toggle</Button>
      <FieldBox><TextInput testID="input-prose" label="Prose" defaultValue={SENTENCE} isSpellChecked /></FieldBox>
      <FieldBox><TextInput testID="input-plain" label="Plain" defaultValue={SENTENCE} /></FieldBox>
      <FieldBox><TextInput testID="input-token" label="Email" defaultValue="wrnog" /></FieldBox>
      <FieldBox><TextInput testID="input-secure" label="Password" defaultValue={SENTENCE} isSecure isSpellChecked /></FieldBox>
      <FieldBox><SearchField testID="search" defaultValue={SENTENCE} /></FieldBox>
      <HostField testID="host-secure" aria-label="Host secure" defaultValue={SENTENCE} secure spellCheck />
    </Page>
  );
};

render(<App />);
