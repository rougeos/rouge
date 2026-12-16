// Mount cost of the components (test/perf.sh): an empty window, then 500 buttons and 500 switches
// (PERF_KIND=controls) or the same count of plain boxes styled alike (PERF_KIND=boxes), mounted at
// once. Prints one JSON line: the time from the state change to the presented frame, the commit
// count and the JavaScript heap and resident memory after mounting.
import { useEffect, useState } from "react";
import { readFileSync } from "node:fs";
import { render, notifyOnNextCommit, heapBytes, log } from "@rouge-kit/react";
import { Button, Switch } from "../../src/index.ts";

const N = 500;
const kind = process.env.PERF_KIND ?? "controls";
const rssKb = () => Number(/VmRSS:\s+(\d+)/.exec(readFileSync("/proc/self/status", "utf8"))?.[1] ?? 0);

function Many() {
  const ids = Array.from({ length: N }, (_, i) => i);
  if (kind === "boxes") {
    return (
      <view className="flex flex-row flex-wrap gap-1">
        {ids.map((i) => <view key={`b${i}`} className="h-6 px-1.5 rounded-lg corner-continuous bg-fill-2 flex items-center" focusable onPress={() => {}}><text className="text-sm truncate">{`Item ${i}`}</text></view>)}
        {ids.map((i) => <view key={`s${i}`} className="w-[38px] h-5 rounded-full corner-continuous bg-fill-4" focusable onPress={() => {}}><view className="absolute top-0.5 left-0.5 w-[22px] h-4 rounded-full bg-white shadow-sm" /></view>)}
      </view>
    );
  }
  return (
    <view className="flex flex-row flex-wrap gap-1">
      {ids.map((i) => <Button key={`b${i}`} size="compact">{`Item ${i}`}</Button>)}
      {ids.map((i) => <Switch key={`s${i}`} label={`Setting ${i}`} defaultChecked={i % 2 === 0} />)}
    </view>
  );
}

function App() {
  const [on, setOn] = useState(false);
  useEffect(() => {
    const t = setTimeout(async () => {
      const before = { heap: await heapBytes(), rss: rssKb() };
      const t0 = performance.now();
      const presented = notifyOnNextCommit();
      setOn(true);
      const p = await presented;
      const ms = performance.now() - t0;
      setTimeout(async () => {
        log(JSON.stringify({ kind, n: 2 * N, mount_to_frame_ms: Math.round(ms * 10) / 10, heap_mb: Math.round(((await heapBytes()) - before.heap) / 1e5) / 10, rss_mb: Math.round((rssKb() - before.rss) / 100) / 10 }));
        process.exit(0);
      }, 500);
      void p;
    }, 1500);
    return () => clearTimeout(t);
  }, []);
  return <view className="w-full h-full bg-surface-1 p-2">{on ? <Many /> : null}</view>;
}

render(<App />);
