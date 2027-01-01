// An app of several windows (test/several_windows.py, and on macOS several_windows_mac.py;
// docs/app-structure.md, "Several windows"): each has a title bar that moves it, a button that counts
// its presses, a field, a menu and a line of text that the check changes from outside. A socket at SEVERAL_SOCK takes one JSON line and answers one:
//
//   {"cmd":"set","ids":["a","b"]}      renders the windows of these names, in this order; answers once
//                                      the first frame that shows it is on screen, with `ms` from the line;
//                                      with "blank":["b"], those have nothing in them, and it answers at once
//   {"cmd":"tick","id":"b"}            changes the text of that window; answers once it is on screen
//   {"cmd":"shown","ids":["a","b"]}    changes the text of these windows in one commit, and asks `presentedIn`
//                                      of each; with "of":"none", changes nothing; with "after", gives up
//                                      after so many milliseconds. The answers are written as they come
//   {"cmd":"title","id":"b","to":"T"}  gives it another title
//   {"cmd":"fixed","id":"b","to":true}  that window may not be closed by the person; false: it may again
//   {"cmd":"blank","id":"c"}           renders one more, with nothing in it
//   {"cmd":"fill","id":"c"}            gives that one its content
//   {"cmd":"swap","id":"c"}            puts another `<Window>` of the same `id` in its place
//   {"cmd":"work"}, {"cmd":"done"}     it has work under way, or none (`setUnfinishedWork`); with "id", in
//                                      that window
//   {"cmd":"heir","id":"c"}            the next window that the person closes makes way for this one
//   {"cmd":"plan","of":"F"}            what a launch with a folder of the name F does: renders the windows
//                                      "ids", and answers "to", "after" so many milliseconds
//   {"cmd":"bring","id":"a"}           `bringForward`; with "ids", for each of them, in one go
//   {"cmd":"askquit"}, {"cmd":"quit"}  what its Quit command does; `quit()`
//   {"cmd":"hold","until":FILE}        holds the app's thread, once it has answered, until that file is there
//   {"cmd":"place","id":"a"}           where the focus is in that window: "place", with none left out
//   {"cmd":"state"}                    the names of the windows it renders
//   {"cmd":"spawn"}                    starts a program and a worker thread from the app's thread, which both
//                                      stay; answers with the program's `pid`
//
// A window whose name begins with `d` or `q` asks a question (test/may_confirm.py): a default button, a
// cancel button, a field whose Return confirms, a menu and the key Y, each of which asks `mayConfirm()`. A
// `q` goes once it is confirmed.
//
// What happens to it is written to SEVERAL_OUT, a JSON line each: a window closed by the person or
// resized by them, a key that no element used and which window heard it, a press, a menu's choice, a
// launch, a quit asked, `closing`, the answer of `presentedIn` (`presented-in`), what each window tells of itself (`signal`, and `on-shown` as an app
// hears it), and in a question `confirm`, with the answer of `mayConfirm()`, and `cancel`.
//
// SEVERAL_IDS are the windows of a visible start (none by default: the first `set` opens the first).
// SEVERAL_LAYOUT=unified: each frame is the material of its window.
// With SEVERAL_OWN=1 each has a field that corrects and a knob to drag as well, of the same names in all.
import { spawn } from "node:child_process";
import { appendFileSync, existsSync, rmSync } from "node:fs";
import { createServer } from "node:net";
import { basename } from "node:path";
import { Worker } from "node:worker_threads";
import { useContext, useEffect, useLayoutEffect, useRef, useState, type FC } from "react";
import { Button, Draggable, Menu, TextInput, WindowFrame } from "@rouge-kit/components";
import {
  addKeyListener, addWindowSignalListener, axis, bringForward, isWindowlessStart, mayConfirm, native, notifyOnNextCommit, onClosing, onLaunch, presentedIn, quit, render, request, setUnfinishedWork, SurfaceContext, Window, within, type HostNode, type WindowSize,
} from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const OUT = process.env.SEVERAL_OUT ?? "";
const SOCK = process.env.SEVERAL_SOCK ?? "";
const LAYOUT = process.env.SEVERAL_LAYOUT === "unified" ? "unified" : "divided";
const START = (process.env.SEVERAL_IDS ?? "").split(",").filter(Boolean);
/** Each its own, so that one window's cannot pass for another's (several_windows.py has them too). */
const SIZES: Record<string, WindowSize> = { a: { width: 420, height: 300 }, b: { width: 520, height: 360 }, c: { width: 460, height: 330 }, d1: { width: 480, height: 400 }, large: { width: 4000, height: 3000 } };
const MINIMUMS: Record<string, WindowSize> = { a: { width: 300, height: 200 }, b: { width: 340, height: 240 }, c: { width: 320, height: 220 } };
const ENTRIES = [{ value: "one", label: "One" }, { value: "two", label: "Two" }];

