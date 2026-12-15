import { render, stats } from "../nsh-react/reconciler.ts";
import { App } from "./App.tsx";

const t0 = performance.now();
render(<App />);
(globalThis as any).__reactNsh = { stats, firstRenderMs: performance.now() - t0 };
