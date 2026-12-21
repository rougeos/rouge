// Autocorrect in text fields (test/autocorrect.py, T343, D216): empty fields of each kind, typed
// into through the session's keyboard. Corrects: a text area as it is (its default is correct)
// and a text input asked to correct. Does not: a text area asked only to check, a text area
// turned off, a text input as it is (it checks), a password field asked to correct, and a search
// field. The password field's text is not in the accessibility tree, so the app shows it in a
// readout (a test app's only).
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { SearchField, TextArea, TextInput } from "../../src/index.ts";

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
  const [secret, setSecret] = useState("");

  return (
    <Page>
      <FieldBox><TextArea testID="area" label="Area" minLines={2} maxLines={2} /></FieldBox>
      <FieldBox><TextArea testID="area-check" label="Area check" spelling="check" minLines={2} maxLines={2} /></FieldBox>
      <FieldBox><TextArea testID="area-off" label="Area off" spelling="off" minLines={2} maxLines={2} /></FieldBox>
      <FieldBox><TextInput testID="input" label="Input" /></FieldBox>
      <FieldBox><TextInput testID="input-correct" label="Input correct" spelling="correct" /></FieldBox>
      <FieldBox><TextInput testID="input-secure" label="Password" isSecure spelling="correct" onChange={setSecret} /></FieldBox>
      <FieldBox><SearchField testID="search" /></FieldBox>
      <Out id="out-secure" v={secret} />
    </Page>
  );
};

render(<App />);
