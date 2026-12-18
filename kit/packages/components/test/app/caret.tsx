// The caret's height and place against the text (test/caret_height.py, kit/docs/caret.md): a
// text field of each control size and a text area, each holding "H " so that the caret, put at
// the end, stands clear of the glyph whose foot marks the baseline; an empty field, whose caret
// must stand where a field with text puts it; and two text areas whose caret is on the second
// line, one after "H ", one on a blank line, which must be the same. And a text area of several
// lines (a paragraph that wraps, a blank line, a last line) for the selection over several lines,
// and one whose first line mixes directions (several boxes on one line).
import { useState } from "react";
import { render } from "@rouge-kit/react";
import { TextArea, TextInput } from "../../src/index.ts";

function Field({ id, size, text = "H " }: { id: string; size: "small" | "regular" | "large"; text?: string }) {
  const [v, setV] = useState(text);
  return <view className="w-40"><TextInput testID={id} label={size} value={v} onChange={setV} size={size} /></view>;
}

function Area({ id, text, lines = 2 }: { id: string; text: string; lines?: number }) {
  const [v, setV] = useState(text);
  return <view className="w-40"><TextArea testID={id} label="area" value={v} onChange={setV} minLines={lines} maxLines={lines} /></view>;
}

function App() {
  return (
    <view className="flex flex-row gap-4 p-6 bg-surface-1 w-full h-full">
      <view className="flex flex-col gap-4">
        <Field id="f-small" size="small" />
        <Field id="f-regular" size="regular" />
        <Field id="f-large" size="large" />
        <Field id="f-empty" size="regular" text="" />
        <Area id="f-area" text="H " />
        <Area id="f-area2" text={"H\nH "} />
        <Area id="f-blank" text={"H\n"} />
      </view>
      <view className="flex flex-col gap-4">
        <Area id="f-multi" text={"H the first line wraps onto a second\n\nH last"} lines={4} />
        <Area id="f-bidi" text={"H ab \u05d0\u05d1\u05d2 \u05d3\u05d4 cd wraps onto a second line"} lines={2} />
      </view>
    </view>
  );
}

render(<App />);
