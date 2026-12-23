// Text areas with room under their last line (test/text_foot.py, T901): two lines of text, the same
// with a line break at the end, two lines right to left, each in an area of six lines; and two lines
// in an area of two, where only the padding is under them. A readout of each text, with "|" for a
// line break. "Reset" gives every area its first text again.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, Row, TextArea } from "../../src/index.ts";

//
// Constants.
//

const FIRST: Readonly<Record<string, string>> = {
  two: "First line\nlast one",
  blank: "First line\nlast one\n",
  rtl: "\u05e9\u05dc\u05d5\u05dd \u05e2\u05d5\u05dc\u05dd\n\u05d0\u05d7\u05d3 \u05e9\u05ea\u05d9\u05d9\u05dd",
  full: "First line\nlast one",
};
const LINES: Readonly<Record<string, number>> = { two: 6, blank: 6, rtl: 6, full: 2 };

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
  gap-3
  p-4
  w-full
  h-full
  bg-surface-1
`;

const Case = tiwi.view`
  w-48
`;

const Readout = tiwi.text`
  text-xs
  truncate
`;

//
// Component.
//

const Out: FC<OutProps> = props => {
  const { id, value } = props;
  return <Readout testID={`out-${id}`} role="status" aria-label={`out-${id}=${value}`}>{value}</Readout>;
};

const App: FC = () => {
  const [texts, setTexts] = useState(FIRST);

  return (
    <Layout>
      <Button testID="do-reset" onPress={() => setTexts(FIRST)}>Reset</Button>
      <Row>
        {Object.keys(FIRST).map((id) => (
          <Case key={id}>
            <TextArea
              testID={id}
              label={id}
              value={texts[id]}
              onChange={(text) => setTexts((now) => ({ ...now, [id]: text }))}
              minLines={LINES[id]}
              maxLines={LINES[id]}
              spelling="off"
            />
          </Case>
        ))}
      </Row>
      {Object.keys(FIRST).map((id) => <Out key={id} id={id} value={(texts[id] ?? "").replaceAll("\n", "|")} />)}
    </Layout>
  );
};

render(<App />);
