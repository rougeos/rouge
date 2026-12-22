// Word breaks in Japanese (test/word_breaks.py; T042): a field holding the word 東京 five times,
// with no space between them. A double-click selects a word: with the system's word dictionaries
// (ICU) that is 東京, without them a single ideograph. What is typed over the selection is logged.
import type { FC } from "react";
import { TextInput } from "@rouge-kit/components";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const TEXT = "東京東京東京東京東京";

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  p-4
  w-full
  h-full
  bg-surface-1
`;

//
// Component.
//

const App: FC = () => (
  <Page>
    <TextInput label="Words" defaultValue={TEXT} testID="wb-field" onChange={text => console.error(`wb-typed: ${text}`)} />
  </Page>
);

render(<App />);
