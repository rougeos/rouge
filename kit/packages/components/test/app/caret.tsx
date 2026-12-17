// The caret's height and place against the text (test/caret_height.py, kit/docs/caret.md): a
// text field of each control size and a text area, each holding "H " so that the caret, put at
// the end, stands clear of the glyph whose foot marks the baseline; an empty field, whose caret
// must stand where a field with text puts it; and two text areas whose caret is on the second
// line, one after "H ", one on a blank line, which must be the same.
import { useState } from "react";
import { render } from "@rouge-kit/react";
import { TextArea, TextInput } from "../../src/index.ts";

function Field({ id, size, text = "H " }: { id: string; size: "small" | "regular" | "large"; text?: string }) {
  const [v, setV] = useState(text);
  return <view className="w-40"><TextInput testID={id} label={size} value={v} onChange={setV} size={size} /></view>;
}

function Area({ id, text }: { id: string; text: string }) {
  const [v, setV] = useState(text);
  return <view className="w-40"><TextArea testID={id} label="area" value={v} onChange={setV} minLines={2} maxLines={2} /></view>;
}

function App() {
  return (
    <view className="flex flex-col gap-4 p-6 bg-surface-1 w-full h-full">
      <Field id="f-small" size="small" />
      <Field id="f-regular" size="regular" />
      <Field id="f-large" size="large" />
      <Field id="f-empty" size="regular" text="" />
      <Area id="f-area" text="H " />
      <Area id="f-area2" text={"H\nH "} />
      <Area id="f-blank" text={"H\n"} />
    </view>
  );
}

render(<App />);
