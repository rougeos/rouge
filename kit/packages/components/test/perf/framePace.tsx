// How often the windows of an app draw, and how long a change takes to the screen (T1377). The app steps
// through STEPS and writes a line to standard error where each begins and ends; what the windows did between
// the two is read from outside, by tests/bench/frame_pace.mjs, which starts it.
//
// A window that moves turns a square in each of its corners: the renderer draws that in every frame with
// nothing from the app, and one corner shows whatever covers the window. A window that is asked draws one
// frame, waits until that is on the screen and draws the next, so its pace is the time a change takes to the
// screen, not what a moving window reaches.
import { writeSync } from "node:fs";
import { useEffect, useState, type FC } from "react";
import { notifyOnNextCommit, quit, render, Window } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const SETTLE_MS = 600;
const MEASURE_MS = Number(process.env.PACE_MS ?? 1000);
/** A frame that is later than this is none: the window is covered, or the screen is off. */
const TOO_LATE_MS = 1000;
/** Each smaller than the one before, so that none is covered whole; `beside` is taller than the first, which
 *  may be in front of it or behind. */
const SIZES = { a: { width: 900, height: 640 }, b: { width: 640, height: 480 }, c: { width: 420, height: 360 }, beside: { width: 320, height: 740 } };
/** Lines of text in each: no two windows are alike, so the frame log tells them apart. */
const LINES = { a: 24, b: 16, c: 10, beside: 13 };
/** The windows of each step, those that move, and the one that is asked. */
const STEPS: readonly Step[] = [
  { name: "one-asked", ids: ["a"], moving: [], asked: "a" },
  { name: "one-moves", ids: ["a"], moving: ["a"] },
  { name: "one-moves-and-asked", ids: ["a"], moving: ["a"], asked: "a" },
  { name: "two-one-asked", ids: ["a", "b"], moving: [], asked: "a" },
  { name: "two-b-moves-a-asked", ids: ["a", "b"], moving: ["b"], asked: "a" },
  { name: "two-move", ids: ["a", "b"], moving: ["a", "b"] },
  { name: "three-move", ids: ["a", "b", "c"], moving: ["a", "b", "c"] },
];
/** For a second program beside one that runs the first steps: only when PACE_STEPS names it. */
const BESIDE: Step = { name: "beside-moves", ids: ["beside"], moving: ["beside"] };

const only = process.env.PACE_STEPS?.split(",");
const ASKED = only ? [...STEPS, BESIDE].filter(({ name }) => only.includes(name)) : STEPS;
const FIRST = ASKED[0] ?? STEPS[0];

type Id = keyof typeof SIZES;

interface Step {
  readonly name: string;
  readonly ids: readonly Id[];
  readonly moving: readonly Id[];
  readonly asked?: Id;
}

//
// Props.
//

interface OneProps {
  readonly id: Id;
  readonly frame: number;
  readonly isMoving: boolean;
}

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  gap-1
  py-4
  px-24
`;

const Line = tiwi.text`
  text-sm
  text-primary
`;

const Square = tiwi.view`
  absolute
  w-12
  h-12
  bg-accent
  animate-spin
`;

const TopLeft = tiwi(Square)`
  top-12
  left-4
`;

const TopRight = tiwi(Square)`
  top-12
  right-4
`;

const BottomLeft = tiwi(Square)`
  bottom-4
  left-4
`;

const BottomRight = tiwi(Square)`
  bottom-4
  right-4
`;

//
// Component.
//

const app: { show: (step: Step) => void; tick: () => void } = { show: () => {}, tick: () => {} };

const One: FC<OneProps> = props => {
  const { id, frame, isMoving } = props;
  return (
    <Window id={id} title={`Pace ${id}`} initialSize={SIZES[id]} onClose={quit}>
      <Page>
        <Line>{`${id}, frame ${frame}`}</Line>
        {Array.from({ length: LINES[id] }, (_, n) => (
          <Line key={n}>{`Line ${n + 1} of what a window shows`}</Line>
        ))}
      </Page>
      {isMoving && <TopLeft />}
      {isMoving && <TopRight />}
      {isMoving && <BottomLeft />}
      {isMoving && <BottomRight />}
    </Window>
  );
};

const App: FC = () => {
  const [step, setStep] = useState(FIRST);
  const [frame, setFrame] = useState(0);
  useEffect(() => {
    app.show = setStep;
    app.tick = () => setFrame(n => n + 1);
    void run();
  }, []);
  return step.ids.map(id => <One key={id} id={id} frame={id === step.asked ? frame : 0} isMoving={step.moving.includes(id)} />);
};

//
// The steps.
//

const pause = (ms: number) => new Promise<void>(done => setTimeout(done, ms));

/** At once, among the lines that the display server's client library writes there itself. */
const mark = (what: string, step: Step, more = {}) =>
  writeSync(2, `PACE ${JSON.stringify({ what, step: step.name, monotonic_ns: Number(process.hrtime.bigint()), ...more })}\n`);

/** The times between the frames of a window that is asked for one after the other. */
async function ask(): Promise<number[]> {
  const between: number[] = [];
  const end = Date.now() + MEASURE_MS;
  let last: number | undefined;
  while (Date.now() < end) {
    const shown = notifyOnNextCommit();
    app.tick();
    const presented = await Promise.race([shown, pause(TOO_LATE_MS)]);
    if (!presented) return between;
    if (last !== undefined) between.push(Math.round((presented.ms - last) * 100) / 100);
    last = presented.ms;
  }
  return between;
}

async function run(): Promise<void> {
  for (const step of ASKED) {
    app.show(step);
    await pause(SETTLE_MS);
    const cpu = process.cpuUsage();
    mark("begins", step);
    const between = step.asked ? await ask() : void (await pause(MEASURE_MS));
    const { user, system } = process.cpuUsage(cpu);
    mark("ends", step, { cpu_ms: (user + system) / 1000, between });
  }
  quit();
}

render(<App />);
