// A document editor in an app that keeps each document's place (test/document_place.py, T791): three
// documents under one testID, their places in the file PLACES names, as an app keeps them in its
// database. With SHORT the long ones have lost their end. "Narrow" changes the editor's width, and
// "Ask" reads the caret and where its line is.
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { useRef, useState, type FC } from "react";
import { native, render, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, DocumentEditor, Row, type DocumentPlace } from "../../src/index.ts";

//
// Constants.
//

const FILE = process.env.PLACES!;
const SAVED: Record<string, DocumentPlace> = existsSync(FILE) ? JSON.parse(readFileSync(FILE, "utf8")) : {};
const PARAGRAPHS = Array.from({ length: 60 }, (_, i) => i % 4 === 3
  ? `Paragraph ${i + 1}, a long one that goes on over more than one line at any width the editor has here, so that another width breaks it in other places than this one does.`
  : `Paragraph ${i + 1}`);
const MIXED = Array.from({ length: 60 }, (_, i) => [
  `Line ${i + 1} with a face \u{1F600} and a family \u{1F468}\u200D\u{1F469}\u200D\u{1F467} in it`,
  `\u05E9\u05D5\u05E8\u05D4 ${i + 1} \u05E9\u05DC \u05D8\u05E7\u05E1\u05D8 \u05D1\u05E2\u05D1\u05E8\u05D9\u05EA \u{1F600}`,
  `- [ ] \u0645\u0647\u0645\u0629 ${i + 1}`,
][i % 3]);
const short = (lines: string[]) => process.env.SHORT ? lines.slice(0, 30) : lines;
const TEXTS: Record<string, string> = {
  long: ["Long one", ...short(PARAGRAPHS)].join("\n"),
  mixed: ["Mixed one", ...short(MIXED)].join("\n"),
  fresh: "",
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
  gap-2
  p-2
  bg-surface-1
`;

const Pane = tiwi(Column)`
  flex-1
  min-h-0

  ${{
    narrow: "w-[380px]",
  }}
`;

const Readout = tiwi.text`
  text-xs
`;

//
// Component.
//

const Out: FC<OutProps> = props => {
  const { id, value } = props;
  return <Readout testID={`out-${id}`} role="status" aria-label={`out-${id}=${value}`}>{id}</Readout>;
};

const App: FC = () => {
  const [open, setOpen] = useState("long");
  const [texts, setTexts] = useState(TEXTS);
  const [isNarrow, setNarrow] = useState(false);
  const [places, setPlaces] = useState(SAVED);
  const [asked, setAsked] = useState("none");
  const [told, setTold] = useState(0);
  const editor = useRef<HostNode>(null);

  const keep = (id: string, place: DocumentPlace) => {
    SAVED[id] = place;
    writeFileSync(FILE, JSON.stringify(SAVED));
    setPlaces({ ...SAVED });
    setTold(n => n + 1);
  };
  const ask = () => {
    const caret = editor.current && native.caret(editor.current);
    setAsked(caret ? JSON.stringify(caret) : "none");
  };

  return (
    <Layout>
      <Row>
        <Button testID="do-long" onPress={() => setOpen("long")}>Long</Button>
        <Button testID="do-mixed" onPress={() => setOpen("mixed")}>Mixed</Button>
        <Button testID="do-fresh" onPress={() => setOpen("fresh")}>Fresh</Button>
        <Button testID="do-narrow" onPress={() => setNarrow(is => !is)}>Narrow</Button>
        <Button testID="do-ask" onPress={ask}>Ask</Button>
        <Button testID="do-focus" onPress={() => editor.current && native.focus(editor.current)}>Focus</Button>
        <Button testID="do-all" onPress={() => editor.current && native.edit(editor.current, "selectAll")}>All</Button>
      </Row>
      <Pane testID="pane" $narrow={isNarrow}>
        <DocumentEditor
          key={open} ref={editor} label="Note" testID="doc" spelling="off" value={texts[open]!}
          place={places[open]} onChange={text => setTexts(all => ({ ...all, [open]: text }))}
          onPlaceChange={place => keep(open, place)}
        />
      </Pane>
      <Out id="open" value={open} />
      <Out id="asked" value={asked} />
      <Out id="told" value={`${told}`} />
    </Layout>
  );
};

render(<App />);
