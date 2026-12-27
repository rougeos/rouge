// Fade truncation (test/truncate_fade.py; packages/style/README.md, "Fade truncation"): one-line
// texts that fade where they are cut, each in a row 160 pt wide padded 4 pt above and below, so
// that a picture of the row reads the ground in its padding and the ink in its text, column by
// column. The same rows on an opaque ground and on a translucent one (a white or black pane at
// 40% over a red to blue ramp), in either appearance.
//   tf-cut       a title much too long for its row: cut and faded at its end (the right).
//   tf-ellipsis  the same title with `truncate`: an ellipsis at its end, the comparison.
//   tf-ref       tf-cut's title drawn whole and clipped hard by its row: the same glyphs in the
//                same places, so the ratio of tf-cut's ink to its ink is the fade, column by
//                column.
//   tf-fits      a short title with `truncate-fade`: drawn whole, no fade.
//   tf-fits-plain the same title with nothing: the picture tf-fits must equal.
//   tf-rtl       a Hebrew title too long for its row: cut and faded at its end (the left).
//   tf-long      tf-cut with truncate-fade-8: a 32 pt fade.
//   tf-clamp     a longer title wrapped with line-clamp-2 and truncate-fade: two lines, the second
//                fading out at its own end.
//   tf-clamp-rtl the same in Hebrew: the second line fades at its left.
//   tf-clamp-fits a title that fits in two lines, with the same classes: drawn as the same
//                clamp without the fade (tf-clamp-fits-plain).
//   tf-just      a title in a box exactly as wide as itself, with `truncate-fade`: drawn whole.
//   tf-just-plain the same with nothing: the picture tf-just must equal.
// And the library's controls with names too long for them, on both grounds (names-*): a List
// whose first row is selected in the accent, a two-line List, a Sidebar and a Table, each with a
// Latin name, a Hebrew one and one that fits.
// Then two lists of 400 such titles, one with the fade (tf-list-fade) and one with the ellipsis
// (tf-list-plain), for the cost (tests/bench/truncate_fade.py).
import type { FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { List as Names, SelectionLookContext, Sidebar, Table, type TableColumn } from "@rouge-kit/components";

//
// Types.
//

type Ground = "opaque" | "glass";

//
// Constants.
//

const LONG = "A title much too long for its row";
const SHORT = "Short";
const HEBREW = "כותרת ארוכה מדי בשביל השורה שלה";
const CLAMPED = `${LONG}, wrapped onto a second line and then cut short`;
const CLAMPED_HEBREW = "כותרת ארוכה מדי בשביל השורה שלה, שעוברת לשורה שנייה ואז נחתכת באמצע";
// The controls' names, by the row's id.
const NAMES = [
  { id: "long", name: LONG },
  { id: "he", name: HEBREW },
  { id: "short", name: SHORT },
] as const;
const ITEMS = NAMES.map(n => ({ id: n.id, title: n.name }));
const TWO_LINE = NAMES.map(n => ({ id: n.id, title: n.name, subtitle: n.name }));
const SECTIONS = [{ id: "s", items: NAMES.map(n => ({ id: n.id, label: n.name })) }];
const COLUMNS: TableColumn<(typeof NAMES)[number]>[] = [{ id: "name", title: "Name", value: n => n.name, flex: 1 }];
const ROWS = Array.from({ length: 400 }, (_, i) => `${i + 1}. ${LONG}, and then some more words`);

//
// Props.
//

interface RowsProps {
  readonly ground: Ground;
}

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-row
  gap-6
  p-6
  w-full
  h-full
  bg-surface-1
`;

const Column = tiwi.view`
  flex
  flex-col
  gap-2
  shrink-0
`;

const Glass = tiwi.view`
  flex
  flex-col
  gap-2
  shrink-0
  bg-linear-to-r
  from-[#e04040]
  to-[#4060e0]
`;

const Pane = tiwi.view`
  flex
  flex-col
  gap-2
  bg-white/40
  dark:bg-black/40
`;

const Row = tiwi.view`
  flex
  flex-row
  w-[160px]
  py-1
  shrink-0
`;

const ClipRow = tiwi.view`
  flex
  flex-row
  w-[160px]
  py-1
  shrink-0
  overflow-hidden
`;

const Whole = tiwi.text`
  text-sm
  text-primary
  shrink-0
`;

const Cut = tiwi.text`
  text-sm
  text-primary
  truncate-fade
`;

const Ellipsis = tiwi.text`
  text-sm
  text-primary
  truncate
`;

const Plain = tiwi.text`
  text-sm
  text-primary
`;

const Long = tiwi.text`
  text-sm
  text-primary
  truncate-fade-8
`;

const Clamped = tiwi.text`
  w-[160px]
  shrink-0
  text-sm
  text-primary
  whitespace-normal
  line-clamp-2
  truncate-fade
`;

const ClampedPlain = tiwi.text`
  w-[160px]
  shrink-0
  text-sm
  text-primary
  whitespace-normal
  line-clamp-2
`;

const List = tiwi.scroll`
  w-[180px]
  h-[600px]
  shrink-0
`;

const ListRow = tiwi.view`
  flex
  flex-row
  w-[160px]
  h-[22px]
  shrink-0
`;

const Controls = tiwi.view`
  flex
  flex-col
  w-[180px]
  shrink-0
`;

const Box = tiwi.view`
  flex
  flex-col
  h-[170px]
  shrink-0
`;

const JustRow = tiwi.view`
  flex
  flex-row
  self-start
  py-1
  shrink-0
`;

//
// Component.
//

const Library: FC<RowsProps> = props => {
  const { ground } = props;
  const id = (name: string) => (ground === "opaque" ? name : `${name}-glass`);

  return (
    <SelectionLookContext.Provider value={{ focus: true }}>
      <Controls>
        <Box><Names label="Names" items={ITEMS} defaultSelected={["long"]} look="accent" testID={id("names-list")} /></Box>
        <Box><Names label="Names on two lines" items={TWO_LINE} testID={id("names-two")} /></Box>
        <Box><Sidebar label="Names in a sidebar" sections={SECTIONS} testID={id("names-side")} /></Box>
        <Box><Table label="Names in a table" rows={NAMES} rowKey={n => n.id} columns={COLUMNS} testID={id("names-table")} /></Box>
      </Controls>
    </SelectionLookContext.Provider>
  );
};

const Rows: FC<RowsProps> = props => {
  const { ground } = props;
  const id = (name: string) => (ground === "opaque" ? name : `${name}-glass`);

  return (
    <>
      <Row testID={id("tf-cut")}><Cut testID={id("tf-cut-text")}>{LONG}</Cut></Row>
      <ClipRow testID={id("tf-ref")}><Whole>{LONG}</Whole></ClipRow>
      <Row testID={id("tf-ellipsis")}><Ellipsis testID={id("tf-ellipsis-text")}>{LONG}</Ellipsis></Row>
      <Row testID={id("tf-fits")}><Cut>{SHORT}</Cut></Row>
      <Row testID={id("tf-fits-plain")}><Plain>{SHORT}</Plain></Row>
      <Row testID={id("tf-rtl")}><Cut testID={id("tf-rtl-text")}>{HEBREW}</Cut></Row>
      <JustRow testID={id("tf-just")}><Cut>{LONG.slice(0, 16)}</Cut></JustRow>
      <JustRow testID={id("tf-just-plain")}><Plain>{LONG.slice(0, 16)}</Plain></JustRow>
      <Row testID={id("tf-long")}><Long>{LONG}</Long></Row>
      <Row testID={id("tf-clamp")}><Clamped testID={id("tf-clamp-text")}>{CLAMPED}</Clamped></Row>
      <Row testID={id("tf-clamp-rtl")}><Clamped>{CLAMPED_HEBREW}</Clamped></Row>
      <Row testID={id("tf-clamp-fits")}><Clamped>{LONG}</Clamped></Row>
      <Row testID={id("tf-clamp-fits-plain")}><ClampedPlain>{LONG}</ClampedPlain></Row>
    </>
  );
};

const App: FC = () => {
  return (
    <Page>
      <Column>
        <Rows ground="opaque" />
      </Column>
      <Library ground="opaque" />
      <Glass>
        <Pane>
          <Rows ground="glass" />
        </Pane>
      </Glass>
      <Glass>
        <Pane>
          <Library ground="glass" />
        </Pane>
      </Glass>
      <List testID="tf-list-fade">
        {ROWS.map(t => <ListRow key={t}><Cut>{t}</Cut></ListRow>)}
      </List>
      <List testID="tf-list-plain">
        {ROWS.map(t => <ListRow key={t}><Ellipsis>{t}</Ellipsis></ListRow>)}
      </List>
    </Page>
  );
};

render(<App />);
