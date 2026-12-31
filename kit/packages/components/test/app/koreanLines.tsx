// Where lines of Korean break (test/korean_lines.py; T2236): each case is a text that wraps in a
// box of a given width, beside the same words with their lines given by hand in a box of the same
// width. The two must be the same picture. (`han` gives the break with a space, not a new line: a
// line of its own would pick its Korean letters' font without the Chinese before it.) The Chinese and Japanese cases hold that their lines
// are where they were before Korean broke at its spaces.
import type { FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { TextArea } from "../../src/index.ts";

//
// Constants.
//

interface Case {
  readonly id: string;
  readonly width: number;
  readonly text: string;
  readonly lines: string;
}

const SENTENCE = "오늘은 날씨가 정말 좋아서 산책을 갔어요";
const SENTENCE_LINES = "오늘은 날씨가\n정말 좋아서\n산책을 갔어요";
// The last line a clamp keeps is cut where its ellipsis leaves room, inside a word too: only the
// first line's end is given by hand.
const CLAMP_LINES = "오늘은 날씨가\n정말 좋아서 산책을 갔어요";
const LONG = "대한민국임시정부수립기념사업회";
const LONG_LINES = "대한민국임시정부\n수립기념사업회";

const LABELS: readonly Case[] = [
  { id: "words", width: 135, text: SENTENCE, lines: SENTENCE_LINES },
  { id: "long", width: 150, text: `우리 ${LONG}`, lines: `우리\n${LONG_LINES}` },
  { id: "latin", width: 150, text: "가나다라 iPhone을", lines: "가나다라\niPhone을" },
  { id: "digits", width: 140, text: "가나다라 3456개", lines: "가나다라\n3456개" },
  { id: "after-bracket", width: 155, text: "가나다라 (Seoul)은", lines: "가나다라\n(Seoul)은" },
  { id: "before-bracket", width: 150, text: "가나다라 서울(Seoul)", lines: "가나다라\n서울(Seoul)" },
  { id: "percent", width: 143, text: "가나다라 500%를", lines: "가나다라\n500%를" },
  { id: "quotes", width: 150, text: "가나다라 “안녕”이라고", lines: "가나다라\n“안녕”이라고" },
  { id: "full-stop", width: 126, text: "가나다라 마바사.", lines: "가나다라\n마바사." },
  { id: "han", width: 150, text: "我们喜欢泡菜김치맛", lines: "我们喜欢泡菜 김치맛" },
  { id: "chinese", width: 150, text: "今天天气很好我们一起去公园散步吧", lines: "今天天气很好我\n们一起去公园散\n步吧" },
  { id: "chinese-comma", width: 150, text: "今天天气很好我，们去公园", lines: "今天天气很好\n我，们去公园" },
  { id: "japanese", width: 150, text: "東京の空はとても青くてきれいです", lines: "東京の空はとて\nも青くてきれい\nです" },
];

// The areas' text is 13 points with 8 of padding and a hairline at each side.
const AREAS: readonly Case[] = [
  { id: "area-words", width: 108, text: SENTENCE, lines: SENTENCE_LINES },
  { id: "area-long", width: 116, text: LONG, lines: LONG_LINES },
  { id: "area-latin", width: 116, text: "mmmmmmmmmmmmmmmm", lines: "mmmmmmmm\nmmmmmmmm" },
  { id: "area-typed", width: 108, text: "", lines: SENTENCE_LINES },
];

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-row
  gap-6
  p-4
  w-full
  h-full
  bg-surface-1
`;

const Column = tiwi.view`
  flex
  flex-col
  items-start
  gap-2
`;

const Pair = tiwi.view`
  flex
  flex-row
  items-start
  gap-4
`;

const Box = tiwi.view``;

const Line = tiwi.text`
  text-[20px]
  whitespace-normal
`;

const Clamped = tiwi(Line)`
  line-clamp-2
`;

const Strong = tiwi.text`
  font-semibold
`;

const Area = tiwi.view``;

//
// Component.
//

const Label: FC<{ readonly value: Case }> = props => {
  const { value } = props;

  return (
    <Pair>
      <Box testID={value.id} style={{ w: value.width }}><Line>{value.text}</Line></Box>
      <Box testID={`${value.id}-want`} style={{ w: value.width }}><Line>{value.lines}</Line></Box>
    </Pair>
  );
};

const App: FC = () => (
  <Page>
    <Column>
      {LABELS.slice(0, 7).map(value => <Label key={value.id} value={value} />)}
    </Column>
    <Column>
      {LABELS.slice(7).map(value => <Label key={value.id} value={value} />)}
      <Pair>
        <Box testID="rich" className="w-[135px]"><Line>오늘은 <Strong>날씨가</Strong> 정말 좋아서 산책을 갔어요</Line></Box>
        <Box testID="rich-want" className="w-[135px]"><Line>오늘은 <Strong>날씨가</Strong>{"\n정말 좋아서\n산책을 갔어요"}</Line></Box>
      </Pair>
    </Column>
    <Column>
      <Pair>
        <Box testID="clamp" className="w-[135px]"><Clamped>{SENTENCE}</Clamped></Box>
        <Box testID="clamp-want" className="w-[135px]"><Clamped>{CLAMP_LINES}</Clamped></Box>
      </Pair>
      {AREAS.map(value => (
        <Pair key={value.id}>
          <Area testID={value.id} style={{ w: value.width }}><TextArea label={value.id} isGrowing spelling="off" testID={`${value.id}-field`} defaultValue={value.text} /></Area>
          <Area testID={`${value.id}-want`} style={{ w: value.width }}><TextArea label={`${value.id} by hand`} isGrowing spelling="off" defaultValue={value.lines} /></Area>
        </Pair>
      ))}
      {/* Pressed once the typed text is in, so that no compared area has the caret. */}
      <Area style={{ w: 116 }}><TextArea label="elsewhere" isGrowing spelling="off" testID="elsewhere" /></Area>
    </Column>
  </Page>
);

render(<App />);
