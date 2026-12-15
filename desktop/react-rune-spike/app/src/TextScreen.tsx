import { useState } from "react";
import { Field } from "./ui";

const SAMPLES: [string, string][] = [
  ["Latin", "The quick brown fox jumps over the lazy dog."],
  ["Arabic", "مرحبا بالعالم، هذا نص عربي للاختبار."],
  ["Hebrew", "שלום עולם, זהו טקסט בעברית."],
  ["Mixed", "Rouge يدعم العربية and English in one line (123)."],
  ["Chinese", "你好，世界。这是中文文本。"],
  ["Japanese", "こんにちは世界。日本語のテキスト。"],
  ["Korean", "안녕하세요 세계. 한국어 텍스트입니다. 가나다라마바사"],
  ["Devanagari", "नमस्ते दुनिया। यह हिन्दी पाठ है।"],
  ["Thai", "สวัสดีชาวโลก นี่คือข้อความภาษาไทย"],
  ["Emoji", "Emoji: 😀 👍🏽 👩‍👩‍👧 🇫🇷 ❤️"],
];

export function TextScreen() {
  const [rtl, setRtl] = useState("مرحبا بالعالم");
  const [ime, setIme] = useState("");
  return (
    <view className="flex flex-col gap-3">
      {SAMPLES.map(([name, sample]) => (
        <view key={name} className="flex items-center gap-3">
          <text className="text-xs text-muted w-24">{name}</text>
          <text testID={`sample-${name}`} className="text-base text-ink">{sample}</text>
        </view>
      ))}
      <text className="text-xs text-muted mt-2">Right-to-left field</text>
      <Field testID="rtl-field" label="Arabic text" value={rtl} onChangeText={setRtl} className="w-[460px]" />
      <text className="text-xs text-muted">Input-method field</text>
      <Field testID="ime-field" label="Input method text" placeholder="Type with an input method" value={ime} onChangeText={setIme} className="w-[460px]" />
    </view>
  );
}
