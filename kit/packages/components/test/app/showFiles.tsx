// A stand-in for Files, which answers "Show in Files" over a made-up Home (test/show_in_files.py,
// T1041). Its package.json declares Files' id, `runsWithoutWindow` and `opensWithin`.
//
// What it does as the real one must: nothing of its window or its place changes until the folder and
// the item are the measured ones; then one visit, `comeForward`, and `shown` once the frame with the
// row selected was presented. What it does not: one window at most, its place kept in memory, no
// database, and no scrolling to the row.
//
// Each request and each change of its place is a JSON line in SHOW_OUT. SHOW_MODE makes it
// misbehave: `silent` comes forward and answers only after its time, `throw` fails with a path in its
// words, `unproven` says that nothing proves the item, `superseded` that its visit was not seen,
// `hold` waits for the file SHOW_GO, `later` asks for a window that opens only after its answer.
import { appendFileSync, closeSync, existsSync, openSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { useSyncExternalStore, type FC } from "react";
import { serveShowRequests, type ShowAnswer, type ShownItem, type ShowTurn } from "@rouge-kit/apps";
import { identifyEntries } from "@rouge-kit/fs";
import { isWindowlessStart, notifyOnNextCommit, render, Window } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Types.
//

/** Where the window is: what a refused or a changed request must leave as it was. Names in hex. */
interface Place {
  readonly isOpen: boolean;
  readonly folder: string;
  readonly filter: string;
  readonly selected: string;
  readonly history: readonly string[];
  /** A second window, called `later`. */
  readonly hasLater: boolean;
}

//
// Constants.
//

const HOME = join(process.env.HOME ?? "", "files");
const OUT = process.env.SHOW_OUT ?? "";
const MODE = process.env.SHOW_MODE ?? "";
/** Past the 5 seconds there are for an answer. */
const LATE_MS = 6000;

const hex = (bytes: string | Uint8Array) => Buffer.from(bytes).toString("hex");
const note = (line: object) => appendFileSync(OUT, JSON.stringify(line) + "\n");
const wait = (ms: number) => new Promise(done => setTimeout(done, ms));

const store = {
  place: {
    isOpen: !isWindowlessStart(),
    folder: "",
    filter: "a filter that hides every row",
    selected: hex("before"),
    history: [hex("before")],
    hasLater: false,
  } as Place,
  listeners: new Set<() => void>(),
};
const subscribe = (listener: () => void) => {
  store.listeners.add(listener);
  return () => void store.listeners.delete(listener);
};
const change = (to: Partial<Place>) => {
  store.place = { ...store.place, ...to };
  note({ event: "place", place: store.place });
  store.listeners.forEach(listener => listener());
};

/** Whether the folder and the item are the measured ones now. */
async function measured({ folder, name, was }: ShownItem): Promise<ShowAnswer | undefined> {
  const path = Buffer.concat([Buffer.from(`${HOME}/`), Buffer.from(folder)]);
  let directory: number;
  try {
    directory = openSync(path, "r");
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code === "ENOENT") return { kind: "changed" };
    throw error;
  }
  try {
    const now = await identifyEntries(directory, [name]);
    for (const [is, expected] of [[now.directory, was.folder], [now.entries[0]!, was.item]] as const) {
      if (is.kind === "missing") return { kind: "changed" };
      if (is.kind !== "identified") return { kind: "unconfirmed", reason: "noProof" };
      if (!Buffer.from(is.identity).equals(expected.identity)) return { kind: "changed" };
    }
    return undefined;
  } finally {
    closeSync(directory);
  }
}

async function show(request: ShownItem, turn: ShowTurn): Promise<ShowAnswer> {
  note({ event: "request", folder: hex(request.folder), name: hex(request.name) });
  turn.signal.addEventListener("abort", () => note({ event: "aborted" }));
  if (MODE === "throw") throw Object.assign(new Error(`cannot read ${join(HOME, String(request.folder), String(request.name))}`), { code: "EIO" });
  if (MODE === "unproven") return { kind: "unconfirmed", reason: "noProof" };
  if (MODE === "superseded") return { kind: "unconfirmed", reason: "noAnswer" };
  if (MODE === "silent") {
    await wait(LATE_MS);
    note({ event: "came-late", isWaitedFor: turn.comeForward() });
    return { kind: "shown" };
  }
  while (MODE === "hold" && !existsSync(process.env.SHOW_GO ?? "")) await wait(5);
  const other = await measured(request);
  if (other) return other;
  const presented = notifyOnNextCommit();
  turn.comeForward(MODE === "later" ? "later" : undefined);
  change({ isOpen: true, folder: hex(request.folder), filter: "", selected: hex(request.name), history: [...store.place.history, hex(request.folder)] });
  // The request still lives here, so the window was asked for while it did.
  await presented;
  if (MODE !== "later") return { kind: "shown" };
  setTimeout(() => change({ hasLater: true }), 100);
  return { kind: "changed" };
}

serveShowRequests(show);

//
// Style.
//

const Page = tiwi.view`
  w-full
  h-full
  bg-white
  p-4
`;

const Item = tiwi.text`
  text-xs
  text-primary
`;

//
// Component.
//

const App: FC = () => {
  const place = useSyncExternalStore(subscribe, () => store.place);
  const folder = Buffer.concat([Buffer.from(`${HOME}/`), Buffer.from(place.folder, "hex")]);
  const names = place.isOpen && existsSync(folder) ? readdirSync(folder) : [];

  return (
    <>
      {place.isOpen && (
        <Window onClose={() => change({ isOpen: false })}>
          <Page id="page">
            {names.filter(name => name.includes(place.filter)).map(name => (
              <Item key={hex(name)}>{hex(name) === place.selected ? `> ${name}` : name}</Item>
            ))}
          </Page>
        </Window>
      )}
      {place.hasLater && (
        <Window id="later" onClose={() => change({ hasLater: false })}>
          <Page />
        </Window>
      )}
    </>
  );
};

render(<App />);
