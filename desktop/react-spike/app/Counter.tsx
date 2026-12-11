import { useState } from "react";

export function Counter() {
  const [count, setCount] = useState(0);
  return (
    <div className="card">
      <h2>Counter</h2>
      <p className="muted">A button with useState. No browser engine in the process.</p>
      <div className="row">
        <button id="counter-inc" className="primary" onClick={() => setCount((c) => c + 1)}>
          Clicked {count} {count === 1 ? "time" : "times"}
        </button>
        <button id="counter-reset" onClick={() => setCount(0)}>
          Reset
        </button>
      </div>
    </div>
  );
}
