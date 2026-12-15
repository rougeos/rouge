// Text: scripts, mixed direction, emoji, a right-to-left field.
import { signal, Text, View } from "nsh";
import { Input } from "nsh/base";

const lines: [string, string][] = [
  ["Arabic", "مرحبا بالعالم، هذا نص عربي."],
  ["Hebrew", "שלום עולם, זהו טקסט בעברית."],
  ["Mixed", "Rouge 1.0 يعمل على Linux و aarch64 (מצוין!)"],
  ["Chinese", "你好，世界。这是简体中文。"],
  ["Japanese", "こんにちは世界。日本語のテキスト。"],
  ["Korean", "안녕하세요 세계. 한국어 텍스트입니다."],
  ["Devanagari", "नमस्ते दुनिया। यह हिन्दी पाठ है।"],
  ["Thai", "สวัสดีชาวโลก นี่คือข้อความภาษาไทย"],
  ["Emoji", "👋🏽 🇫🇷 👨‍👩‍👧‍👦 🧪✨ ❤️‍🔥"],
];

export function TextScreen() {
  const rtl = signal("שלום עולם");
  const ltr = signal("Hello");
  return (
    <View class="flex-1 gap-2 p-4">
      {lines.map(([k, v]) => (
        <View class="flex-row gap-4 rounded-lg bg-white px-3 py-2">
          <Text class="w-28 text-sm text-zinc-500">{k}</Text>
          <Text class="flex-1 text-lg text-zinc-900" testID={`text-${k}`}>{v}</Text>
        </View>
      ))}
      <View class="flex-row gap-3">
        <Input testID="rtl-input" accessibilityLabel="Right-to-left field" value={rtl()} onChange={({ value }) => rtl.set(value)} class="flex-1 rounded-lg border border-zinc-300 bg-white px-3 py-2 text-lg" />
        <Input testID="ltr-input" accessibilityLabel="Left-to-right field" value={ltr()} onChange={({ value }) => ltr.set(value)} class="flex-1 rounded-lg border border-zinc-300 bg-white px-3 py-2 text-lg" />
      </View>
      <Text testID="rtl-echo">{`RTL value: ${rtl()} | LTR value: ${ltr()}`}</Text>
    </View>
  );
}
