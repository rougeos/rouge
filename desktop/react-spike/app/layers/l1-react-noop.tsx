// Layer 1: runtime + React + react-reconciler + our renderer, with a no-op native side (no addon,
// no window). "first-frame" here means React's first commit was produced.
import { useState } from "react";
import { onCommit, render } from "../../src/renderer/index.ts";

(globalThis as any).__reactBlitzNative = {
  start() {},
  apply() {},
  request: () => "{}",
};

function Hello() {
  const [n, setN] = useState(0);
  return (
    <div style={{ padding: 24 }}>
      <h2>Hello from React</h2>
      <button onClick={() => setN(n + 1)}>Clicked {n} times</button>
    </div>
  );
}

let first = true;
onCommit(() => {
  if (!first) return;
  first = false;
  const startAt = Number(process.env.START_AT ?? NaN);
  console.log(JSON.stringify({ event: "first-frame", layer: "react-noop", sinceExternalStartMs: Number.isFinite(startAt) ? Date.now() - startAt : null }));
});
render(<Hello />, { title: "noop", width: 320, height: 200 });
setInterval(() => {}, 1 << 30);
