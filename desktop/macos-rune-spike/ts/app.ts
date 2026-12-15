// Prototype: TypeScript drives a Rune window. Runs unchanged on Node (type stripping) and Bun:
//   node ts/app.ts | bun ts/app.ts      (RUNE_TSHOST = path to the rune-tshost binary)
// The UI is a pure function of state; every render sends the whole tree to the Rust host, which
// keeps identity by key, so springs and enter/exit transitions run in Rust. Events come back as
// JSON lines. BUSY=1 makes the script spin for two seconds after 3 s, to show that animation
// keeps running while JavaScript is blocked.
import { spawn } from "node:child_process";
import { createInterface } from "node:readline";

type Props = Record<string, unknown> & { key?: string; children?: Node[] };
type Node = Props & { t: string };

const h = (t: string, props: Props = {}, ...children: (Node | string | false | null)[]): Node => ({
  t,
  ...props,
  children: children.filter(Boolean).map((c) => (typeof c === "string" ? { t: "text", text: c, color: "#1c1d22" } : (c as Node))),
});

interface State { count: number; items: { id: number; label: string; done: boolean }[]; nextId: number; filter: string }
const state: State = {
  count: 0,
  items: ["Write the view", "Run it from TypeScript", "Measure it"].map((label, i) => ({ id: i + 1, label, done: false })),
  nextId: 4,
  filter: "",
};

const palette = ["#f25966", "#4d8cf2", "#f2cc4d", "#33ccb3", "#a77ff2"];

function view(s: State): Node {
  const shown = s.items.filter((it) => it.label.toLowerCase().includes(s.filter.toLowerCase()));
  return h("col", { key: "root", w_full: true, grow: 1, pad: 24, gap: 14, fill: "#f0f1f5" },
    h("text", { key: "title", text: "Rune, driven from TypeScript", size: 22, weight: 600, color: "#1c1d22" }),
    h("row", { key: "counter", gap: 10, center_y: true },
      h("box", { key: "dec", role: "button", label: "Decrement", press: true, px: 14, py: 8, radius: 10, fill: "#ffffff", hover: "#e4e6ee" }, "−"),
      h("text", { key: "count", text: `Count: ${s.count}`, size: 18, color: "#1c1d22" }),
      h("box", { key: "inc", role: "button", label: "Increment", press: true, px: 14, py: 8, radius: 10, fill: "#ffffff", hover: "#e4e6ee" }, "+"),
      // The bar's width follows the count on a spring, animated by Rust.
      h("box", { key: "bar", h: 10, w: 20 + Math.max(0, s.count) * 24, radius: 5, spring: [0.5, 0.35], gradient: [0, "#6b5cf2", "#f26b9e"] }),
      h("box", { key: "spinner", w: 28, h: 28, radius: 8, spin: 1.5, gradient: [0, "#33ccb3", "#4d8cf2"] }),
    ),
    h("input", { key: "filter", label: "Filter", w: 320, px: 10, py: 6, radius: 8, fill: "#ffffff" }),
    h("row", { key: "actions", gap: 8 },
      h("box", { key: "add", role: "button", label: "Add item", press: true, px: 12, py: 6, radius: 8, fill: "#6b5cf2" }, h("text", { text: "Add item", color: "#ffffff" })),
      h("box", { key: "shuffle", role: "button", label: "Shuffle", press: true, px: 12, py: 6, radius: 8, fill: "#ffffff" }, "Shuffle"),
    ),
    h("col", { key: "list", gap: 6, w: 420, role: "list" },
      ...shown.map((it) =>
        h("row", { key: `item-${it.id}`, role: "listitem", press: true, label: it.label, h: 40, px: 12, gap: 10, center_y: true, radius: 12,
            fill: it.done ? "#dfe8ff" : "#ffffff", shadow: [6, 18, "#0000002e"], spring: [0.45, 0.25], transition: "scale" },
          h("box", { key: `dot-${it.id}`, w: 12, h: 12, radius: 6, fill: palette[it.id % palette.length] }),
          h("text", { text: it.label, color: "#1c1d22" }),
        ),
      ),
    ),
  );
}

const host = spawn(process.env.RUNE_TSHOST ?? "rune-tshost", process.argv.slice(2), { stdio: ["pipe", "pipe", "inherit"] });
let renders = 0;
function render() {
  renders++;
  host.stdin.write(JSON.stringify(view(state)) + "\n");
}

createInterface({ input: host.stdout }).on("line", (line) => {
  const ev = JSON.parse(line) as { type: string; key: string; value?: string };
  if (ev.type === "press") {
    if (ev.key === "inc") state.count++;
    else if (ev.key === "dec") state.count--;
    else if (ev.key === "add") state.items.push({ id: state.nextId, label: `Item ${state.nextId++}`, done: false });
    else if (ev.key === "shuffle") state.items.push(state.items.shift()!);
    else if (ev.key.startsWith("item-")) {
      const id = Number(ev.key.slice(5));
      state.items = state.items.filter((it) => it.id !== id || !it.done).map((it) => (it.id === id ? { ...it, done: true } : it));
    }
  } else if (ev.type === "input" && ev.key === "filter") state.filter = ev.value ?? "";
  render();
});
host.on("exit", (code) => process.exit(code ?? 0));
render();
console.error(JSON.stringify({ "first-frame": true, runtime: typeof (globalThis as any).Bun !== "undefined" ? "bun" : "node" }));

if (process.env.BUSY) {
  setTimeout(() => {
    const end = Date.now() + 2000;
    console.error(JSON.stringify({ busy: "start", at: Date.now() }));
    while (Date.now() < end) { /* JavaScript blocked */ }
    console.error(JSON.stringify({ busy: "end", at: Date.now() }));
  }, 3000);
}
