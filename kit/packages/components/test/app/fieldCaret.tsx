// Where a field's caret is, told to the app and given back (test/field_caret.py, T791): a one-line
// field, a secure one, and a long text whose caret and scroll offset the app keeps for each of two
// documents, as an app of notes does. "Ask" reads the carets by code, with no event. "Places" reads
// where they are in the window, and the Insert buttons put text at them (T873).
import { useRef, useState, type FC } from "react";
import { native, render, type HostNode, type TextSelection } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Row } from "../../src/index.ts";

//
// Types.
//

interface Place {
  readonly selection: TextSelection;
  readonly offset: number;
}

//
// Constants.
//

const LINES = Array.from({ length: 60 }, (_, i) => `Line ${i + 1} of the text`);
const TEXTS: Record<string, string> = { a: LINES.join("\n"), b: "Another document" };
/** The caret before "Line 21", 300 points down. */
const AT = LINES.slice(0, 20).join("\n").length + 1;
const START: Record<string, Place> = {
  a: { selection: { start: AT, end: AT }, offset: 300 },
  b: { selection: { start: 0, end: 0 }, offset: 0 },
};

const shown = (s: TextSelection | null | undefined) => s ? `${s.start}-${s.end}` : "none";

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

const Page = tiwi.view`
  flex
  flex-col
  gap-3
  p-6
  bg-surface-1
  w-full
  h-full
`;

const Field = tiwi.input`
  w-[320px]
  text-[13px]
  leading-[16px]
  text-primary-solid
`;

const Body = tiwi.input`
  w-[320px]
  h-[200px]
  text-[15px]
  leading-[20px]
  text-primary-solid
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
  const [name, setName] = useState<TextSelection>();
  const [told, setTold] = useState(0);
  const [order, setOrder] = useState("");
  const [secret, setSecret] = useState<TextSelection>();
  const [secretLength, setSecretLength] = useState(0);
  const [asked, setAsked] = useState("none");
  const [rects, setRects] = useState("none");
  const [inserted, setInserted] = useState(0);
  const [document, setDocument] = useState("a");
  const [places, setPlaces] = useState(START);
  const nameRef = useRef<HostNode>(null);
  const secretRef = useRef<HostNode>(null);
  const bodyRef = useRef<HostNode>(null);
  const offRef = useRef<HostNode>(null);
  const place = places[document]!;
  const insert = (ref: typeof nameRef, text: string) => ref.current && native.insertText(ref.current, text);
  /** Half a second after the press, when the check's input method has begun to compose. */
  const insertLater = () => setTimeout(() => { insert(nameRef, "\u{1F44D}"); setInserted(n => n + 1); }, 500);
  const keep = (part: Partial<Place>) => setPlaces(all => ({ ...all, [document]: { ...all[document]!, ...part } }));

  return (
    <Page>
      <Field
        ref={nameRef} testID="name" role="textbox" aria-label="Name" defaultValue="Book list" spelling="off"
        onChangeText={() => setOrder(o => `${o}t`.slice(-6))}
        onSelectionChange={s => { setName(s); setTold(n => n + 1); setOrder(o => `${o}s`.slice(-6)); }}
      />
      <Field ref={secretRef} testID="secret" role="textbox" aria-label="Secret" secure onChangeText={v => setSecretLength(v.length)} onSelectionChange={setSecret} />
      <Body
        key={document} ref={bodyRef} testID="body" role="textbox" aria-label="Body" multiline spelling="off"
        defaultValue={TEXTS[document]} initialSelection={place.selection} initialScroll={{ offset: place.offset }}
        onSelectionChange={selection => keep({ selection })} onScroll={({ y }) => keep({ offset: y })}
      />
      <Row>
        <Button testID="do-switch" onPress={() => setDocument(d => d === "a" ? "b" : "a")}>Switch</Button>
        <Button testID="do-focus" onPress={() => bodyRef.current && native.focus(bodyRef.current)}>Focus</Button>
        <Button testID="do-top" onPress={() => bodyRef.current && native.scrollTo(bodyRef.current, 0, 0)}>Top</Button>
        <Button testID="do-ask" onPress={() => setAsked([nameRef, secretRef, bodyRef].map(r => shown(r.current && native.caret(r.current))).join(" "))}>Ask</Button>
      </Row>
      <Row>
        <Button testID="do-places" onPress={() => setRects([nameRef, secretRef, bodyRef].map(r => r.current && native.caret(r.current)?.rect?.map(n => Math.round(n * 10) / 10).join(",") || "none").join(" "))}>Places</Button>
        <Button testID="do-insert" onPress={() => insert(nameRef, "\u{1F44D}")}>Insert</Button>
        <Button testID="do-insert-lines" onPress={() => insert(nameRef, "a\r\nb")}>Insert lines</Button>
        <Button testID="do-insert-body" onPress={() => insert(bodyRef, "x\ny")}>Insert in the text</Button>
        <Button testID="do-insert-off" onPress={() => insert(offRef, "x")}>Insert in the disabled</Button>
        <Button testID="do-insert-secret" onPress={() => insert(secretRef, "x")}>Insert in the secure</Button>
        <Button testID="do-insert-later" onPress={insertLater}>Insert later</Button>
      </Row>
      <Field ref={offRef} testID="off" role="textbox" aria-label="Off" defaultValue="Off" disabled />
      <Out id="rects" value={rects} />
      <Out id="inserted" value={`${inserted}`} />
      <Out id="name" value={shown(name)} />
      <Out id="told" value={`${told}`} />
      <Out id="order" value={order || "none"} />
      <Out id="secret" value={shown(secret)} />
      <Out id="secret-length" value={`${secretLength}`} />
      <Out id="asked" value={asked} />
      <Out id="document" value={document} />
      <Out id="selection" value={shown(place.selection)} />
      <Out id="offset" value={`${Math.round(place.offset)}`} />
    </Page>
  );
};

render(<App />);
