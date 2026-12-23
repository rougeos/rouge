// Text that is not a field and can be selected (`select-text`), beside a field with the same words at
// the same size (test/label_selection.py, T187): one line; a paragraph that wraps; a sentence with a
// bold run in it; one line in a row that is pressed; one line with a highlight of its own color; and
// one line that cannot be selected. Copied text is pasted into the field at the bottom, whose text the
// check reads.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Column, Pressable, TextInput } from "../../src/index.ts";

//
// Constants.
//

const WORDS = "Hold these three words here";

//
// Style.
//

const Layout = tiwi(Column)`
  gap-4
  p-4
  w-full
  h-full
  bg-surface-1
`;

const Case = tiwi.view`
  w-56
`;

const PressedCase = tiwi(Pressable)`
  w-56
`;

const Label = tiwi.text`
  text-xs
  text-primary
  select-text
`;

const OwnLabel = tiwi(Label)`
  selection:bg-danger
`;

const Paragraph = tiwi.text`
  text-xs
  text-primary
  whitespace-normal
  select-text
`;

const Bold = tiwi.text`
  font-semibold
`;

const PlainLabel = tiwi.text`
  text-xs
  text-primary
`;

//
// Component.
//

const App: FC = () => {
  const [field, setField] = useState(WORDS);
  const [pasted, setPasted] = useState("");
  const [presses, setPresses] = useState(0);

  return (
    <Layout>
      <Case testID="box-line"><Label testID="line">{WORDS}</Label></Case>
      <Case testID="box-field"><TextInput testID="field" label="Field" value={field} onChange={setField} /></Case>
      <Case testID="box-wrap"><Paragraph testID="wrap">Hold these words that run on to a second line and to a third one here</Paragraph></Case>
      <Case testID="box-runs"><Label testID="runs">Hold <Bold>these three</Bold> words here</Label></Case>
      <PressedCase testID="box-pressed" label={`pressed ${presses}`} onPress={() => setPresses(presses + 1)}><Label testID="pressed">{WORDS}</Label></PressedCase>
      <Case testID="box-own"><OwnLabel testID="own">{WORDS}</OwnLabel></Case>
      <Case testID="box-plain"><PlainLabel testID="plain">{WORDS}</PlainLabel></Case>
      <Case testID="box-pasted"><TextInput testID="pasted" label="Pasted" value={pasted} onChange={setPasted} /></Case>
    </Layout>
  );
};

render(<App />);
