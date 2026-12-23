// Run from kit/ with a matching Linux addon and workspace dependencies:
//   node ../apps/files/test/quickLook.bench.mjs
// One selected file in a prepared listing. No window, scrolling or decoding.
// Only the visible keys change at a simulated edge. The real picture request
// ends the measurement, before our reader returns generated picture objects.
import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { registerHooks } from "node:module";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { transformSync } from "esbuild";
import { act, createElement as h, useLayoutEffect, useMemo } from "react";
import { create } from "react-test-renderer";

// The React entry uses TSX and parameter properties. Load in memory.
registerHooks({
  load(url, context, next) {
    if (!url.endsWith(".ts") && !url.endsWith(".tsx")) return next(url, context);
    const { code } = transformSync(readFileSync(new URL(url), "utf8"), {
      loader: url.endsWith(".tsx") ? "tsx" : "ts", jsx: "automatic", jsxImportSource: "@rouge-kit/react", format: "esm",
    });
    return { format: "module", source: code, shortCircuit: true };
  },
});
const { identifyEntries } = await import("@rouge-kit/fs");
const { usePictureReadBy } = await import("../../../kit/packages/components/src/useQuickLookPicture.ts");
const { previewMime } = await import("../src/fileKinds.ts");
const { FolderCache } = await import("../src/folderCache.ts");
const { folderRows } = await import("../src/folderRows.ts");
const { openFilesDb } = await import("../src/openFilesDb.ts");
const { FolderCacheContext, useFolder } = await import("../src/useFolder.ts");
const { useNavigation } = await import("../src/useNavigation.ts");
const { useQuickLookItem } = await import("../src/useQuickLookItem.ts");
const { FilesWindowContext, useWindowState } = await import("../src/useWindowState.ts");
const { FilesWindows, visibleSelection } = await import("../src/windowState.ts");

globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const now = () => performance.now();
const visible = 20;
const size = { width: 16, height: 16 };

async function settle(ready) {
  const end = now() + 5000;
  while (!ready()) {
    assert.ok(now() < end, "UNJUDGED: a file, thumbnail or selection proof did not settle");
    await delay(1);
  }
}

function report(label, samples) {
  const times = (field, quantiles = [0.5, 0.95]) => {
    const sorted = samples.map(row => row[field]).sort((a, b) => a - b);
    return quantiles.map(p => sorted[Math.ceil(sorted.length * p) - 1].toFixed(field === "lookup" ? 6 : 3)).join("/");
  };
  console.log(label, samples.length, times("total", [0.5, 0.95, 0.99, 1]),
    ...["update", "write", "lookup", "dispatch", "open", "stat", "edge"].map(field => times(field)),
    samples[0].proof ? times("proof") : "-", samples.filter(row => row.total > 100).length);
}

