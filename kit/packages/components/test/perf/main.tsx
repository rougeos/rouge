// Mount cost of the components (test/perf.sh): an empty window, then 500 buttons and 500 switches
// (PERF_KIND=controls) or the same count of plain boxes styled alike (PERF_KIND=boxes), mounted at
// once. Prints one JSON line: the time from the state change to the presented frame, the commit
// count and the JavaScript heap and resident memory after mounting.
import { useEffect, useState, type FC } from "react";
import { readFileSync } from "node:fs";
import { render, notifyOnNextCommit, heapBytes, log, stats, native } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Switch } from "../../src/index.ts";

//
// Constants.
//

const N = 500;
const kind = process.env.PERF_KIND ?? "controls";
const rssKb = () => Number(/VmRSS:\s+(\d+)/.exec(readFileSync("/proc/self/status", "utf8"))?.[1] ?? 0);

//
// Style.
//

const Grid = tiwi.view`
  flex
  flex-row
  flex-wrap
  gap-1
`;

const BoxButton = tiwi.view`
  h-6
  px-1.5
  rounded-lg
  corner-continuous
  bg-fill-2
  flex
  items-center
`;

const BoxLabel = tiwi.text`
  text-sm
  truncate
`;

const BoxTrack = tiwi.view`
  w-[38px]
  h-5
  rounded-full
  corner-continuous
  bg-fill-4
`;

const BoxKnob = tiwi.view`
  absolute
  top-0.5
  left-0.5
  w-[22px]
  h-4
  rounded-full
  bg-white
  shadow-sm
`;

const Page = tiwi.view`
  w-full
  h-full
  bg-surface-1
  p-2
`;

//
// Component.
//

const Many: FC = () => {
  const ids = Array.from({ length: N }, (_, i) => i);
  if (kind === "boxes") {
    return (
      <Grid>
        {ids.map((i) => <BoxButton key={`b${i}`} focusable onPress={() => {}}><BoxLabel>{`Item ${i}`}</BoxLabel></BoxButton>)}
        {ids.map((i) => <BoxTrack key={`s${i}`} focusable onPress={() => {}}><BoxKnob /></BoxTrack>)}
      </Grid>
    );
  }
  return (
    <Grid>
      {ids.map((i) => <Button key={`b${i}`} size="small">{`Item ${i}`}</Button>)}
      {ids.map((i) => <Switch key={`s${i}`} label={`Setting ${i}`} isInitiallyChecked={i % 2 === 0} />)}
    </Grid>
  );
};

const App: FC = () => {
  const [on, setOn] = useState(false);
  useEffect(() => {
    const t = setTimeout(async () => {
      const before = { heap: await heapBytes(), rss: rssKb() };
      const t0 = performance.now();
      const presented = notifyOnNextCommit();
      setOn(true);
      const p = await presented;
      const ms = performance.now() - t0;
      // Per stage: React's render phase (state change to commit), the commit phase (host
      // operations, with the bridge's share), the core applying the batch and building the
      // renderer's elements, and the rest (the renderer's layout, paint and present).
      const react = stats.lastCommitAt - t0, commit = stats.lastCommitPhaseMs, bridge = stats.lastBridgeMs;
      const ns = await native.stats();
      const apply = (ns.lastApplyUs ?? 0) / 1000, build = (ns.lastViewUs ?? 0) / 1000;
      const r1 = (x: number) => Math.round(x * 10) / 10;
      setTimeout(async () => {
        log(JSON.stringify({ kind, n: 2 * N, mount_to_frame_ms: r1(ms),
          stages_ms: { react_render: r1(react), commit: r1(commit - bridge), bridge: r1(bridge), core_apply: r1(apply), core_build: r1(build), renderer: r1(ms - react - commit - apply - build) },
          ops: stats.lastOps, bytes: stats.lastBytes,
          heap_mb: Math.round(((await heapBytes()) - before.heap) / 1e5) / 10, rss_mb: Math.round((rssKb() - before.rss) / 100) / 10 }));
        process.exit(0);
      }, 500);
      void p;
    }, 1500);
    return () => clearTimeout(t);
  }, []);
  return <Page>{on ? <Many /> : null}</Page>;
};

render(<App />);
