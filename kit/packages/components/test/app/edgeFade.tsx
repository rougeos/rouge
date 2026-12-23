// The edge fade (test/edge_fade.py; packages/style/README.md, "Edge fade"): boxes 160 pt wide that
// fade what they contain toward their end side, each holding bars of the ink color wider than the
// box, so that a picture reads the fade column by column. The same boxes on an opaque ground and
// on a translucent one (a white or black pane at 40% over a red to blue ramp), in either
// appearance.
//   ef-end       edge-fade-e-6: one bar 20 pt tall, faded over its last 24 pt.
//   ef-inset     and edge-fade-inset-e-10: the fade ends 40 pt before the edge, clear after it.
//   ef-band      and edge-fade-band-e-b-5: three bars 20 pt tall stacked; only the bottom one (the
//                band, 20 pt from the bottom) takes the fade and the inset, the two above run to
//                the edge.
//   ef-straddle  the same classes over one bar 60 pt tall: a single piece whose centre is above
//                the band, so it is not faded at all (the band's limit, shown on purpose).
//   ef-text      the notification case: three one-line texts, the last one fading out 40 pt
//                before the end (where the controls would be), the lines above whole;
//                ef-text-plain the same texts clipped plainly.
// Then two lists of 400 rows, each row a text with the notification's fade (ef-list-fade) or
// without (ef-list-plain), for the cost (tests/bench/edge_fade.py).
import type { FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Types.
//

type Ground = "opaque" | "glass";

//
// Constants.
//

const NOTE = ["Your build finished in four minutes.", "All the checks passed on both machines.", "Open it to see what changed in the build"];
const ROWS = Array.from({ length: 400 }, (_, i) => `${i + 1}. A message long enough to run under the controls`);

//
// Props.
//

interface BoxesProps {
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
  gap-3
  shrink-0
`;

const Glass = tiwi.view`
  flex
  flex-col
  shrink-0
  bg-linear-to-r
  from-[#e04040]
  to-[#4060e0]
`;

const Pane = tiwi.view`
  flex
  flex-col
  gap-3
  bg-white/40
  dark:bg-black/40
`;

const Slot = tiwi.view`
  flex
  flex-col
  w-[160px]
  py-1
  shrink-0
`;

const End = tiwi.view`
  flex
  flex-col
  w-[160px]
  edge-fade-e-6
`;

const Inset = tiwi.view`
  flex
  flex-col
  w-[160px]
  edge-fade-e-6
  edge-fade-inset-e-10
`;

const Band = tiwi.view`
  flex
  flex-col
  w-[160px]
  edge-fade-e-6
  edge-fade-inset-e-10
  edge-fade-band-e-b-5
`;

const Bar = tiwi.view`
  w-[300px]
  h-[20px]
  shrink-0
  bg-black
  dark:bg-white
`;

const TallBar = tiwi.view`
  w-[300px]
  h-[60px]
  shrink-0
  bg-black
  dark:bg-white
`;

const Note = tiwi.view`
  flex
  flex-col
  w-[160px]
  edge-fade-e-6
  edge-fade-inset-e-10
  edge-fade-band-e-b-5
`;

const PlainNote = tiwi.view`
  flex
  flex-col
  w-[160px]
  overflow-hidden
`;

const Line = tiwi.text`
  text-sm
  text-primary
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

const RowNote = tiwi.text`
  min-w-0
  shrink
  text-sm
  text-primary
  edge-fade-e-6
  edge-fade-inset-e-10
  edge-fade-band-e-b-5
`;

const RowPlain = tiwi.text`
  min-w-0
  shrink
  text-sm
  text-primary
  overflow-hidden
`;

//
// Component.
//

const Boxes: FC<BoxesProps> = props => {
  const { ground } = props;
  const id = (name: string) => (ground === "opaque" ? name : `${name}-glass`);

  return (
    <>
      <Slot testID={id("ef-end")}><End><Bar /></End></Slot>
      <Slot testID={id("ef-inset")}><Inset><Bar /></Inset></Slot>
      <Slot testID={id("ef-band")}><Band><Bar /><Bar /><Bar /></Band></Slot>
      <Slot testID={id("ef-straddle")}><Band><TallBar /></Band></Slot>
      <Slot testID={id("ef-text")}>
        <Note>{NOTE.map((t, i) => <Line key={t} testID={i === 2 ? id("ef-text-last") : undefined}>{t}</Line>)}</Note>
      </Slot>
      <Slot testID={id("ef-text-plain")}>
        <PlainNote>{NOTE.map(t => <Line key={t}>{t}</Line>)}</PlainNote>
      </Slot>
    </>
  );
};

const App: FC = () => {
  return (
    <Page>
      <Column>
        <Boxes ground="opaque" />
      </Column>
      <Glass>
        <Pane>
          <Boxes ground="glass" />
        </Pane>
      </Glass>
      <List testID="ef-list-fade">
        {ROWS.map(t => <ListRow key={t}><RowNote>{t}</RowNote></ListRow>)}
      </List>
      <List testID="ef-list-plain">
        {ROWS.map(t => <ListRow key={t}><RowPlain>{t}</RowPlain></ListRow>)}
      </List>
    </Page>
  );
};

render(<App />);
