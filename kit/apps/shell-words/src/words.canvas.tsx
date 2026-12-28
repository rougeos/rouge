// The list of words on the canvas (T1922), as it ships. The compositor's
// part (where it stands, and when it is seen) is not here.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { WordList } from "./wordList.tsx";

//
// Constants.
//

/** What pinyin offers for "ni", and for the letters of a whole sentence. */
const NI = ["你", "尼", "呢", "泥", "拟", "逆", "妮", "腻", "倪"];
const SENTENCE = ["今天天气很好我们出去走走吧", "今天天气", "今天", "金天", "进天", "近", "今", "进", "金"];

//
// Props.
//

interface Shown {
  /** The line that is being typed, with what is unfinished in it. */
  readonly line: string;
  readonly rows: readonly string[];
  readonly marked: number;
  readonly text: string | undefined;
  readonly hasBefore: boolean;
  readonly hasAfter: boolean;
}

interface CaseProps {
  readonly shown: Shown;
}

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  items-start
  gap-1
  p-6
  w-[360px]
  h-[320px]
  bg-surface-1
`;

const Line = tiwi.text`
  text-sm
  text-primary
`;

//
// Component.
//

const Case: FC<CaseProps> = props => {
  const { line, rows, marked, text, hasBefore, hasAfter } = props.shown;

  return (
    <Page role="none">
      <Line>{line}</Line>
      <WordList rows={rows} marked={marked} text={text} hasBefore={hasBefore} hasAfter={hasAfter} testID="words" onPick={() => {}} />
    </Page>
  );
};

//
// Entries.
//

const show = (title: string, shown: Shown) => entry(`Words: ${title}`, () => <Case shown={shown} />, { group: "Desktop/Typing", size: "content" });

export const First = show("the first page", { line: "ni", rows: NI, marked: 0, text: undefined, hasBefore: false, hasAfter: true });
export const Later = show("a later page, the third marked", { line: "ni", rows: NI, marked: 2, text: undefined, hasBefore: true, hasAfter: true });
export const Few = show("three, and no more", { line: "nv", rows: ["女", "钕", "恧"], marked: 0, text: undefined, hasBefore: false, hasAfter: false });
export const Sentence = show("a sentence", { line: "jin tian tian qi hen hao", rows: SENTENCE, marked: 0, text: undefined, hasBefore: false, hasAfter: true });
export const Typed = show("in an app that does not show what is typed", { line: "", rows: NI, marked: 0, text: "ni", hasBefore: false, hasAfter: true });