const HAS_OWN = process.env.SEVERAL_OWN === "1";

const note = (line: object) => {
  if (OUT) appendFileSync(OUT, JSON.stringify({ ...line, at: Date.now() }) + "\n");
};

//
// Props.
//

interface ContentProps {
  readonly id: string;
}

interface EarProps {
  readonly id: string;
}

interface QuestionProps {
  readonly id: string;
  readonly onConfirm: () => void;
}

interface OneProps {
  readonly id: string;
  readonly onClose: () => void;
}

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  items-start
  gap-2
  p-4
`;

const Line = tiwi.text`
  text-sm
  text-primary
`;

const Track = tiwi.view`
  relative
  w-60
  h-5
  rounded-full
  bg-fill-3
`;

const Knob = tiwi(Draggable)`
  size-5
  rounded-full
  bg-knob
`;

//
// Component.
//

/** What the check changes from outside, by the window's name. */
const fromSocket: { set: (ids: readonly string[]) => void; swap: (id: string) => void; fill: Record<string, () => void>; tick: Record<string, () => void>; title: Record<string, (to: string) => void>; fixed: Record<string, (to: boolean) => void>; place: Record<string, () => Promise<unknown>> } = { set: () => {}, swap: () => {}, fill: {}, tick: {}, title: {}, fixed: {}, place: {} };
let rendered: readonly string[] = [];
let heir: string | undefined;
const blank = new Set<string>();

const Own: FC<ContentProps> = props => {
  const { id } = props;
  const [place, setPlace] = useState(0);
  return (
    <>
      <TextInput testID="prose" label={`Prose of ${id}`} spelling="correct" />
      <Track>
        <Knob testID="knob" place={[place, 0]} constraints={[axis("x"), within("parent")]}
          onDrag={(e) => { note({ event: "drag", id, phase: e.phase, x: Math.round(e.placed[0]), isCanceled: e.isCanceled }); setPlace(e.placed[0]); }} />
      </Track>
    </>
  );
};

const Content: FC<ContentProps> = props => {
  const { id } = props;
  const [presses, setPresses] = useState(0);
  const [ticks, setTicks] = useState(0);
  const surface = useContext(SurfaceContext);
  const page = useRef<HostNode>(null);
  useEffect(() => addKeyListener(({ key }) => note({ event: "key", id, key }), surface), [id, surface]);
  // As its `<CommandWindow>` would.
  useLayoutEffect(() => native.publishCommands(() => ({ menus: [`Menus of ${id}`] }), surface), [id, surface]);
  useEffect(() => {
    fromSocket.tick[id] = () => setTicks((n) => n + 1);
    fromSocket.place[id] = async () => page.current && (await native.focusPlace(page.current));
  }, [id]);
  // The field and the menu have the same id in every window, as in an app with two of one kind.
  return (
    <Page ref={page} id={`page-${id}`}>
      <Line id={`line-${id}`}>{`${id} at ${ticks}`}</Line>
      <Button testID={`press-${id}`} onPress={() => { note({ event: "press", id }); setPresses((n) => n + 1); }}>{`pressed ${presses}`}</Button>
      <TextInput testID="field" label={`Field of ${id}`} />
      <Menu testID="menu" label={`Menu of ${id}`} entries={ENTRIES} onAction={(value) => note({ event: "menu", id, value })}
        trigger={<Button>Menu</Button>} />
      {HAS_OWN && <Own id={id} />}
    </Page>
  );
};

/** Asks something that is confirmed or canceled. */
const Question: FC<QuestionProps> = props => {
  const { id, onConfirm } = props;
  const confirm = (by: string) => {
    const isConfirmed = mayConfirm();
    note({ event: "confirm", id, by, isConfirmed });
    if (isConfirmed) onConfirm();
  };
  const surface = useContext(SurfaceContext);
  useEffect(() => addKeyListener(({ key }) => void (key === "y" && confirm("key")), surface), [id, surface]);
  return (
    <Page>
      <Button testID={`save-${id}`} isDefault onPress={() => confirm("press")}>Save</Button>
      <Button testID={`cancel-${id}`} isCancel onPress={() => note({ event: "cancel", id })}>Cancel</Button>
      <TextInput testID="field" label={`Field of ${id}`} onSubmit={() => confirm("submit")} />
      <Menu testID="menu" label={`Menu of ${id}`} entries={ENTRIES} onAction={() => confirm("menu")} trigger={<Button>Menu</Button>} />
    </Page>
  );
};

/** Hears what its window tells of itself, also while nothing else is in it. */
const Ear: FC<EarProps> = props => {
  const { id } = props;
  const surface = useContext(SurfaceContext);
  useEffect(() => surface && addWindowSignalListener(({ kind, ms, isConfirmed }) => note({ event: "signal", id, kind, ms, isConfirmed }), surface), [id, surface]);
  return null;
};

const One: FC<OneProps> = props => {
  const { id, onClose } = props;
  const [title, setTitle] = useState(`Window ${id}`);
  const [isBlank, setBlank] = useState(blank.has(id));
  const [isFixed, setFixed] = useState(false);
  useEffect(() => {
    fromSocket.title[id] = setTitle;
    fromSocket.fixed[id] = setFixed;
    fromSocket.fill[id] = () => setBlank(false);
  }, [id]);
  return (
    <Window id={id} title={title} isClosable={!isFixed} initialSize={SIZES[id]} minSize={MINIMUMS[id]}
      onClose={(reason) => { note({ event: "window-closed", id, reason }); onClose(); }}
      onShown={() => note({ event: "on-shown", id })}
      onResizeEnd={(size) => note({ event: "resized", id, size: [size.width, size.height] })}>
      <Ear id={id} />
      {!isBlank && (
        <WindowFrame title={title} isAppWindow layout={LAYOUT} testID={`frame-${id}`}>
          {/^[dq]/.test(id) ? <Question id={id} onConfirm={() => id.startsWith("q") && onClose()} /> : <Content id={id} />}
        </WindowFrame>
      )}
    </Window>
  );
};

const App: FC = () => {
  const [ids, setIds] = useState<readonly string[]>(isWindowlessStart() ? [] : START);
  const [swaps, setSwaps] = useState<Record<string, number>>({});
  useEffect(() => {
    fromSocket.set = setIds;
    fromSocket.swap = (id) => setSwaps((now) => ({ ...now, [id]: (now[id] ?? 0) + 1 }));
  }, []);
  useEffect(() => onLaunch((launch) => {
    note({ event: "launch", kind: launch.kind });
    // What the check has planned for a launch with this folder.
    const plan = launch.kind === "open" ? plans.get(basename(String(launch.paths[0]))) : undefined;
    if (!plan) return;
    const act = () => {
      if (plan.ids) setIds(plan.ids);
      return plan.answer ?? undefined;
    };
    return plan.after ? new Promise((done) => setTimeout(() => done(act()), plan.after)) : act();
  }), []);
  rendered = ids;
  return ids.map((id) => <One key={`${id} ${swaps[id] ?? 0}`} id={id} onClose={() => { const next = heir; heir = undefined; setIds((now) => now.flatMap((other) => (other !== id ? other : next ?? []))); }} />);
};

/** What a launch with a folder of this name does: the windows from then on, and what it answers, after so
 *  many milliseconds. */
const plans = new Map<string, { ids?: readonly string[]; answer?: string | false | null; after?: number }>();

onClosing((reason) => note({ event: "closing", reason }));

if (SOCK) {
  rmSync(SOCK, { force: true });
  createServer((c) => {
    let buf = "";
    c.on("data", (d) => {
      buf += d;
      const nl = buf.indexOf("\n");
      if (nl < 0) return;
      const { cmd, id, ids, to, of, after, blank: withNothing = [], until } = JSON.parse(buf.slice(0, nl));
      const answer = (o: object) => c.end(JSON.stringify(o) + "\n");
      const onceShown = () => {
        const asked = Date.now();
        void notifyOnNextCommit().then(({ ms }) => answer({ ms: Math.round((ms - asked) * 10) / 10 }));
      };
      if (cmd === "set") {
        for (const one of withNothing) blank.add(one);
        if (ids.length && !withNothing.length) onceShown();
        else answer({});
        fromSocket.set(ids);
      } else if (cmd === "tick") {
        onceShown();
        fromSocket.tick[id]!();
      } else if (cmd === "shown") {
        if (of !== "none") for (const one of ids) fromSocket.tick[one]!();
        const signal = after === undefined ? undefined : AbortSignal.timeout(after);
        for (const one of ids) void presentedIn(one, { signal }).then(({ isShown }) => note({ event: "presented-in", id: one, isShown }));
        answer({});
      } else if (cmd === "blank") {
        // Its first frame waits for its content: nothing to wait for here.
        blank.add(id);
        fromSocket.set([...rendered, id]);
        answer({});
      } else if (cmd === "fill") {
        blank.delete(id);
        onceShown();
        fromSocket.fill[id]!();
      } else if (cmd === "heir") {
        heir = id;
        answer({});
      } else if (cmd === "place") {
        void fromSocket.place[id]!().then((place) => answer({ place }));
      } else if (cmd === "swap") {
        if (withNothing.length) answer({});
        else onceShown();
        fromSocket.swap(id);
      } else if (cmd === "plan") {
        plans.set(of, { ids, answer: to, after });
        answer({});
      } else if (cmd === "bring") {
        answer({ isOpen: ((ids ?? [id]) as string[]).map((one) => bringForward(one)).every(Boolean) });
      } else if (cmd === "bring-close") {
        // Asked forward and taken away in the same turn: the answer to the asking comes after.
        bringForward(id);
        fromSocket.set(ids);
        answer({});
      } else if (cmd === "title") {
        fromSocket.title[id]!(to);
        answer({});
      } else if (cmd === "fixed") {
        fromSocket.fixed[id]!(to);
        answer({});
      } else if (cmd === "work") {
        setUnfinishedWork({ summary: "Copying 214 photos", windowId: id, onQuitRequest: () => note({ event: "quit-request" }) });
        answer({});
      } else if (cmd === "done") {
        setUnfinishedWork(undefined);
        answer({});
      } else if (cmd === "quit") {
        answer({});
        quit();
      } else if (cmd === "askquit") {
        answer({});
        request({ op: "quit", asks: true });
      } else if (cmd === "hold") {
        c.end("{}\n", () => {
          const nothing = new Int32Array(new SharedArrayBuffer(4));
          while (!existsSync(until)) Atomics.wait(nothing, 0, 0, 2);
        });
      } else if (cmd === "spawn") {
        new Worker("setInterval(() => {}, 1000)", { eval: true }).once("online", () => answer({ pid: spawn("sleep", ["600"], { stdio: "ignore" }).pid }));
      } else if (cmd === "state") {
        answer({ ids: rendered });
      } else {
        answer({ error: `unknown command ${cmd}` });
      }
    });
  }).listen(SOCK);
}

render(<App />);
