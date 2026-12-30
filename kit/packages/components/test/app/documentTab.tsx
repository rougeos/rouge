// Tab in a document (test/document_tab.py and document_tab_mac.py, T791): a button, the editor and a
// button; with DOCUMENT_FIELDS two text fields in the buttons' places; with DOCUMENT_ALONE the editor
// as the only thing in its window that takes the keyboard.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, DocumentEditor, TextInput } from "../../src/index.ts";

//
// Constants.
//

const isAlone = !!process.env.DOCUMENT_ALONE;
// A Mac's Tab stops at text fields alone unless "Keyboard navigation" is on in its settings.
const hasFields = !!process.env.DOCUMENT_FIELDS;
const NEIGHBOURS = {
  before: hasFields ? <TextInput testID="before" label="Before" /> : <Button testID="before" onPress={() => {}}>Before</Button>,
  after: hasFields ? <TextInput testID="after" label="After" /> : <Button testID="after" onPress={() => {}}>After</Button>,
};

//
// Style.
//

const Layout = tiwi(Column)`
  w-full
  h-full
  bg-surface-1
`;

//
// Component.
//

const App: FC = () => {
  const [value, setValue] = useState("Milk\nBread");
  return (
    <Layout>
      {isAlone ? undefined : NEIGHBOURS.before}
      <DocumentEditor testID="text" label="Text" value={value} spelling="off" onChange={setValue} />
      {isAlone ? undefined : NEIGHBOURS.after}
    </Layout>
  );
};

render(<App />);