async function measure(home, count, proof) {
  const db = await openFilesDb(home);
  const cache = new FolderCache(join(home, "user"));
  const stop = cache.subscribe("", () => {});
  const browser = new FilesWindows(db).open(undefined,
    proof ? (state, signal) => cache.observeSelection(state, signal, identifyEntries) : undefined);
  let tree, current, select, show, pendingKeys;
  let active = 0;
  let thumbnails = 0;
  // Measure the normal write transaction including live query notifications.
  // The second transaction saves the proof concurrently with the picture.
  const transaction = db.transaction.bind(db);
  db.transaction = (...args) => {
    const start = now();
    const result = transaction(...args);
    if (current) {
      if (current.write === undefined) current.write = now() - start;
      else current.proof = now() - current.start;
    }
    return result;
  };
  const acquire = cache.openForQuickLook.bind(cache);
  cache.openForQuickLook = async (path, entry, signal) => {
    const step = current;
    step.opening = now();
    assert.equal(entry.name, step.name);
    const file = await acquire(path, entry, signal);
    step.ready = now();
    return {
      get fd() { return file.fd; },
      async close() {
        await file.close();
        step.closed = true;
      },
    };
  };
  const thumbnail = cache.readThumbnail.bind(cache);
  cache.readThumbnail = async (...args) => {
    active++;
    try { return await thumbnail(...args); } finally { active--; }
  };
  const read = async request => {
    const end = now();
    if (request.isBackground) thumbnails++;
    else {
      assert.equal(current.request, undefined);
      current.request = end;
    }
    return { kind: "picture", image: { ...request.size, release() {} },
      original: { width: 640, height: 400, unit: "pixels" }, format: "jpeg", page: 1, pages: 1 };
  };

  function Panel({ item }) {
    const { failure } = usePictureReadBy(item, read);
    assert.equal(failure, undefined);
    return null;
  }

  function Browser() {
    const view = useWindowState();
    const { state, update } = view;
    const { search } = useNavigation(view);
    const { snapshot } = useFolder(state.path);
    const { byName } = useMemo(() => folderRows(snapshot, state.direction, search), [snapshot, state.direction, search]);
    const selected = visibleSelection(state, byName);
    const kind = selected.length ? previewMime(selected[0]) : "";
    const { item, onRowsInView } = useQuickLookItem(cache, { snapshot, size, read }, state, byName, kind, true);
    show = onRowsInView;
    select = names => {
      update({ selected: names });
      if (!current) return;
      current.updated = now();
      const entry = byName.get(names[0]);
      current.lookup = now() - current.updated;
      assert.equal(entry.kind, "file");
    };
    useLayoutEffect(() => {
      if (!pendingKeys) return;
      const start = now();
      onRowsInView(pendingKeys);
      current.edge = now() - start;
      pendingKeys = undefined;
    });
    return item ? h(Panel, { key: item.id, item }) : null;
  }

  async function step(name, keys) {
    const before = thumbnails;
    pendingKeys = keys;
    const row = { name, edge: 0 };
    current = row;
    await act(() => {
      row.start = now();
      select([name]);
    });
    // These waits separate samples. The timestamps come from the callbacks.
    await act(() => settle(() => row.closed && !active && (!proof || row.proof)));
    current = undefined;
    assert.equal(thumbnails - before, keys ? 1 : 0);
    assert.ok(row.request >= row.ready && row.write !== undefined);
    const saved = db.get("SELECT selected, selection_proof FROM open_windows");
    assert.deepEqual(JSON.parse(saved.selected), [name]);
    if (proof) assert.deepEqual(JSON.parse(saved.selection_proof).names, [name]);
    else assert.equal(saved.selection_proof, null);
    return { total: row.request - row.start, update: row.updated - row.start, write: row.write, lookup: row.lookup,
      dispatch: row.opening - row.start, open: row.ready - row.opening, stat: row.request - row.ready,
      edge: row.edge, proof: row.proof };
  }

  try {
    await cache.prepareForOpen("");
    const keys = folderRows(cache.get(""), "ascending", "").rows.map(row => row.name);
    assert.equal(keys.length, count);
    await act(() => {
      tree = create(h(FilesWindowContext.Provider, { value: browser },
        h(FolderCacheContext.Provider, { value: cache }, h(Browser))));
    });
    async function display(first) {
      await act(() => show(keys.slice(first, first + visible)));
      await act(() => settle(() => !active));
    }
    // Same final 20 rows in both cases. Prime the previous range and let
    // its thumbnails settle. Alternate order and omit the warm-up pass.
    const first = count - visible;
    if (count === 1) await display(0);
    const cases = count === 1 ? ["reselect"] : ["steady", "edge"];
    for (let pass = 0; pass <= 3; pass++) {
      for (const mode of cases) {
        const samples = [];
        for (let repeat = 0; repeat < 3; repeat++) {
          if (count > 1) {
            await display(first - visible);
            await step(keys[first - 1]);
            if (mode === "steady") await display(first);
          }
          for (let i = 0; i < visible; i++) {
            if (count === 1) await act(() => select([]));
            const index = count === 1 ? 0 : first + i;
            const range = mode === "edge" ? keys.slice(index - visible + 1, index + 1) : undefined;
            samples.push(await step(keys[index], range));
          }
        }
        if (pass) report(`${count} ${proof ? "on" : "off"} ${mode} ${pass}`, samples);
      }
      cases.reverse();
    }
  } finally {
    await act(() => tree?.unmount());
    stop();
    browser.finish("closed");
    cache.close();
    db.raw.close();
  }
}

const build = new URL("../../../build/", import.meta.url);
mkdirSync(build, { recursive: true });
const root = mkdtempSync(new URL("files-quick-look-", build));
try {
  console.log("Headless single selections, 20 visible keys. Edge shifts by one, no scroll or decode.");
  console.log("ms p50/p95. Total includes p99/max. Update includes SQLite write. Dispatch starts at selection.");
  console.log("entries proof mode pass samples total update write lookup dispatch open stat edge proofDone over100ms");
  for (const count of [1, 100, 12000]) {
    const home = join(root, String(count));
    const user = join(home, "user");
    mkdirSync(user, { recursive: true });
    for (let i = 0; i < count; i++) writeFileSync(join(user, `photo-${i}.jpg`), "generated");
    for (const proof of [false, true]) await measure(home, count, proof);
  }
} finally {
  rmSync(root, { recursive: true, force: true });
}
