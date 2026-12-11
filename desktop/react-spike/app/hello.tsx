// The trivial app used to measure each runtime's baseline cost: one button, no database.
import { useState } from "react";
import { render, onFrame } from "../src/renderer/index.ts";

function Hello() {
  const [n, setN] = useState(0);
  return (
    <div style={{ padding: 24, display: "flex", flexDirection: "column", gap: 12, fontFamily: "Noto Sans" }}>
      <h2 style={{ margin: 0 }}>Hello from React</h2>
      <button id="hello-inc" onClick={() => setN(n + 1)} style={{ padding: 10, borderRadius: 10 }}>
        Clicked {n} times
      </button>
    </div>
  );
}

let first = true;
onFrame((f) => {
  if (!first) return;
  first = false;
  const startAt = Number(process.env.START_AT ?? NaN);
  console.log(JSON.stringify({ event: "first-frame", sinceExternalStartMs: Number.isFinite(startAt) ? Math.round(f.at - startAt) : null }));
});
render(<Hello />, { title: process.env.APP_TITLE ?? "hello", width: 320, height: 200 });
