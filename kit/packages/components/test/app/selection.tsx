// A text area's selection over several lines (test/selection_shape.py, kit/docs/caret.md,
// "Selection"): one shape, rounded only at its outer ends, with square joins between lines; every
// line the selection runs past the end of is highlighted to the text's edge. Text areas of three
// lines at the regular size, each holding the text of one case: three lines (a selection from the
// middle of the first to the middle of the last), a blank line in the middle, one line (a
// selection within it), right-to-left paragraphs, one paragraph that wraps onto three rows, and
// two lines ending in a line break (Select All); one whole line with its line break, and two lines
// whose selected parts do not meet (the first starts right of where the second ends). The text
// has no descenders, so the rows at the
// top and the bottom of each line are the highlight's alone.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { TextArea } from "../../src/index.ts";

//
// Constants.
//

// The cases' texts, by test id.
const TEXTS: Record<string, string> = {
  "s-three": "H first line here\nH second\nH third line ends",
  "s-blank": "H one line here\n\nH three ends",
  "s-single": "H one line here",
  "s-rtl": "\u05d0\u05d1\u05d2 \u05d3\u05d4\u05d5 \u05d6\u05d7\u05d8\n\u05d9\u05db\u05d3\n\u05de\u05e0\u05e1 \u05e2\u05e4\u05e6 \u05e9\u05e8",
  "s-wrap": "H the first row of a sentence that runs on to three rows inside the field and has no line break",
  "s-trail": "H one line\nH two\n",
  "s-line": "H one line here\nH second\nH third",
  "s-apart": "H a first line with its end here\nH two",
};

//
// Props.
//

interface AreaProps {
  readonly id: string;
}

//
// Style.
//

const AreaBox = tiwi.view`
  w-[240px]
`;

const Page = tiwi.view`
  flex
  flex-row
  gap-6
  p-6
  bg-surface-1
  w-full
  h-full
`;

const Stack = tiwi.view`
  flex
  flex-col
  gap-6
`;

//
// Component.
//

const Area: FC<AreaProps> = props => {
  const { id } = props;
  const [v, setV] = useState(TEXTS[id]);
  return <AreaBox><TextArea testID={id} label={id} value={v} onChange={setV} minLines={3} maxLines={3} /></AreaBox>;
};

const App: FC = () => {
  return (
    <Page>
      <Stack>
        <Area id="s-three" />
        <Area id="s-blank" />
        <Area id="s-single" />
        <Area id="s-line" />
      </Stack>
      <Stack>
        <Area id="s-rtl" />
        <Area id="s-wrap" />
        <Area id="s-trail" />
        <Area id="s-apart" />
      </Stack>
    </Page>
  );
};

render(<App />);
