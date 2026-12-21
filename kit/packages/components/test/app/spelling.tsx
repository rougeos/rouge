// Spelling in text fields (test/spelling.py, T317, D216): the same sentence, with one misspelled
// word, in each kind of field. Marked: a text area and a text input as they are (a text area
// corrects, which marks as checking does until the rule exists; a text input checks), a text area
// asked only to check, a text input asked to correct. Not marked: a text area and a text input
// turned off, a password field asked to correct, a search field, and a host input that is secure
// and asks for checking (the core refuses it, whatever the component does). A text area of right
// words only. A button turns one text area's spelling off and back to its default.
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
  const [isToggledOff, setIsToggledOff] = useState(false);

  return (
    <Page>
      <FieldBox><TextArea testID="area" label="Area" defaultValue={SENTENCE} minLines={2} maxLines={2} /></FieldBox>
      <FieldBox><TextArea testID="area-check" label="Area check" defaultValue={SENTENCE} spelling="check" minLines={2} maxLines={2} /></FieldBox>
      <FieldBox><TextArea testID="area-right" label="Area right" defaultValue="the right words" minLines={2} maxLines={2} /></FieldBox>
      <FieldBox><TextArea testID="area-off" label="Area off" defaultValue={SENTENCE} spelling="off" minLines={2} maxLines={2} /></FieldBox>
      <FieldBox><TextArea testID="area-toggled" label="Area toggled" defaultValue={SENTENCE} spelling={isToggledOff ? "off" : undefined} minLines={2} maxLines={2} /></FieldBox>
      <Button testID="toggle" onPress={() => setIsToggledOff((v) => !v)}>Toggle</Button>
      <FieldBox><TextInput testID="input" label="Input" defaultValue={SENTENCE} /></FieldBox>
      <FieldBox><TextInput testID="input-correct" label="Input correct" defaultValue={SENTENCE} spelling="correct" /></FieldBox>
      <FieldBox><TextInput testID="input-off" label="Email" defaultValue={SENTENCE} spelling="off" /></FieldBox>
      <FieldBox><TextInput testID="input-secure" label="Password" defaultValue={SENTENCE} isSecure spelling="correct" /></FieldBox>
      <FieldBox><SearchField testID="search" defaultValue={SENTENCE} /></FieldBox>
      <HostField testID="host-secure" aria-label="Host secure" defaultValue={SENTENCE} secure spelling="check" />
    </Page>
  );
};

render(<App />);
