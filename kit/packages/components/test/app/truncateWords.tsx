// A long name over two lines (test/truncate_middle.py, T1603): the first line is the whole name's
// own, broken at its words, and the cut is on the second. Each name is drawn with line-clamp-2 and
// truncate-middle, 96 pt wide, at 13 pt (one at the launcher's 12 pt), beside what it is to be made of.
//   tmw-NAME        the name, cut.
//   tmw-NAME-whole  the name with line-clamp-2 alone: its first line is the one to have.
//   tmw-NAME-first  that line written out.
//   tmw-NAME-K      the second line with K letters of the rest before the ellipsis and the name's
//                   last ten after it, and tmw-NAME-K-w the same at its own width.
import type { FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

// `first` is the line that line-clamp-2 alone draws first; `skipped` the letters between the lines.
const WORDS = {
  rental: { name: "Rental agreement, signed copy.pdf", first: "Rental", skipped: 1, isSmall: false },
  remote: { name: "Remote Connection Manager", first: "Remote", skipped: 1, isSmall: true },
  korean: { name: "계약서 사본 최종 검토 결과 보고 rev 12.pdf", first: "계약서 사본 최종", skipped: 1, isSmall: false },
  chinese: { name: "季度销售报告最终审核版本内容汇总 rev 12.pdf", first: "季度销售报告", skipped: 0, isSmall: false },
  long: { name: "Electroencephalographyresultsarchive.pdf", first: "Electroenceph", skipped: 0, isSmall: false },
} as const;
type Word = keyof typeof WORDS;
const KEYS = Object.keys(WORDS) as Word[];
const KEPT = Array.from({ length: 12 }, (_, i) => i + 1);
const TAIL = 10;

const lettersOf = (text: string) => Array.from(new Intl.Segmenter().segment(text), s => s.segment);

const secondLine = (word: Word, kept: number) => {
  const { name, first, skipped } = WORDS[word];
  const head = lettersOf(name.slice(first.length + skipped)).slice(0, kept).join("").trimEnd();
  return `${head}…${lettersOf(name).slice(-TAIL).join("")}`;
};

//
// Props.
//

interface CutsProps {
  readonly word: Word;
}

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-row
  gap-4
  p-4
  w-full
  h-full
  bg-surface-1
`;

const Column = tiwi.view`
  flex
  flex-col
  gap-0.5
  shrink-0
`;

const Box = tiwi.view`
  flex
  flex-row
  w-[96px]
  py-1
  shrink-0
  overflow-hidden
  text-sm
`;

const SmallBox = tiwi(Box)`
  text-xs
`;

const Cut = tiwi.text`
  w-full
  text-primary
  line-clamp-2
  truncate-middle
`;

const Whole = tiwi.text`
  w-full
  text-primary
  line-clamp-2
`;

const Plain = tiwi.text`
  w-full
  text-primary
`;

// Drawn, one over the other: what is not drawn has no place in the inspect tree.
const Widths = tiwi.view`
  relative
  w-[280px]
  h-5
  shrink-0
`;

const OwnWidth = tiwi.text`
  absolute
  top-0
  start-0
  text-sm
  text-secondary
`;

const SmallOwnWidth = tiwi.text`
  absolute
  top-0
  start-0
  text-xs
  text-secondary
`;

//
// Component.
//

const Cuts: FC<CutsProps> = props => {
  const { word } = props;
  const { name, first, isSmall } = WORDS[word];
  const Sized = isSmall ? SmallBox : Box;

  return (
    <Column>
      <Sized testID={`tmw-${word}`}><Cut>{name}</Cut></Sized>
      <Sized testID={`tmw-${word}-whole`}><Whole>{name}</Whole></Sized>
      <Sized testID={`tmw-${word}-first`}><Plain>{first}</Plain></Sized>
      {KEPT.map(kept => (
        <Sized key={kept} testID={`tmw-${word}-${kept}`}>
          <Plain>{secondLine(word, kept)}</Plain>
        </Sized>
      ))}
    </Column>
  );
};

const App: FC = () => {
  return (
    <Page>
      {KEYS.map(word => <Cuts key={word} word={word} />)}
      <Widths>
        {KEYS.flatMap(word => KEPT.map(kept => {
          const Width = WORDS[word].isSmall ? SmallOwnWidth : OwnWidth;
          return <Width key={`${word}-${kept}`} testID={`tmw-${word}-${kept}-w`}>{secondLine(word, kept)}</Width>;
        }))}
      </Widths>
    </Page>
  );
};

render(<App />);
