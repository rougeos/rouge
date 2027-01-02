// Terminal's own screens and saved window over a stand-in for the environments service
// (test/panels.py, T3162). TP_SESSIONS: the shells that are running, by their ids. TP_SAVED: a
// saved layout as an older Terminal wrote it, in place of the one in the window state. Says
// "tp-size: {session, columns, rows}" for every size that a shell is told, the one it was attached
// with first.
import { render } from "@rouge-kit/react";
import { decode } from "../../src/layout.ts";
import { Terminal } from "../../src/terminal.tsx";
import type { Service } from "../../src/useSessions.ts";
import { openWindowState } from "../../src/windowState.ts";

//
// Constants.
//

const running = (process.env.TP_SESSIONS ?? "s0").split(",");
let created = 0;
const said = (session: string, { columns, rows }: { readonly columns: number; readonly rows: number }) => {
  console.error(`tp-size: ${JSON.stringify({ session, columns, rows })}`);
};

const service: Service = {
  list: async () => ({
    kind: "done",
    value: [{
      id: "web", name: "Web", state: "running", folders: [], ended: [],
      sessions: running.map(id => ({ id, name: "", windows: 0 })),
    }],
  }),
  create: async environment => {
    const session = `new${++created}`;
    running.push(session);
    return { kind: "done", value: { environment, session } };
  },
  connect: ({ session }, terminal, size, signal, _, onLive) => {
    const { promise, resolve } = Promise.withResolvers<{ kind: "detached" }>();
    const end = () => resolve({ kind: "detached" });
    signal.addEventListener("abort", end);
    terminal.reset();
    // As the session says it: without it the view tells its size once more (T2918).
    terminal.setSize(size);
    terminal.goLive();
    onLive(true);
    said(session, size);
    return {
      finished: promise,
      onResize: async next => {
        said(session, next);
        return "written";
      },
      onInput: async () => "written",
      detach: async () => end(),
    };
  },
  waitForSetup: async () => ({ kind: "ready" }),
};

//
// Component.
//

const state = await openWindowState();
const old = process.env.TP_SAVED;

render(<Terminal service={service} saved={state && old ? { ...state, layout: decode(old) } : state} />);
