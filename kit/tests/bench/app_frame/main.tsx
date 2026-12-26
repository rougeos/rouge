// The app of tests/bench/app_frame.mjs (T1568): one window that does one thing for MEASURE_MS, and says on
// standard error where that begins and ends, with when it made each change. What a frame cost is read from
// outside. The window is full of what does not change (a sidebar, lines and boxes), so that what is done
// again for it shows.
//
// A scene moves by itself, one change for each frame on the screen. With INPUT=1 the flick, the typing and
// the resize are left to input that app_frame.mjs gives its own compositor.
import { writeSync } from "node:fs";
import { useEffect, useRef, useState, type FC } from "react";
import { decodedImage, Image, native, notifyOnNextCommit, quit, render, stats, TemplateList, VirtualList, Window, type DecodedImage, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Types.
//

type RowData = { id: number; name: string };
type Scene = "flick" | "flick-react" | "mover" | "sidebar" | "typing" | "resize" | "video" | "patch" | "unseen";

//
// Constants.
//

const SCENE = (process.env.SCENE ?? "mover") as Scene;
const IS_INPUT = process.env.INPUT === "1";
const SIZE = { width: Number(process.env.W ?? 600), height: Number(process.env.H ?? 400) };
const PATCH = Number(process.env.PATCH ?? 50);
const SETTLE_MS = 800;
const MEASURE_MS = Number(process.env.MEASURE_MS ?? 3000);
/** A frame later than this is none: nothing changed on the screen. */
const TOO_LATE_MS = 1000;
/** How often the sidebar opens or closes: its motion and a short rest. */
const SIDEBAR_MS = 500;
const LINGER_MS = 1000;
const ROWS: RowData[] = Array.from({ length: 10_000 }, (_, i) => ({ id: i, name: `Row ${i} of a long list` }));
const LINES = Array.from({ length: 24 }, (_, i) => `Line ${i + 1} of what a window shows`);
const BOXES = Array.from({ length: 40 }, (_, i) => i);
/** A video's two frames, by turns: what a player gives is a new picture each time. */
const VIDEO = { width: 1280, height: 720 };
const VIDEO_FRAMES = [0x30, 0xb0].map(value => new Uint8Array(VIDEO.width * VIDEO.height * 4).fill(value));

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-row
  w-full
  h-full
`;

const Side = tiwi.view`
  flex
  flex-col
  gap-1
  p-2
  overflow-hidden
  bg-gray-200
  transition
  duration-300
`;

const Main = tiwi.view`
  flex
  flex-col
  gap-2
  p-3
  grow
`;

const Boxes = tiwi.view`
  flex
  flex-row
  flex-wrap
  gap-2
`;

const Box = tiwi.view`
  size-6
  rounded
  border
  bg-blue-300
`;

const Label = tiwi.text`
  text-sm
`;

const Field = tiwi.input`
  h-7
  w-full
  px-2
  rounded
  border
`;

const Spin = tiwi.view`
  absolute
  top-2
  right-2
  size-8
  bg-blue-500
  animate-spin
`;

const Patch = tiwi.view`
  absolute
  top-0
  left-0
  bg-blue-500
`;

const OtherPatch = tiwi(Patch)`
  bg-blue-300
`;

const Row = tiwi.view`
  h-7
  px-2
  justify-center
`;

const Template = tiwi(TemplateList<RowData>)`
  grow
`;

const Virtual = tiwi(VirtualList<RowData>)`
  grow
`;

const Video = tiwi(Image)`
  w-full
  h-full
`;

//
// Component.
//

const app: { wake: () => void; tick: () => void; report: () => Promise<object> } = { wake: () => {}, tick: () => {}, report: async () => ({}) };

const App: FC = () => {
  const [frame, setFrame] = useState(0);
  const [isAwake, setIsAwake] = useState(false);
  const [text, setText] = useState("");
  const [picture, setPicture] = useState<DecodedImage>();
  const list = useRef<HostNode>(null);
  const typed = useRef(text);
  typed.current = text;

  useEffect(() => {
    let n = 0;
    app.wake = () => setIsAwake(true);
    app.tick = () => {
      n++;
      if (SCENE === "flick") native.scrollTo(list.current!, 0, (n * 37) % 100_000);
      else if (SCENE === "typing") setText(t => (t.length > 60 ? "a" : `${t}a`));
      else if (SCENE === "video") {
        const made = decodedImage({ ...VIDEO, rgba: VIDEO_FRAMES[n % 2]! });
        if (made.kind === "decoded") setPicture(before => (before?.release(), made.image));
      } else setFrame(n);
    };
    // Proof that the input arrived.
    app.report = async () => ({
      typed: typed.current.length,
      scrolled: list.current ? (await native.scroll(list.current))?.[1] : undefined,
    });
    void run();
  }, []);

  const isSideOpen = SCENE !== "sidebar" || frame % 2 === 0;

  return (
    <Window id="app-frame" title={isAwake ? "App frame" : "App frame, starting"} initialSize={SIZE} onClose={quit}>
      <Page>
        <Side style={{ w: isSideOpen ? 200 : 0 }}>
          {LINES.map(line => <Label key={line}>{line}</Label>)}
        </Side>
        <Main>
          {SCENE === "unseen" ? <Box aria-label={`Changed ${frame} times`} /> : null}
          {SCENE === "typing" ? <Field autoFocus value={text} onChangeText={setText} /> : null}
          {SCENE === "typing" ? <Label>{`${text.length} characters`}</Label> : null}
          {SCENE === "flick" ? (
            <Template listRef={list} items={ROWS} keyField="id" rowHeight={28} row={r => <Row><Label>{r.name}</Label></Row>} />
          ) : SCENE === "flick-react" ? (
            <Virtual items={ROWS} rowHeight={28} getKey={r => r.id} renderRow={r => <Row><Label>{r.name}</Label></Row>} />
          ) : SCENE === "video" ? (
            picture ? <Video source={{ pixels: picture }} fit="cover" label="Video" /> : null
          ) : (
            <>
              <Boxes>{BOXES.map(i => <Box key={i} />)}</Boxes>
              {LINES.map(line => <Label key={line}>{line}</Label>)}
            </>
          )}
        </Main>
      </Page>
      {SCENE === "mover" ? <Spin /> : null}
      {SCENE === "patch" ? (
        frame % 2 ? <Patch style={{ w: SIZE.width, h: (SIZE.height * PATCH) / 100 }} /> : <OtherPatch style={{ w: SIZE.width, h: (SIZE.height * PATCH) / 100 }} />
      ) : null}
    </Window>
  );
};

//
// The run.
//

const pause = (ms: number) => new Promise<void>(done => setTimeout(done, ms));

const clock = () => ({ ns: Number(process.hrtime.bigint()), at: performance.timeOrigin + performance.now() });

/** What the two sides have counted so far: React's batches, and the native side's views. */
const counted = async () => ({ js: { ...stats }, native: await native.stats() });

const say = (what: string, more: object) => writeSync(2, `APPFRAME ${JSON.stringify({ what, ...clock(), ...more })}\n`);

/** Whether the scene's changes are the app's own to make. */
const isByItself = !["mover", "resize"].includes(SCENE) && !(IS_INPUT && ["flick", "flick-react", "typing"].includes(SCENE));

async function run(): Promise<void> {
  // Not before a first change is on the screen: a first start compiles the card's programs.
  const first = notifyOnNextCommit();
  app.wake();
  await first;
  await pause(SETTLE_MS);
  say("begins", { counted: await counted() });
  const changes: number[] = [];
  const end = performance.now() + MEASURE_MS;
  // One pause and not a loop of them: a timer that fires a hair early made it two, and the run twice as long.
  if (!isByItself) await pause(MEASURE_MS);
  while (isByItself && performance.now() < end) {
    const shown = notifyOnNextCommit();
    changes.push(performance.timeOrigin + performance.now());
    app.tick();
    await Promise.race([shown, pause(TOO_LATE_MS)]);
    if (SCENE === "sidebar") await pause(SIDEBAR_MS);
  }
  say("ends", { counted: await counted(), changes, report: await app.report() });
  // app_frame.mjs reads what the kernel says of this process while it is still there.
  await pause(LINGER_MS);
  quit();
}

render(<App />);
