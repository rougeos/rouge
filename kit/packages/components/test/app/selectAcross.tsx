// Texts of a page that are one selection (`select-text` on the element that holds them), for
// test/select_across_mac.py (T2575): a heading, a paragraph that wraps, a list's item beside its
// marker, a last paragraph, and a field where the check pastes what was copied. Under them, two
// texts that are not in one such element.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row, TextArea } from "../../src/index.ts";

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

const Page = tiwi(Column)`
  select-text
  gap-2
  w-56
`;

const Apart = tiwi(Column)`
  gap-2
  w-56
`;

const Item = tiwi(Row)`
  items-start
  gap-2
`;

const Marker = tiwi.text`
  shrink-0
  text-xs
  text-secondary
`;

const Words = tiwi.text`
  select-text
  text-xs
  text-primary
  whitespace-normal
`;

//
// Component.
//

const App: FC = () => {
  const [pasted, setPasted] = useState("");

  return (
    <Layout>
      <Page testID="page">
        <Words testID="heading">The first text</Words>
        <Words testID="wrap">These words run on to a second line and then to a third one in here</Words>
        <Item><Marker testID="marker">1.</Marker><Words testID="item">An item of a list</Words></Item>
        <Words testID="last">The last text</Words>
      </Page>
      <Apart testID="apart">
        <Words testID="one">Alone in its place</Words>
        <Words testID="two">And this one too</Words>
      </Apart>
      <TextArea testID="pasted" label="Pasted" value={pasted} onChange={setPasted} />
    </Layout>
  );
};

render(<App />);
