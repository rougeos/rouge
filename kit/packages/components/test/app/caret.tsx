// The caret's height and place against the text (test/caret_height.py, kit/docs/caret.md): a
// text field of each control size and a text area, each holding "H " so that the caret, put at
// the end, stands clear of the glyph whose foot marks the baseline.
import { useState } from "react";
import { render } from "@rouge-kit/react";
import { TextArea, TextInput } from "../../src/index.ts";

function Field({ size }: { size: "small" | "regular" | "large" }) {
  const [v, setV] = useState("H ");
  return <view className="w-40"><TextInput testID={`f-${size}`} label={size} value={v} onChange={setV} size={size} /></view>;
}

function Area() {
  const [v, setV] = useState("H ");
  return <view className="w-40"><TextArea testID="f-area" label="area" value={v} onChange={setV} minLines={2} maxLines={2} /></view>;
}

function App() {
  return (
    <view className="flex flex-col gap-4 p-6 bg-surface-1 w-full h-full">
      <Field size="small" />
      <Field size="regular" />
      <Field size="large" />
      <Area />
    </view>
  );
}

render(<App />);
