// The fixture for "one update in one pass" (tests/conformance/run.py, group `one-pass`;
// docs/threads.md): each step changes 500 boxes (colour and size), replaces half of a 50-item
// list (inserts and removes), and sets a marker from a layout effect, the measure-then-update
// pattern, which React commits a second time in the same task. Every changed element carries
// the step's number in its label, so a frame that shows some of a step and not the rest is
// seen. A spinner the renderer turns keeps it drawing at full rate meanwhile.
import { render } from "@rouge-kit/react";
import { useEffect, useLayoutEffect, useState } from "react";

const BOXES = Array.from({ length: 500 }, (_, i) => i);

function App() {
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
    <view className="flex flex-col gap-2 p-3 w-full h-full">
      <view className="flex flex-row gap-2 items-center">
        <view testID="run" role="button" aria-label="run" onPress={() => setRunning(true)} className="h-7 px-3 rounded bg-sky-600 items-center justify-center">
          <text className="text-xs text-white">run</text>
        </view>
        <view testID="spinner" className="size-4 rounded-sm bg-sky-500 animate-spin" />
        <text testID="marker" aria-label={`m${marker}`} className="text-xs">{`Step ${step}`}</text>
        <text testID="done" aria-label={running ? "running" : `done ${step}`} className="text-xs">{running ? "running" : "done"}</text>
      </view>
      <view className="flex flex-row flex-wrap gap-1">
        {BOXES.map((i) => (
          <view key={i} testID={`b-${i}`} aria-label={`p${step}`} className={odd ? "size-3 rounded-sm bg-rose-500" : "size-2 rounded-sm bg-sky-500"} />
        ))}
      </view>
      <view className="flex flex-row flex-wrap gap-1">
        {items.map((k) => (
          <view key={k} testID={`i-${k}`} className="h-3 w-6 bg-emerald-500" />
        ))}
        <view testID="ilast" aria-label={`p${step}`} className="h-3 w-6 bg-amber-500" />
      </view>
    </view>
  );
}

render(<App />);
