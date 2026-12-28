import { readFileSync, writeFileSync } from "node:fs";
import { setTimeout as sleep } from "node:timers/promises";

/** The threads that are made from here on, for a test that ends one as if by itself. In each, `before` runs
 *  before its own code, and `bounds` take the place of its own. */
export function threadsMade(t, { before = "", bounds = {} } = {}) {
  const threads = process.getBuiltinModule("node:worker_threads"), { Worker } = threads, made = [];
  threads.Worker = class extends Worker {
    constructor(text, ...given) {
      super(before + Object.entries(bounds).reduce((all, [name, value]) => all.replace(new RegExp(`"${name}":\\d+`), `"${name}":${value}`), text), ...given);
      made.push(this);
    }
  };
  t.after(() => {
    threads.Worker = Worker;
  });
  return made;
}

/** What the folders' reader asks of the disk from here on, in its order: `[call, path]`, with `event` for a change
 *  that a watch told, and `close` for the end of one. `more` runs in its thread before each call, with `call` and
 *  `path`; it can `wait(ms)`, and refuses the call by an error that it throws. */
export async function readerTraced(t, root, { more = "", bounds } = {}) {
  await sleep(300); // The reader of the test before is over then.
  const file = `${root}.trace`;
  writeFileSync(file, "");
  const made = threadsMade(t, {
    bounds,
    before: `{
      const fs = process.getBuiltinModule("node:fs"), { appendFileSync, existsSync } = fs;
      const say = (...what) => appendFileSync(${JSON.stringify(file)}, JSON.stringify(what) + "\\n");
      const wait = ms => Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms);
      for (const call of ["watch", "lstatSync", "statSync", "readlinkSync", "opendirSync"]) {
        const does = fs[call];
        fs[call] = (at, options, onChange) => {
          const path = Buffer.from(at).toString("latin1");
          say(call, path);
          ${more};
          if (call !== "watch") return does(at, options);
          const watcher = does(at, options, (...given) => { say("event", path); onChange(...given); }), { close } = watcher;
          watcher.close = () => { say("close", path); close.call(watcher); };
          return watcher;
        };
      }
    };`,
  });
  const did = () => readFileSync(file, "utf8").split("\n").filter(Boolean).map(line => JSON.parse(line));
  return {
    made,
    did,
    count: (call, path) => did().filter(([its, at]) => its === call && at === path).length,
    /** How often each folder is watched now. */
    watched: () => did().reduce((open, [call, path]) => (call === "watch" || call === "close" ? { ...open, [path]: (open[path] ?? 0) + (call === "watch" ? 1 : -1) } : open), {}),
  };
}
