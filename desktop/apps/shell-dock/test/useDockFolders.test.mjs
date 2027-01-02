// The dock's folders and their service, as the controller has them (useDockFolders.ts, T2417): when there is a
// service, and which list it tells. The store, the system and the service itself are stand-ins.
import assert from "node:assert/strict";
import { createRequire, registerHooks } from "node:module";
import test from "node:test";
import { setTimeout as sleep } from "node:timers/promises";
import { pathToFileURL } from "node:url";

globalThis.IS_REACT_ACT_ENVIRONMENT = true;
process.env.XDG_RUNTIME_DIR = "/none";

const STAND_INS = {
  "@rouge-kit/react": "export const controller = hook => hook; export const log = () => {};",
  "@rouge-kit/react/platform": "export const addonPath = () => '/none';",
  "@rouge-kit/system": "export const FILES_FOLDER = 'files'; export const folders = { standard: {} }; export const useSystemValue = () => globalThis.dock.standard;",
  "@rouge-kit/shell-db": "export const rowsAtStart = () => []; export const giveTables = () => Promise.resolve(globalThis.dock.store);",
  // A query shows what the store has at the next drawing.
  "@rouge-kit/live-query": "export const useLiveQuery = (sql, values, [table]) => globalThis.dock.rows(table);",
  "@rouge-kit/fs": "export const openRegularFile = undefined, identifyEntries = undefined;",
  "@rouge-kit/pictures": "export const readPicture = undefined;",
  "@rouge-kit/shell-feed": "export const leaveDock = undefined, sayStarting = undefined;",
  "@rouge-kit/apps": "export const appsForFile = undefined, openFile = undefined, openFileWith = undefined, showInFiles = undefined;",
  "./foldersService.ts": "export const DOCK_INTERFACE = 'com.rougeos.Dock'; export const serveFolders = given => globalThis.dock.serve(given);",
  "./folderItems.ts": "export const MOST_ITEMS = 60; export const followFolder = (path, onReading) => { queueMicrotask(() => onReading({ kind: 'read', count: 0, items: [] })); return { end: () => {} }; };",
};
// React is a dependency of the components, not of this folder.
const components = createRequire(new URL("../../../../kit/packages/components/package.json", import.meta.url));
const react = pathToFileURL(components.resolve("react")).href;
registerHooks({
  resolve: (name, context, next) => {
    if (name in STAND_INS && context.parentURL?.includes("/shell-dock/src/")) {
      return { url: `data:text/javascript,${encodeURIComponent(STAND_INS[name])}`, shortCircuit: true };
    }
    return name === "react" ? { url: react, shortCircuit: true } : next(name, context);
  },
});
const React = components("react"), { act, create: render } = components("react-test-renderer");

/** The desktop's store with its tables empty; `services` are those that were started, each with `isOver`. */
const tables = { dockApps: new Map(), dockFolders: new Map(), dockSettings: new Map() };
const services = [];
globalThis.dock = {
  standard: { kind: "unknown" },
  rows: table => React.useMemo(() => [...tables[table].values()], [tables[table].size]),
  store: {
    all: table => [...tables[table].values()],
    get: (table, id) => tables[table].get(id),
    put: (table, row) => void tables[table].set(row.id, row),
    remove: (table, id) => void tables[table].delete(id),
    together: change => change(),
  },
  serve: given => {
    const service = { ...given, told: 0, isOver: false };
    services.push(service);
    if (service.isBroken = globalThis.dock.isBroken) throw new Error("no thread");
    return { tell: () => (service.told += 1), end: () => (service.isOver = true) };
  },
};
const STANDARD = { kind: "value", value: { documents: "Documents", downloads: "Downloads", projects: undefined } };
const named = list => list.map(folder => folder.word ?? Buffer.from(folder.path).toString());

test("there is a service only while it is known where the standard folders are, and it tells what the store has", async () => {
  const { useDockFolders } = await import("../src/useDockFolders.ts");
  const Dock = ({ isFull = false }) => void useDockFolders(isFull) ?? null;
  const element = React.createElement(Dock);
  let drawn;
  const draw = async standard => {
    globalThis.dock.standard = standard;
    await act(async () => (drawn ? drawn.update(React.createElement(Dock)) : (drawn = render(element))));
  };
  await draw({ kind: "unknown" });
  assert.equal(services.length, 0);
  // Its source ended without a value: a path cannot be told from a standard folder's.
  await draw({ kind: "noService" });
  await act(() => sleep(1100));
  assert.equal(services.length, 0, "however long that lasts");

  await draw(STANDARD);
  assert.equal(services.length, 1);
  const [service] = services;
  assert.deepEqual(named(service.folders()), ["downloads"]);
  // Before anything is drawn again.
  assert.equal(await service.onKeep(Buffer.from("Projects/House"), true), "kept");
  assert.deepEqual(named(service.folders()), ["downloads", "Projects/House"]);
  assert.equal(await service.onKeep(Buffer.from("Downloads"), false), "letGo");
  assert.deepEqual(named(service.folders()), ["Projects/House"]);
  const { told } = service;
  await draw(STANDARD);
  assert.equal(service.told, told + 1, "it is told that there may be others now");

  // The settings (T3183): from the store, and whether the dock is full from the dock.
  assert.deepEqual(service.settings(), { size: 48, isHiding: false, isFull: false });
  await act(() => service.onSet({ size: 60, isHiding: true }));
  assert.deepEqual(service.settings(), { size: 60, isHiding: true, isFull: false });
  assert.deepEqual([...tables.dockSettings.values()].filter(({ id }) => id === "size" || id === "isHiding"), [{ id: "size", value: "60" }, { id: "isHiding", value: "yes" }]);
  const before = service.told;
  await act(async () => drawn.update(React.createElement(Dock, { isFull: true })));
  assert.equal(service.settings().isFull, true);
  assert.equal(service.told, before + 1);

  await draw({ kind: "noService" });
  assert.equal(service.isOver, true);
  assert.equal(await service.onKeep(Buffer.from("Documents"), true), undefined, "a call that was on its way");
  assert.deepEqual(named(service.folders()), ["Projects/House"]);
  await draw(STANDARD);
  assert.equal(services.length, 2);
  await act(async () => drawn.unmount());
  assert.equal(services[1].isOver, true);

  // One that cannot start is tried again.
  globalThis.dock.isBroken = true;
  drawn = undefined;
  await draw(STANDARD);
  globalThis.dock.isBroken = false;
  await act(() => sleep(5200));
  assert.deepEqual(services.slice(2).map(({ isBroken }) => isBroken), [true, false]);
  await act(async () => drawn.unmount());
});
