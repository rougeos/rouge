// What a further window costs, and what it does to the frames of the first (T820;
// docs/proposals/several-windows.md, section 4). The app measures itself: it opens a window, then a second
// and a third, prints a table and quits. In each step the first window draws a frame, waits until that is on
// the screen and draws the next, for SECONDS. The others are at rest, or turn a large square, which the
// renderer draws in every frame of theirs with nothing from the app. Each is smaller than the one before, so
// that none is covered: a covered window draws no frame.
//
//   tests/bench/several_windows.sh        in the session it is started in, or headless without one
//
// `frames/s` and the times between two frames are the first window's. `first frame` is that of the window
// the step opened, from when it was asked for. `CPU` is the whole program's, of one processor. `memory` is
// what the program alone holds, and `card` what the graphics driver says it has for it, if it says so.
import { execFileSync } from "node:child_process";
import { readdirSync, readFileSync } from "node:fs";
import { useContext, useEffect, useState, type FC } from "react";
import { addWindowSignalListener, notifyOnNextCommit, quit, render, SurfaceContext, Window } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const SECONDS = Number(process.env.SEVERAL_SECONDS ?? 5);
const SETTLE_MS = 1000;
/** A frame that is later than this is none: the window is covered, or the screen is off. */
const TOO_LATE_MS = 2000;
const SIZES = { a: { width: 900, height: 640 }, b: { width: 640, height: 480 }, c: { width: 420, height: 360 } };
const LINES = Array.from({ length: 24 }, (_, n) => `Line ${n + 1} of what a window shows, as long as a line is`);
/** The windows of each step, and those of them that turn a square. */
const STEPS = [
  { name: "one window", ids: ["a"], turning: [] },
  { name: "a second at rest", ids: ["a", "b"], turning: [] },
  { name: "a second that moves", ids: ["a", "b"], turning: ["b"] },
  { name: "a third, both move", ids: ["a", "b", "c"], turning: ["b", "c"] },
  { name: "one window again", ids: ["a"], turning: [] },
] as const;

type Id = keyof typeof SIZES;
type Step = (typeof STEPS)[number];

//
// Props.
//

interface EarProps {
  readonly id: Id;
}

interface OneProps {
  readonly id: Id;
  readonly frame: number;
  readonly isTurning: boolean;
}

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  gap-1
  p-4
`;

const Line = tiwi.text`
  text-sm
  text-primary
`;

const Square = tiwi.view`
  absolute
  top-20
  left-20
  w-52
  h-52
  bg-accent
  animate-spin
`;

//
// Component.
//

const app: { show: (step: Step) => void; tick: () => void } = { show: () => {}, tick: () => {} };
const shownAt = new Map<string, (ms: number) => void>();

const Ear: FC<EarProps> = props => {
  const { id } = props;
  const surface = useContext(SurfaceContext);
  useEffect(() => surface && addWindowSignalListener(({ kind, ms }) => kind === "shown" && shownAt.get(id)?.(ms), surface), [id, surface]);
  return null;
};

const One: FC<OneProps> = props => {
  const { id, frame, isTurning } = props;
  return (
    <Window id={id} title={`Window ${id}`} initialSize={SIZES[id]} onClose={quit}>
      <Ear id={id} />
      <Page>
        <Line>{`${id}, frame ${frame}`}</Line>
        {isTurning && <Square />}
        {LINES.map(line => (
          <Line key={line}>{line}</Line>
        ))}
      </Page>
    </Window>
  );
};

const App: FC = () => {
  const [step, setStep] = useState<Step>(STEPS[0]);
  const [frame, setFrame] = useState(0);
  useEffect(() => {
    app.show = setStep;
    app.tick = () => setFrame(n => n + 1);
    void measure();
  }, []);
  return step.ids.map(id => <One key={id} id={id} frame={id === "a" ? frame : 0} isTurning={(step.turning as readonly Id[]).includes(id)} />);
};

//
// The measuring.
//

const pause = (ms: number) => new Promise<void>(done => setTimeout(done, ms));

/** What the program alone holds, in MB. */
function memory(): number {
  const rollup = readFileSync("/proc/self/smaps_rollup", "utf8");
  return [...rollup.matchAll(/^Private_(?:Clean|Dirty): +(\d+)/gm)].reduce((sum, [, kb]) => sum + Number(kb), 0) / 1024;
}

/** What the driver has for the program, in MB: Nvidia's tool says so, any other driver in the open files. */
function card(): number | undefined {
  try {
    const row = execFileSync("nvidia-smi", ["pmon", "-c", "1", "-s", "m"], { encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] })
      .split("\n").map(line => line.trim().split(/\s+/)).find(cells => cells[1] === String(process.pid));
    if (row) return Number(row[3]);
  } catch {
    // No such card.
  }
  const clients = new Map<string, number>();
  for (const fd of readdirSync("/proc/self/fdinfo")) {
    let info = "";
    try {
      info = readFileSync(`/proc/self/fdinfo/${fd}`, "utf8");
    } catch {
      continue; // Closed since.
    }
    const client = /^drm-client-id:\s+(\d+)/m.exec(info)?.[1];
    if (!client) continue;
    clients.set(client, [...info.matchAll(/^drm-total-\w+:\s+(\d+) KiB/gm)].reduce((sum, [, kb]) => sum + Number(kb), 0));
  }
  return clients.size ? [...clients.values()].reduce((sum, kb) => sum + kb, 0) / 1024 : undefined;
}

/** The times between the frames of the first window, drawn one after the other. */
async function framesOfTheFirst(): Promise<number[]> {
  const between: number[] = [];
  const end = Date.now() + SECONDS * 1000;
  let last: number | undefined;
  while (Date.now() < end) {
    const shown = notifyOnNextCommit();
    app.tick();
    const presented = await Promise.race([shown, pause(TOO_LATE_MS)]);
    if (!presented) {
      console.log("The first window shows no frame: is it covered, or the screen off?");
      return quit(), [];
    }
    const { ms } = presented;
    if (last !== undefined) between.push(ms - last);
    last = ms;
  }
  return between.sort((a, b) => a - b);
}

const cell = (value: number | undefined, width: number, digits = 1) => (value === undefined ? "-" : value.toFixed(digits)).padStart(width);

async function measure(): Promise<void> {
  console.log("step                 first frame  frames/s  median   95 %  worst (ms)    CPU  memory    card (MB)");
  let before: readonly string[] = [];
  for (const step of STEPS) {
    const opens = step.ids.find(id => !before.includes(id));
    const asked = Date.now();
    const shown = opens && before.length ? new Promise<number>(done => shownAt.set(opens, done)) : undefined;
    before = step.ids;
    app.show(step);
    const firstFrame = shown && (await shown) - asked;
    await pause(SETTLE_MS);
    const cpu = process.cpuUsage();
    const from = performance.now();
    const times = await framesOfTheFirst();
    const took = performance.now() - from;
    const used = process.cpuUsage(cpu);
    const at = (part: number) => times[Math.min(times.length - 1, Math.floor(part * times.length))];
    console.log(
      step.name.padEnd(21) + cell(firstFrame, 8) + " ms" + cell((times.length * 1000) / took, 10) + cell(at(0.5), 8) + cell(at(0.95), 7) + cell(at(1), 7)
      + cell((used.user + used.system) / 10 / took, 11, 0) + " %" + cell(memory(), 8, 0) + cell(card(), 8, 0),
    );
  }
  quit();
}

render(<App />);
