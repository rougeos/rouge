// An app that runs without a window (test/lifetime.py; docs/app-structure.md, "An app that runs
// without a window"). Started in a folder whose package.json declares `kit.runsWithoutWindow`,
// and in one that does not (where `<Window>` only renders its content). Its window holds a page
// of rows. A socket at LIFETIME_SOCK takes one JSON line and answers one:
//
//   {"cmd":"open"}   renders the <Window>; answers once its first frame is on screen, with `ms`
//                    from the line to that frame
//   {"cmd":"close"}  removes it
//   {"cmd":"quit"}   ends the app, by its own call (`quit()`)
//   {"cmd":"work"}   it has work under way from now on (`setUnfinishedWork`, with the `summary` given);
//                    {"cmd":"done"}: none. With `then`, a second summary follows `after` ms later, and the
//                    answer says after how many it did
//   {"cmd":"saves"}  `count` pieces of work that each end at once, `gap` ms apart (0: a burst); answers
//                    the median and the 95th percentile of a piece's two calls, in µs (T1257)
//   {"cmd":"start"}  announces that work, and does it if it may: it makes the file `to` (T1055)
//   {"cmd":"askquit"} and {"cmd":"closewindow"}: what its Quit and Close Window commands do
//   {"cmd":"throw"}  throws an error nothing catches, which ends the app's thread (T809)
//   {"cmd":"stay"}   the window may not be closed or minimized (`isClosable`, `isMinimizable`;
//                    from the start with LIFETIME_STAYS=1); {"cmd":"free"}: it may again
//   {"cmd":"block"}  holds the app's thread LIFETIME_BLOCK_MS, once it has answered
//   {"cmd":"hold"}   holds the app's thread, once it has answered, until the file `until` is there. With
//                    `stays`, its window then may not be closed or minimized, which is sent at once,
//                    and the thread is held on until that file is gone
//   {"cmd":"pieces"} works for `ms`, once it has answered, in pieces of 400 ms with a turn between two
//   {"cmd":"state"}  whether the window is rendered, and how many times the person closed it
//   {"cmd":"memory"} after two forced collections: the JavaScript heap (in use, its pages, what
//                    it holds outside), the reconciler's
//                    host nodes that events can reach (`stats.nodes`) and those still alive
//   {"cmd":"rest"}   with no collection of its own: the collections at rest the framework asked
//                    (T541; react's release.ts) and the JavaScript heap as they left it
//
// With LIFETIME_ROWS set, the page holds that many buttons, each with its own handler, in place of
// 40 lines of text: the heavier window of T541's measurement. With LIFETIME_LIST set, it holds a
// list of that many rows instead, whose rows the core builds from a template (as a table's).
// With LIFETIME_HOLD_PRESS set, a press of the second button holds the app's thread until that file
// is there.
// With LIFETIME_HOLD_LOAD set, its thread is held before its first render, as by code that loads, until
// that file is there (T662).
// With LIFETIME_CONTROLS=1, the page starts with the room for the window's own buttons, as a title bar
// of the app's own has it.
// With LIFETIME_MATERIAL=1, the page starts with a strip of the window's material, wider at every
// second opening of the window.
//
// With LIFETIME_HANDOFF=1, the person's close of the window is answered with another `<Window>`, whose
// page is `transfer`, until {"cmd":"done"}; with LIFETIME_HANDOFF=ignore, with nothing at all.
// With LIFETIME_KEYS=1, the window has the app's commands, in a shortcut table with nothing in it (T2754).
//
// Each closing reason, each quit it was asked for and each close by the person is written to LIFETIME_OUT, a JSON line each,
// and the moment it renders (with whether the app's own code still sees the activation token it
// was started with, T511). A launch shows the window (an activate, an open, the action `show`;
// the action `echo` shows nothing). LIFETIME_HOLD_MS
// holds its first render that long, so that the person can close the window before the app has
// drawn into it (T569); with LIFETIME_NULL_FIRST, it first renders nothing. With LIFETIME_HIDDEN_START,
// it wants no window for its start: its `<Window>` is hidden (isShown false) and the start's own
// launch shows nothing; the next launch shows it. LIFETIME_KEY is a file that stands for a window kept in the app's
// database (D501), as Files keeps one: written as a window opens, before the first render too,
// and removed when the person's close retires it (`onClose`, or `closing` with `closed`).
import { appendFileSync, existsSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:net";
import { getHeapStatistics, queryObjects, setFlagsFromString } from "node:v8";
import { runInNewContext } from "node:vm";
import { Fragment, useEffect, useState, type FC, type ReactNode } from "react";
import { CommandWindow, defineShortcuts, useCommandRegistry } from "@rouge-kit/commands";
import { Button, List, type ListItem } from "@rouge-kit/components";
import {
  HostNode, instantly, isWindowlessStart, notifyOnNextCommit, onClosing, onLaunch, quit, render, request, setUnfinishedWork, stats, Window,
} from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const OUT = process.env.LIFETIME_OUT ?? "";
const SOCK = process.env.LIFETIME_SOCK ?? "";
const BUTTONS = Number(process.env.LIFETIME_ROWS ?? 0);
const LISTED: readonly ListItem[] = Array.from({ length: Number(process.env.LIFETIME_LIST ?? 0) }, (_, i) => ({ id: `r${i}`, title: `Row ${i + 1}` }));
const ROWS = Array.from({ length: BUTTONS || 40 }, (_, i) => `Row ${i + 1}`);
const HAS_MATERIAL = process.env.LIFETIME_MATERIAL === "1";
const KEY = process.env.LIFETIME_KEY ?? "";
const HANDOFF = process.env.LIFETIME_HANDOFF ?? "";
const HAS_CONTROLS = process.env.LIFETIME_CONTROLS === "1";
const HOLD_PRESS = process.env.LIFETIME_HOLD_PRESS ?? "";
const HOLD_LOAD = process.env.LIFETIME_HOLD_LOAD ?? "";
const HIDDEN_START = process.env.LIFETIME_HIDDEN_START === "1";

const note = (line: object) => {
  if (OUT) appendFileSync(OUT, JSON.stringify({ ...line, at: Date.now() }) + "\n");
};

const keepWindow = () => {
  if (KEY) writeFileSync(KEY, "open");
};

const retireWindow = () => {
  if (KEY) rmSync(KEY, { force: true });
};

/** Holds the thread while the file is not as `isThere` says. */
const holdUntil = (path: string, isThere: boolean) => {
  const nothing = new Int32Array(new SharedArrayBuffer(4));
  while (existsSync(path) !== isThere) Atomics.wait(nothing, 0, 0, 2);
};

const memory = () => {
  setFlagsFromString("--expose-gc");
  const gc = runInNewContext("gc") as () => void;
  setFlagsFromString("--no-expose-gc");
  gc();
  gc();
  const heap = getHeapStatistics();
  return {
    heapUsedKb: Math.round(heap.used_heap_size / 1024),
    heapPhysicalKb: Math.round(heap.total_physical_size / 1024),
    externalKb: Math.round(heap.external_memory / 1024),
    nodes: stats.nodes,
    liveHostNodes: queryObjects(HostNode, { format: "count" }),
  };
};

const rest = () => {
  const heap = getHeapStatistics();
  return {
    releases: stats.releases,
    held: stats.releasesCancelled,
    lastMs: Math.round(stats.lastReleaseMs * 100) / 100,
    maxMs: Math.round(stats.maxReleaseMs * 100) / 100,
    heapUsedKb: Math.round(heap.used_heap_size / 1024),
    heapPhysicalKb: Math.round(heap.total_physical_size / 1024),
  };
};

//
// Style.
//

const Page = tiwi.view`
  w-full
  h-full
  bg-white
  p-4
  gap-1
`;

const Strip = tiwi.view`
  w-24
  h-10
`;

const WideStrip = tiwi(Strip)`
  w-40
`;

const ControlsRoom = tiwi.view`
  w-[70px]
  h-7
`;

const RowText = tiwi.text`
  text-xs
  text-primary
`;

//
// Component.
//

let setOpenFromSocket: (isOpen: boolean) => void = () => {};
let setStaysFromSocket: (stays: boolean) => void = () => {};
let endTransferFromSocket: () => void = () => {};
let closes = 0;
let isRendered = false;
let launches = 0;

const KEYMAP = defineShortcuts([], {});

const Keys: FC<{ readonly children: ReactNode }> = props => {
  const { children } = props;
  return <CommandWindow registry={useCommandRegistry(KEYMAP)}>{children}</CommandWindow>;
};

// What is around the page: the commands, only where a check asks for them.
const Around: FC<{ readonly children: ReactNode }> = process.env.LIFETIME_KEYS === "1" ? Keys : Fragment;

const App: FC = () => {
  const [isOpen, setOpen] = useState(!isWindowlessStart());
  const [isShown, setShown] = useState(!HIDDEN_START);

  const [stays, setStays] = useState(process.env.LIFETIME_STAYS === "1");

  const [isTransfer, setTransfer] = useState(false);

  useEffect(() => {
    endTransferFromSocket = () => setTransfer(false);
    setOpenFromSocket = setOpen;
    setStaysFromSocket = setStays;
  }, []);

  // Registered once the app is mounted, as an app's controller registers it: the start's own
  // launch waits for it.
  useEffect(
    () =>
      onLaunch((launch) => {
        note({ event: "launch", launch });
        if (launch.kind === "action" && launch.name !== "show") return;
        if (HIDDEN_START && ++launches === 1) return;
        keepWindow();
        setShown(true);
        setOpen(true);
      }),
    [],
  );

  isRendered = isOpen || isTransfer;
  if (isTransfer) {
    return (
      <Window key="transfer" isClosable={false} onClose={() => note({ event: "transfer-closed" })}>
        <Page id="transfer">
          <RowText>Copying 214 photos</RowText>
        </Page>
      </Window>
    );
  }
  if (!isOpen) return null;

  return (
    <Window
      isClosable={!stays}
      isMinimizable={!stays}
      isShown={isShown}
      onClose={(reason) => {
        closes++;
        note({ event: "window-closed", reason });
        if (HANDOFF === "ignore") return;
        retireWindow();
        setOpen(false);
        setTransfer(HANDOFF === "1");
      }}
    >
      <Around>
        <Page id="page">
          {HAS_CONTROLS && <ControlsRoom windowControls={{ start: 8, center: 14 }} />}
          {HAS_MATERIAL && (closes % 2 ? <WideStrip isWindowMaterial /> : <Strip isWindowMaterial />)}
          {LISTED.length ? (
            <List label="Rows" items={LISTED} />
          ) : (
            ROWS.map((r, i) =>
              BUTTONS ? (
                <Button
                  key={r}
                  testID={`press-${i + 1}`}
                  onPress={() => {
                    note({ event: "press", row: r });
                    if (HOLD_PRESS && r === ROWS[1]) holdUntil(HOLD_PRESS, true);
                  }}
                >
                  {r}
                </Button>
              ) : (
                <RowText key={r}>{r}</RowText>
              ),
            )
          )}
        </Page>
      </Around>
    </Window>
  );
};

onClosing((reason) => {
  note({ event: "closing", reason });
  if (reason === "closed") retireWindow();
});

if (!isWindowlessStart()) keepWindow();


if (SOCK) {
  rmSync(SOCK, { force: true });
  createServer((c) => {
    let buf = "";
    c.on("data", (d) => {
      buf += d;
      const nl = buf.indexOf("\n");
      if (nl < 0) return;
      const { cmd, ms, stays, summary, then, after, count, gap, to, until } = JSON.parse(buf.slice(0, nl));
      const answer = (o: object) => c.end(JSON.stringify(o) + "\n");
      if (cmd === "open") {
        const asked = Date.now();
        notifyOnNextCommit().then(({ ms }) => answer({ ms: Math.round((ms - asked) * 10) / 10 }));
        keepWindow();
        setOpenFromSocket(true);
      } else if (cmd === "close") {
        setOpenFromSocket(false);
        answer({});
      } else if (cmd === "quit") {
        answer({});
        quit();
      } else if (cmd === "work") {
        announce(summary ?? "Copying 214 photos");
        const from = performance.now();
        if (!then) answer({});
        else
          setTimeout(() => {
            announce(then);
            answer({ ms: Math.round(performance.now() - from) });
          }, after);
      } else if (cmd === "saves") {
        saves(count, gap).then(answer);
      } else if (cmd === "start") {
        const mayStart = setUnfinishedWork({ summary: "Copying 214 photos", onQuitRequest: () => note({ event: "quit-request" }) });
        if (mayStart) writeFileSync(to, "");
        answer({ mayStart });
      } else if (cmd === "done") {
        setUnfinishedWork(undefined);
        endTransferFromSocket();
        answer({});
      } else if (cmd === "askquit" || cmd === "closewindow") {
        answer({});
        request(cmd === "askquit" ? { op: "quit", asks: true } : { op: "closeWindow" });
      } else if (cmd === "throw") {
        c.end("{}\n", () => { throw new Error("on purpose"); });
      } else if (cmd === "stay" || cmd === "free") {
        setStaysFromSocket(cmd === "stay");
        answer({});
      } else if (cmd === "block") {
        c.end("{}\n", () => {
          for (const from = Date.now(); Date.now() - from < Number(process.env.LIFETIME_BLOCK_MS ?? 0); );
          note({ event: "unblocked" });
        });
      } else if (cmd === "hold") {
        c.end("{}\n", () => {
          holdUntil(until, true);
          if (!stays) return;
          instantly(() => setStaysFromSocket(true));
          // The batch goes out at the end of the task (the reconciler's own microtask), before this.
          queueMicrotask(() => holdUntil(until, false));
        });
      } else if (cmd === "pieces") {
        c.end("{}\n", () => {
          const from = Date.now();
          const piece = () => {
            for (const at = Date.now(); Date.now() - at < 400; );
            if (Date.now() - from < ms) setTimeout(piece, 0);
            else note({ event: "pieces-done" });
          };
          piece();
        });
      } else if (cmd === "state") {
        answer({ isRendered, closes });
      } else if (cmd === "memory") {
        answer(memory());
      } else if (cmd === "rest") {
        answer(rest());
      } else {
        answer({ error: `unknown command ${cmd}` });
      }
    });
  }).listen(SOCK);
}

const announce = (summary: string) => setUnfinishedWork({ summary, onQuitRequest: () => note({ event: "quit-request" }) });

const saves = async (count: number, gap: number) => {
  const took: number[] = [];
  for (let i = 0; i < count; i++) {
    const from = performance.now();
    announce("Saving");
    setUnfinishedWork(undefined);
    took.push((performance.now() - from) * 1000);
    if (gap) await new Promise((done) => setTimeout(done, gap));
  }
  took.sort((a, b) => a - b);
  return { median: Math.round(took[Math.floor(count / 2)]), p95: Math.round(took[Math.floor(count * 0.95)]) };
};

const start = () => {
  note({ event: "render", hasStartToken: (process.env.XDG_ACTIVATION_TOKEN ?? process.env.DESKTOP_STARTUP_ID) !== undefined });
  render(<App />);
};
const hold = Number(process.env.LIFETIME_HOLD_MS ?? 0);
// LIFETIME_NULL_FIRST: a first render of nothing at once, as an app that reads its data before
// its window's content renders; the `<Window>` comes after the hold.
if (process.env.LIFETIME_NULL_FIRST === "1") render(null);
if (HOLD_LOAD) holdUntil(HOLD_LOAD, true);
if (hold > 0) setTimeout(start, hold);
else start();
