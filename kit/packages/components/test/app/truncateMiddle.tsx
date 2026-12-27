// Middle truncation (test/truncate_middle.py; packages/style/README.md, "Middle truncation"): file
// names too long for their boxes, cut with `truncate-middle`, beside every cut that could have been
// made, written out as plain text. The check takes the longest of those that fits and asks for the
// same picture, so it says where the renderer cut without reading it from the renderer.
//   tm-NAME        the name in a box 150 pt wide, with truncate-middle.
//   tm-NAME-K      the same box with the text of K letters: half before the ellipsis, half after
//                  (the odd one before), the spaces beside it left out.
//   tm-NAME-K-w    that text at its own width, all of them in one place at the end of the page.
//   tm-end-NAME    the two revisions with `truncate`, which cannot tell them apart.
//   tm-fits        a name that fits, with truncate-middle, and tm-fits-plain without.
//   tm-clamp-NAME  the two revisions with line-clamp-2 and truncate-middle, 84 pt wide, and
//                  tm-clamp-end-NAME with line-clamp-2 alone.
//   tm-table       a table whose name column cuts in the middle, and tm-list a list that does; a
//                  tooltip shows the whole of the name the pointer rests on.
import type { FC } from "react";
import { List, Table, type TableColumn } from "@rouge-kit/components";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { t } from "@rouge-kit/intl";

//
// Constants.
//

const NAMES = {
  one: "North coast survey 2026 rev 1.pdf",
  two: "North coast survey 2026 rev 2.pdf",
  // Joined emoji, a skin tone, a flag and letters with a separate accent: each is one letter.
  marks: "E\u0301te\u0301 👩‍💻👍🏽 re\u0301sume\u0301 de l\u2019e\u0301quipe 🇫🇷👨‍👩‍👧 re\u0301v.pdf",
  hebrew: "סקר החוף הצפוני לשנת 2026 גרסה 2.pdf",
} as const;
type Name = keyof typeof NAMES;
const KEYS = Object.keys(NAMES) as Name[];
const SHORT = "Notes.txt";

/** The letters kept, from the fewest to the most that a box 150 pt wide could hold. */
const KEPT = Array.from({ length: 24 }, (_, i) => i + 8);

// The two revisions and another kind of file, then enough more names to scroll.
const ROWS = [
  { id: "one", name: NAMES.one },
  { id: "two", name: NAMES.two },
  { id: "text", name: NAMES.two.replace(".pdf", ".txt") },
  ...Array.from({ length: 40 }, (_, i) => ({ id: `more${i}`, name: `South coast survey 2026 sheet ${i + 1}.pdf` })),
];
const COLUMNS: readonly TableColumn<(typeof ROWS)[number]>[] = [
  // Resizable: the cells of such a column have an id each, which the check reads them by.
  { id: "name", title: "Name", width: 150, isResizable: true, value: row => row.name, cut: "middle" },
  { id: "kind", title: "Kind", width: 60, isResizable: true, value: () => "File" },
];

const cutTo = (name: string, kept: number) => {
  const letters = Array.from(new Intl.Segmenter().segment(name), s => s.segment);
  const after = Math.floor(kept / 2);
  return `${letters.slice(0, kept - after).join("").trimEnd()}…${letters.slice(letters.length - after).join("").trimStart()}`;
};

//
// Props.
//

interface CutsProps {
  readonly name: Name;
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
  w-[150px]
  py-0.5
  shrink-0
  overflow-hidden
`;

const NarrowBox = tiwi.view`
  flex
  flex-row
  w-[84px]
  py-1
  shrink-0
  overflow-hidden
`;

const Middle = tiwi.text`
  w-full
  text-sm
  text-primary
  truncate-middle
`;

const End = tiwi.text`
  w-full
  text-sm
  text-primary
  truncate
`;

const Plain = tiwi.text`
  w-full
  text-sm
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

const Clamped = tiwi.text`
  w-full
  text-sm
  text-primary
  line-clamp-2
  truncate-middle
`;

const ClampedEnd = tiwi.text`
  w-full
  text-sm
  text-primary
  line-clamp-2
`;

const Sized = tiwi.view`
  flex
  w-[240px]
  h-[120px]
  shrink-0
`;

//
// Component.
//

const Cuts: FC<CutsProps> = props => {
  const { name } = props;

  return (
    <Column>
      <Box testID={`tm-${name}`}><Middle testID={`tm-${name}-text`}>{NAMES[name]}</Middle></Box>
      {KEPT.map(kept => (
        <Box key={kept} testID={`tm-${name}-${kept}`}>
          <Plain>{cutTo(NAMES[name], kept)}</Plain>
        </Box>
      ))}
    </Column>
  );
};

const App: FC = () => {
  return (
    <Page>
      {KEYS.map(name => <Cuts key={name} name={name} />)}
      <Column>
        <Box testID="tm-end-one"><End>{NAMES.one}</End></Box>
        <Box testID="tm-end-two"><End>{NAMES.two}</End></Box>
        <Box testID="tm-fits"><Middle>{SHORT}</Middle></Box>
        <Box testID="tm-fits-plain"><Plain>{SHORT}</Plain></Box>
        <NarrowBox testID="tm-clamp-one"><Clamped testID="tm-clamp-one-text">{NAMES.one}</Clamped></NarrowBox>
        <NarrowBox testID="tm-clamp-two"><Clamped>{NAMES.two}</Clamped></NarrowBox>
        <NarrowBox testID="tm-clamp-end-one"><ClampedEnd>{NAMES.one}</ClampedEnd></NarrowBox>
        <NarrowBox testID="tm-clamp-end-two"><ClampedEnd>{NAMES.two}</ClampedEnd></NarrowBox>
        <Sized><Table label={t`Files`} rows={ROWS} rowKey={row => row.id} columns={COLUMNS} testID="tm-table" /></Sized>
        <Widths>
          {KEYS.flatMap(name => KEPT.map(kept => (
            <OwnWidth key={`${name}-${kept}`} testID={`tm-${name}-${kept}-w`}>{cutTo(NAMES[name], kept)}</OwnWidth>
          )))}
        </Widths>
        <Sized><List label={t`Files`} items={ROWS.map(row => ({ id: row.id, title: row.name }))} titleCut="middle" testID="tm-list" /></Sized>
      </Column>
    </Page>
  );
};

render(<App />);
