// The text screen: scripts and directions, an emoji line, a right-to-left field, an input-method field and a
// field of Japanese words with no space between them (a double-click selects one: the image's check that the
// system's word dictionaries are found, T299).
import { useState, type FC } from "react";
import { t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { Column } from "./column";
import { Field } from "./field";
import { Row } from "./row";


//
// Constants.
//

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

// The word 東京 five times: with ICU a double-click selects 東京, without it one ideograph.
const JAPANESE_WORDS = "東京東京東京東京東京";

//
// Style.
//

const Screen = tiwi(Column)`
  gap-3
`;

const Sample = tiwi(Row)`
  items-center
  gap-3
`;

const SampleName = tiwi.text`
  text-xs
  text-muted
  w-24
`;

const SampleText = tiwi.text`
  text-base
  text-ink
`;

const Caption = tiwi.text`
  text-xs
  text-muted

  ${{
    spaced: "mt-2",
  }}
`;

//
// Component.
//

export const TextScreen: FC = () => {
  const [rtl, setRtl] = useState("مرحبا بالعالم");
  const [ime, setIme] = useState("");
  const [japanese, setJapanese] = useState(JAPANESE_WORDS);
  return (
    <Screen>
      {SAMPLES.map(([name, sample]) => (
        <Sample key={name}>
          <SampleName>{name}</SampleName>
          <SampleText testID={`sample-${name}`}>{sample}</SampleText>
        </Sample>
      ))}
      <Caption $spaced>Right-to-left field</Caption>
      <Field testID="rtl-field" label="Arabic text" value={rtl} onChangeText={setRtl} className="w-[460px]" />
      <Caption>Input-method field</Caption>
      <Field testID="ime-field" label="Input method text" placeholder="Type with an input method" value={ime} onChangeText={setIme} className="w-[460px]" />
      <Caption>
        <Tr>Japanese words</Tr>
      </Caption>
      <Field testID="ja-field" label={t`Japanese words`} value={japanese} onChangeText={setJapanese} className="w-[460px]" />
    </Screen>
  );
};
