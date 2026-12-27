// A document's editor (test/document_lists.py, T791): its value and its caret as the app has them,
// a button that starts it over with a text, and one that asks the field for tasks.
import { useRef, useState, type FC } from "react";
import { native, render, type HostNode, type TextCaret } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, DocumentEditor, Row } from "../../src/index.ts";

//
// Constants.
//

const TEXTS: Record<string, string> = {
  title: "Title\n",
  empty: "",
  body: "Title\none\ntwo",
  nested: "Title\n1. one\n  - [ ] deep\n2. two\n\nend",
  numbers: "Title\n5. one\n6. two\n  3. deep\n9. three\n\nend",
  gaps: "Title\n\n\nend",
  several: `Title\n- [ ] ${"a task of several lines ".repeat(8)}\n- [ ] \n- [ ] last`,
  untitled: `\n- [ ] ${"a task of several lines ".repeat(8)}\n- [ ] \n- [ ] last`,
};

//
// Props.
//

interface OutProps {
  readonly id: string;
  readonly value: string;
}

//
// Style.
//

const Layout = tiwi(Column)`
  w-full
  h-full
  bg-surface-1
`;

const Readout = tiwi.text`
  text-xs
`;

//
// Component.
//

const Out: FC<OutProps> = props => {
  const { id, value } = props;
  return <Readout testID={`out-${id}`} role="status" aria-label={`out-${id}=${value}`}>{`${id}=${value}`}</Readout>;
};

const App: FC = () => {
  const [value, setValue] = useState(TEXTS.title!);
  const [round, setRound] = useState(0);
  const [caret, setCaret] = useState<TextCaret>();
  const editor = useRef<HostNode>(null);
  const start = (name: string) => {
    setValue(TEXTS[name]!);
    setRound(n => n + 1);
  };

  return (
    <Layout>
      <Row>
        {Object.keys(TEXTS).map(name => <Button key={name} testID={`do-${name}`} onPress={() => start(name)}>{name}</Button>)}
        <Button testID="do-tasks" onPress={() => editor.current && native.edit(editor.current, "taskList")}>Tasks</Button>
        <Button testID="do-ask" onPress={() => setCaret(editor.current ? native.caret(editor.current) ?? undefined : undefined)}>Ask</Button>
      </Row>
      <Out id="value" value={JSON.stringify(value)} />
      <Out id="round" value={`${round}`} />
      <Out id="caret" value={caret ? `${caret.start}-${caret.end} ${caret.rect?.map(n => Math.round(n * 10) / 10).join(",") ?? "none"}` : "none"} />
      <DocumentEditor key={round} ref={editor} testID="editor" label="Note" value={value} placeholder="Title" spelling="off" onChange={setValue} />
    </Layout>
  );
};

render(<App />);
