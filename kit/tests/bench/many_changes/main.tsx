// The app of tests/bench/many_changes.py (T2394): a table of ROWS rows, all of which change at once, TICKS
// times a scene. Each row is five changed nodes: itself, three texts and a bar.
//
//   ordinary    every row, by an ordinary change
//   one-lands   the same, and one box by `instantly` in the same handler
//   all-land    one box by an ordinary change, and every row by `instantly`
//
// What the native module counted for each change is said on standard error at the end of a scene.
import { writeSync } from "node:fs";
import { memo, useState, type FC } from "react";
import { instantly, native, notifyOnNextCommit, quit, render, Window } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface LineProps {
  readonly index: number;
  readonly tick: number;
}

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  w-full
  h-full
  overflow-hidden
`;

const Box = tiwi.view`
  h-4
  shrink-0
  bg-blue-500
`;

const Row = tiwi.view`
  flex
  flex-row
  items-center
  gap-2
  h-6
  shrink-0
`;

const Cell = tiwi.text`
  w-32
  text-xs
`;

//
// Component.
//

const ROWS = Number(process.env.ROWS ?? 300);
const TICKS = Number(process.env.TICKS ?? 100);
const INDEXES = Array.from({ length: ROWS }, (_, i) => i);

const Line: FC<LineProps> = memo(props => {
  const { index, tick } = props;
  return (
    <Row style={{ pl: tick % 2 ? 4 : 8 }}>
      <Cell>{`Row ${index}`}</Cell>
      <Cell>{`${tick + index}`}</Cell>
      <Cell>{`${tick * 7 + index}`}</Cell>
      <Cell>{`${tick % 10}`}</Cell>
      <Box style={{ w: 20 + ((tick + index) % 60) }} />
    </Row>
  );
});

const set: { rows: (n: number) => void; box: (n: number) => void } = { rows: () => {}, box: () => {} };

const App: FC = () => {
  const [tick, setTick] = useState(0);
  const [box, setBox] = useState(0);
  set.rows = setTick;
  set.box = setBox;
  return (
    <Window onClose={quit}>
      <Page>
        <Box style={{ w: 100 + (box % 100) }} />
        {INDEXES.map(index => <Line key={index} index={index} tick={tick} />)}
      </Page>
    </Window>
  );
};

const SCENES: Record<string, (n: number) => void> = {
  "ordinary": n => set.rows(n),
  "one-lands": n => { set.rows(n); instantly(() => set.box(n)); },
  "all-land": n => { set.box(n); instantly(() => set.rows(n)); },
};

const pause = (ms: number) => new Promise(done => setTimeout(done, ms));

async function run(): Promise<void> {
  await notifyOnNextCommit();
  await pause(800);
  let n = 0;
  for (const [scene, change] of Object.entries(SCENES)) {
    const ticks: object[] = [], from = Number(process.hrtime.bigint());
    let before = await native.stats();
    for (let i = 0; i < TICKS; i++) {
      n++;
      const shown = notifyOnNextCommit();
      change(n);
      await shown;
      const after = await native.stats();
      ticks.push(Object.fromEntries(["batches", "ops", "views", "built", "applyUs", "viewUs"].map(key => [key, after[key] - before[key]])));
      before = after;
    }
    writeSync(2, `MANY ${JSON.stringify({ scene, from, to: Number(process.hrtime.bigint()), ticks })}\n`);
  }
  await pause(300);
  quit();
}

render(<App />);
void run();
