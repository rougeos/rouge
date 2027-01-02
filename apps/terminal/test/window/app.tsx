// The real Terminal in a window, over a stand-in for the environments' service (test/window.py,
// T3156). The shells are no programs: each says what it was sent on the error output, "tk: {…}",
// and ends at Control-D.
import { render } from "@rouge-kit/react";
import type { Environment, Session } from "../../src/sessions.ts";
import { Terminal } from "../../src/terminal.tsx";
import type { Service } from "../../src/useSessions.ts";
import type { WindowState } from "../../src/windowState.ts";

const say = (what: object) => console.error(`tk: ${JSON.stringify(what)}`);

// "other" stays in the sessions menu: it is no tab, and holds no window open.
const sessions = ["one", "other"];
const listed = (): readonly Environment[] => [{
  id: "web", name: "web", state: "running", folders: [], ended: [],
  sessions: sessions.map(id => ({ id, name: "", windows: 0 })),
}];
let created = 0;
// For `.unanswered`: the holders do not answer the first list (T3246).
let isSilent = process.env.TK_UNANSWERED === "1";

const service: Service = {
  list: async () => {
    const value = listed();
    if (!isSilent) return { kind: "done", value };
    isSilent = false;
    return { kind: "done", value: value.map(host => ({ ...host, sessions: [], unanswered: sessions })) };
  },
  create: async environment => {
    const session = `new${++created}`;
    say({ session, created: true });
    sessions.push(session);
    return { kind: "done", value: { environment, session } };
  },
  connect: (pair: Session, terminal, _size, _signal, _onRefresh, onLive) => {
    let resolve: (end: { kind: "ended" } | { kind: "detached" }) => void = () => {};
    const promise = new Promise<{ kind: "ended" } | { kind: "detached" }>(done => {
      resolve = done;
    });
    terminal.reset();
    void terminal.write(new TextEncoder().encode(`p ${pair.session}\nn\n`));
    terminal.goLive();
    onLive?.(true);
    return {
      finished: promise,
      onResize: async () => "written",
      onInput: async bytes => {
        const input = new TextDecoder().decode(bytes);
        say({ session: pair.session, input });
        if (input === "key ctrl+d\n" || input === "\x04") {
          resolve({ kind: "ended" });
        }
        return "written";
      },
      detach: async () => {
        say({ session: pair.session, detached: true });
        resolve({ kind: "detached" });
      },
    };
  },
  waitForSetup: async () => ({ kind: "ready" }),
};

// Terminal starts a shell by itself, and so waits for one, only over a saved state it could open.
// `saved` is that of a first start, and keeps nothing.
const saved = isSilent ? { save: () => {}, keep: () => {} } as unknown as WindowState : undefined;

render(<Terminal service={service} saved={saved} />);
