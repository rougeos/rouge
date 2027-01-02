// Time Move to Trash and Undo of many files through the controller, with Kit's
// file calls and the folder watcher, on Linux:
//   node apps/files/test/trashSelection.bench.mjs [repeats] [view]
// With "view" it compares a move alone with one while another window shows Trash.
// Each line is one run. "again" counts moves tried again after a later watch
// event, and "stopped" is a move or Undo that ended before the last item.
import { appendFileSync } from "node:fs";
import { mkdir, mkdtemp, readdir, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { setTimeout as sleep } from "node:timers/promises";
import { build as bundle } from "esbuild";
import { createElement, useLayoutEffect, useMemo, useSyncExternalStore } from "react";
import { create } from "react-test-renderer";
import * as kit from "@rouge-kit/fs";
import { FolderCache } from "../src/folderCache.ts";
import { folderRows } from "../src/folderRows.ts";

const output = fileURLToPath(new URL("../../../build/", import.meta.url));
await mkdir(output, { recursive: true });
const dir = await mkdtemp(join(output, "trash-bench-"));
const outfile = join(dir, "controller.mjs");
await bundle({
  stdin: {
    contents: `
      export { LiveDb } from "@rouge-kit/live-query";
      export { FilesWindows } from "./windowState.ts";
      export { FilesWindowContext, useWindowState } from "./useWindowState.ts";
      export { useTrashSelection } from "./useTrashSelection.ts";
      export { useTrash } from "./useTrash.ts";
      export { FolderCacheContext } from "./useFolder.ts";
    `,
    resolveDir: fileURLToPath(new URL("../src/", import.meta.url)),
  },
  outfile, platform: "node", format: "esm", bundle: true,
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
});
const {
  LiveDb, FilesWindows, FilesWindowContext, FolderCacheContext, useWindowState, useTrash, useTrashSelection,
} = await import(pathToFileURL(outfile).href);

async function until(what, done) {
  const end = performance.now() + 120_000;
  while (!done()) {
    if (performance.now() > end) throw new Error("Timed out: " + what);
    await sleep(1);
  }
}

const average = values => (values.reduce((sum, value) => sum + value, 0) / values.length).toFixed(1);

const cpu = since => {
  const { user, system } = process.cpuUsage(since);
  return Math.round((user + system) / 1000);
};

export async function run(size, count, writeEvery, isViewed) {
  const volume = await mkdtemp(join(dir, "volume-"));
  const work = join(volume, "files/Work");
  for (const path of ["files/Work", "trash/files", "trash/info"]) await mkdir(join(volume, path), { recursive: true });
  const all = Array.from({ length: size }, (_, i) => `file-${String(i).padStart(5, "0")}.txt`);
  for (const name of all) await writeFile(join(work, name), name);
  const names = all.slice(0, count);
  // A download in progress: one more file that keeps growing. No name changes.
  if (writeEvery) await writeFile(join(work, "zz-download.part"), "");

  const cache = new FolderCache(join(volume, "files"));
  const unsubscribe = cache.subscribe("Work", () => {});
  await cache.preload("Work");
  const open = cache.openHomeTrash.bind(cache);
  cache.openHomeTrash = () => open(volume, kit);
  const tries = new Map();
  let starts = [];
  const move = cache.moveToTrash.bind(cache);
  // A retry is another call for the same name, not another item.
  cache.moveToTrash = (...args) => {
    const times = tries.get(args[3]) ?? 0;
    tries.set(args[3], times + 1);
    if (!times) starts.push(performance.now());
    return move(...args);
  };
  const restore = cache.putBack.bind(cache);
  cache.putBack = (...args) => { starts.push(performance.now()); return restore(...args); };

  // Another window on Trash, which reads it all again when it changes.
  const reads = [];
  let discarded;
  cache.trashReader = {
    get: cache.get.bind(cache),
    preload: cache.preload.bind(cache),
    openHomeTrash: cache.openHomeTrash,
    listTrash: async (...args) => {
      const begin = performance.now();
      try {
        return await cache.listTrash(...args);
      } finally {
        reads.push({ ms: performance.now() - begin, end: performance.now() });
      }
    },
    putBack: cache.putBack.bind(cache),
  };
  // How often the view gave up and showed that it could not open Trash.
  let failures = 0;
  const Viewer = () => {
    const status = discarded?.status;
    discarded = useTrash(true, () => {}, () => {});
    if (discarded.status === "failed" && status !== "failed") failures++;
    return null;
  };

  const db = await LiveDb.open(":memory:");
  const windows = new FilesWindows(db);
  const view = windows.open();
  view.update({ path: "Work", selected: names });
  let trash;
  let shown;
  // What the browser does on each new listing: sort it, and drop what left
  // from the selection.
  const Read = () => {
    const { state, retainSelection } = useWindowState();
    const subscribe = useMemo(() => notify => cache.subscribe(state.path, notify), [state.path]);
    const snapshot = useSyncExternalStore(subscribe, () => cache.get(state.path, true));
    const { byName } = useMemo(() => folderRows(snapshot, state.direction, ""), [snapshot, state.direction]);
    useLayoutEffect(() => {
      if (snapshot) retainSelection(state, new Set(byName.keys()));
    }, [snapshot]);
    shown = snapshot;
    trash = useTrashSelection(state, snapshot, byName, cache);
    return null;
  };
  const root = create(createElement(FilesWindowContext.Provider, { value: view }, createElement(Read)));
  const other = isViewed ? create(createElement(FolderCacheContext.Provider, { value: cache },
    createElement(FilesWindowContext.Provider, { value: view }, createElement(Viewer)))) : undefined;
  const result = {};
  let writing;
  try {
    await sleep(200);
    await until("the first listing", () => trash?.canMove && shown === cache.get("Work"));
    if (writeEvery) writing = setInterval(() => appendFileSync(join(work, "zz-download.part"), "data"), writeEvery);
    for (const kind of ["move", "undo"]) {
      starts = [];
      reads.length = 0;
      failures = 0;
      const used = process.cpuUsage();
      const begin = performance.now();
      await (kind === "move" ? trash.move() : trash.undo());
      const end = performance.now();
      await until("the answer", () => !trash.isPending && trash.answer);
      const gaps = starts.map((start, i) => (starts[i + 1] ?? end) - start);
      const left = (await readdir(work)).length - (writeEvery ? 1 : 0);
      // How long the view takes to catch up, and what runs once it has.
      const moving = cpu(used);
      let viewed;
      if (isViewed) {
        await until("the view", () => discarded.items.length === (kind === "move" ? count : 0));
        const caughtUp = Math.round(performance.now() - end);
        await sleep(1000);
        const idle = process.cpuUsage();
        const before = reads.length;
        await sleep(2000);
        viewed = {
          caughtUp, moving, failures, reads: reads.length, late: reads.length - before, idle: cpu(idle),
          slowest: Math.round(Math.max(0, ...reads.map(read => read.ms))),
          total: Math.round(reads.reduce((sum, read) => sum + read.ms, 0)),
        };
      }
      result[kind] = {
        ms: Math.round(end - begin), first: average(gaps.slice(0, 10)), last: average(gaps.slice(-10)),
        stopped: trash.answer.kind !== (kind === "move" ? "trashed" : "restored")
          || left !== (kind === "move" ? size - count : size),
        answer: trash.answer, moving, viewed,
      };
      if (result[kind].stopped) break;
      await sleep(200);
      await until("a quiet folder", () => trash.canUndo || kind === "undo");
    }
    result.again = [...tries.values()].reduce((sum, times) => sum + times - 1, 0);
    result.most = Math.max(...tries.values());
    return result;
  } finally {
    clearInterval(writing);
    root.unmount();
    other?.unmount();
    unsubscribe();
    view.finish("ended");
    db.raw.close();
    cache.close();
    await rm(volume, { recursive: true, force: true });
  }
}

const repeats = Number(process.argv[2] ?? 5);
let stops = 0;
const isComparison = process.argv[3] === "view";
try {
  for (let repeat = 1; isComparison && repeat <= repeats; repeat++) {
    for (const isViewed of [false, true]) {
      const { move, undo } = await run(500, 500, undefined, isViewed);
      for (const [kind, value] of [["move", move], ["undo", undo]]) {
        if (!value) continue;
        if (value.stopped) stops++;
        const { viewed } = value;
        console.log(`BENCH 500 ${kind} run ${repeat}, Trash ${isViewed ? "shown" : "not shown"}: ${value.ms} ms, cpu ${value.moving} ms, stopped ${value.stopped}`
          + (viewed ? `, list right ${viewed.caughtUp} ms after, reads ${viewed.reads} (${viewed.total} ms, slowest ${viewed.slowest}),`
            + ` then reads ${viewed.late} and cpu ${viewed.idle} ms in 2 s, could not open ${viewed.failures} times` : ""));
      }
    }
  }
  const cases = isComparison ? [] : [[100, 100], [500, 500], [2000, 50], [500, 100, 100], [500, 100, 5]];
  for (const [size, count, writeEvery] of cases) {
    for (let repeat = 1; repeat <= repeats; repeat++) {
      const { move, undo, again, most } = await run(size, count, writeEvery);
      for (const [kind, value] of [["move", move], ["undo", undo]]) {
        if (!value) continue;
        if (value.stopped) stops++;
        console.log(`BENCH ${count}/${size}${writeEvery ? ` writer ${writeEvery} ms` : ""} run ${repeat} ${kind}: ${value.ms} ms, per item first ${value.first} ms`
          + ` last ${value.last} ms, again ${kind === "move" ? `${again} (most tries ${most})` : 0}, stopped ${value.stopped}`
          + (value.stopped ? " " + JSON.stringify(value.answer) : ""));
      }
    }
  }
} finally {
  await rm(dir, { recursive: true, force: true });
}
console.log(`BENCH stops ${stops}`);
