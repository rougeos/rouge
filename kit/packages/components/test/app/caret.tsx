// The caret's height and place against the text (test/caret_height.py, kit/docs/caret.md): a
// text field of each control size and a text area, each holding "H " so that the caret, put at
// the end, stands clear of the glyph whose foot marks the baseline; an empty field, whose caret
// must stand where a field with text puts it; and two text areas whose caret is on the second
// line, one after "H ", one on a blank line, which must be the same. And a text area of several
// lines (a paragraph that wraps, a blank line, a last line) for the selection over several lines,
// and one whose first line mixes directions (several boxes on one line); the same text area of
// several lines at the small and large control sizes, whose caret, line highlight and line box
// must be one height on every line (T207). And a field whose text is longer than it, where the text
// is cut at the padding and the caret at either end must not be (T821).
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { TextArea, TextInput } from "../../src/index.ts";

//
// Constants.
//

const LONG = "H a line that is longer than the field it is typed in H";

// A paragraph that wraps onto a second line, a blank line, and a last line.
const MULTI = "H the first line wraps onto a second\n\nH last";

//
// Props.
//

interface FieldProps {
  readonly id: string;
  readonly size: "small" | "regular" | "large";
  readonly text?: string;
}

interface AreaProps {
  readonly id: string;
  readonly text: string;
  readonly lines?: number;
  readonly size?: "small" | "regular" | "large";
}

//
// Style.
//

const FieldBox = tiwi.view`
  w-40
`;

const Page = tiwi.view`
  flex
  flex-row
  gap-4
  p-6
  bg-surface-1
  w-full
  h-full
`;

const Stack = tiwi.view`
  flex
  flex-col
  gap-4
`;

//
// Component.
//

const Field: FC<FieldProps> = props => {
  const { id, size, text = "H " } = props;
  const [v, setV] = useState(text);
  return <FieldBox><TextInput testID={id} label={size} value={v} onChange={setV} size={size} /></FieldBox>;
};

const Area: FC<AreaProps> = props => {
  const { id, text, lines = 2, size } = props;
  const [v, setV] = useState(text);
  return <FieldBox><TextArea testID={id} label="area" value={v} onChange={setV} minLines={lines} maxLines={lines} size={size} /></FieldBox>;
};

const App: FC = () => {
  return (
    <Page>
      <Stack>
        <Field id="f-small" size="small" />
        <Field id="f-regular" size="regular" />
        <Field id="f-large" size="large" />
        <Field id="f-empty" size="regular" text="" />
        <Area id="f-area" text="H " />
        <Area id="f-area2" text={"H\nH "} />
        <Area id="f-blank" text={"H\n"} />
      </Stack>
      <Stack>
        <Area id="f-multi" text={MULTI} lines={4} />
        <Field id="f-long" size="regular" text={LONG} />
        <Area id="f-bidi" text={"H ab \u05d0\u05d1\u05d2 \u05d3\u05d4 cd wraps onto a second line"} lines={2} />
      </Stack>
      <Stack>
        <Area id="f-multi-small" size="small" text={MULTI} lines={5} />
        <Area id="f-multi-large" size="large" text={MULTI} lines={5} />
      </Stack>
    </Page>
  );
};

render(<App />);
