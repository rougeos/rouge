// Tab in a document (test/document_tab.py and document_tab_mac.py, T791): a button, the editor and a
// button, or with DOCUMENT_ALONE the editor as the only thing in its window that takes the keyboard.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, DocumentEditor } from "../../src/index.ts";

//
// Constants.
//

const isAlone = !!process.env.DOCUMENT_ALONE;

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
      {isAlone ? undefined : <Button testID="before" onPress={() => {}}>Before</Button>}
      <DocumentEditor testID="text" label="Text" value={value} spelling="off" onChange={setValue} />
      {isAlone ? undefined : <Button testID="after" onPress={() => {}}>After</Button>}
    </Layout>
  );
};

render(<App />);
