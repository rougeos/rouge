// The fixture for "one update in one pass" (tests/conformance/run.py, group `one-pass`;
// docs/threads.md): each step changes 500 boxes (colour and size), replaces half of a 50-item
// list (inserts and removes), and sets a marker from a layout effect, the measure-then-update
// pattern, which React commits a second time in the same task. Every changed element carries
// the step's number in its label, so a frame that shows some of a step and not the rest is
// seen. A spinner the renderer turns keeps it drawing at full rate meanwhile.
import { useEffect, useLayoutEffect, useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const BOXES = Array.from({ length: 500 }, (_, i) => i);

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  gap-2
  p-3
  w-full
  h-full
`;

const Controls = tiwi.view`
  flex
  flex-row
  gap-2
  items-center
`;

const RunButton = tiwi.view`
  h-7
  px-3
  rounded
  bg-sky-600
  items-center
  justify-center
`;

const RunLabel = tiwi.text`
  text-xs
  text-white
`;

const Spinner = tiwi.view`
  size-4
  rounded-sm
  bg-sky-500
  animate-spin
`;

const Readout = tiwi.text`
  text-xs
`;

const Grid = tiwi.view`
  flex
  flex-row
  flex-wrap
  gap-1
`;

const Box = tiwi.view`
  size-2
  rounded-sm
  bg-sky-500

  ${{
    odd: `
      size-3
      bg-rose-500
    `,
  }}
`;

const Item = tiwi.view`
  h-3
  w-6
  bg-emerald-500
`;

const LastItem = tiwi.view`
  h-3
  w-6
  bg-amber-500
`;

//
// Component.
//

const App: FC = () => {
  const [step, setStep] = useState(0);
  const [marker, setMarker] = useState(0);
  const [running, setRunning] = useState(false);
  // Measure, then update: the marker follows the step in a second commit of the same task.
  useLayoutEffect(() => setMarker(step), [step]);
  useEffect(() => {
    if (!running) return;
    let n = 0;
    const t = setInterval(() => {
      setStep((s) => s + 1);
      if (++n >= 300) { clearInterval(t); setRunning(false); }
    }, 7);
    return () => clearInterval(t);
  }, [running]);
  const odd = step % 2 === 1;
  const first = odd ? 25 : 0;
  const items = Array.from({ length: 50 }, (_, j) => first + j);
  return (
    <Page>
      <Controls>
        <RunButton testID="run" role="button" aria-label="run" onPress={() => setRunning(true)}>
          <RunLabel>run</RunLabel>
        </RunButton>
        <Spinner testID="spinner" />
        <Readout testID="marker" aria-label={`m${marker}`}>{`Step ${step}`}</Readout>
        <Readout testID="done" aria-label={running ? "running" : `done ${step}`}>{running ? "running" : "done"}</Readout>
      </Controls>
      <Grid>
        {BOXES.map((i) => (
          <Box key={i} testID={`b-${i}`} aria-label={`p${step}`} $odd={odd} />
        ))}
      </Grid>
      <Grid>
        {items.map((k) => (
          <Item key={k} testID={`i-${k}`} />
        ))}
        <LastItem testID="ilast" aria-label={`p${step}`} />
      </Grid>
    </Page>
  );
};

render(<App />);
