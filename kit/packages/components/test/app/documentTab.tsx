// Tab in the text of a document (test/document_tab.py, T791): a title, the text and a button after
// it, or with DOCUMENT_ALONE the text as the only thing in its window that takes the keyboard.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, DocumentText, DocumentTitle } from "../../src/index.ts";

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
  const [title, setTitle] = useState("Groceries");
  const [text, setText] = useState("Milk\nBread");
  return (
    <Layout>
      {isAlone ? undefined : <DocumentTitle testID="title" label="Title" value={title} spelling="off" onChange={setTitle} />}
      <DocumentText testID="text" label="Text" value={text} spelling="off" onChange={setText} />
      {isAlone ? undefined : <Button testID="after" onPress={() => {}}>After</Button>}
    </Layout>
  );
};

render(<App />);
