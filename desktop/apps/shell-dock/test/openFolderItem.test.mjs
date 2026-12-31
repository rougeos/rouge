// Open Folder asks for a new window, so that what the person has open stays as it is (T2760), and where
// nothing opens the dock says so (T2848).
import assert from "node:assert/strict";
import { registerHooks } from "node:module";
import test from "node:test";

const STAND_INS = {
  "@rouge-kit/react": "export const log = () => {};",
  "@rouge-kit/fs": "export const identifyEntries = undefined;",
  "@rouge-kit/shell-feed": "export const sayStarting = () => { globalThis.said?.push('starts'); return () => void globalThis.said?.push('unopened'); };",
  "@rouge-kit/apps": `
    export const appsForFile = async () => globalThis.apps;
    export const openFile = async (path, options) => (globalThis.asked.push([String(path), undefined, options]), answer());
    export const openFileWith = async (path, id, options) => (globalThis.asked.push([String(path), id, options]), answer());
    export const showInFiles = undefined;
    const answer = () => {
      const kind = globalThis.results?.shift() ?? "delivered";
      if (kind === "error") throw new Error("no module");
      return { kind };
    };`,
};
registerHooks({
  resolve: (name, context, next) =>
    name in STAND_INS && context.parentURL?.includes("/shell-dock/src/") ? { url: `data:text/javascript,${encodeURIComponent(STAND_INS[name])}`, shortCircuit: true } : next(name, context),
});

test("a folder opens in a new window, whichever app is its default; a file opens as ever", async () => {
  const { openItem, openPlace } = await import("../src/openFolderItem.ts");
  const place = { fromHome: "Downloads", path: Buffer.from("/h/Downloads") };
  globalThis.asked = [];
  globalThis.apps = { kind: "apps", defaultId: "com.rougeos.Files" };
  await openPlace(place);
  globalThis.apps = { kind: "noApp" };
  await openPlace(place);
  globalThis.apps = { kind: "apps", defaultId: "org.example.View" };
  await openItem(place, "a.png");
  assert.deepEqual(globalThis.asked, [
    ["/h/Downloads", "com.rougeos.Files", { isInNewWindow: true }],
    ["/h/Downloads", undefined, { isInNewWindow: true }],
    ["/h/Downloads/a.png", "org.example.View", undefined],
  ]);
});

test("that nothing comes is told where nothing opens, and not where something does", async () => {
  const { openItem, openPlace } = await import("../src/openFolderItem.ts");
  const place = { fromHome: "Downloads", path: Buffer.from("/h/Downloads") };
  globalThis.apps = { kind: "apps", defaultId: "com.rougeos.Files" };
  const told = async (open, ...results) => {
    [globalThis.asked, globalThis.said, globalThis.results] = [[], [], results];
    await open().catch(() => globalThis.said.push("rejected"));
    return globalThis.said;
  };
  const folder = () => openPlace(place), file = () => openItem(place, "a.png");
  assert.deepEqual(await told(folder, "delivered"), ["starts"]);
  assert.deepEqual(await told(folder, "noAnswer"), ["starts"], "it may still open");
  assert.deepEqual(await told(folder, "fileUnreadable"), ["starts", "unopened"]);
  assert.deepEqual(await told(folder, "fileMissing"), ["starts", "unopened"]);
  assert.deepEqual(await told(folder, "error"), ["starts", "unopened", "rejected"]);
  assert.deepEqual(await told(file, "delivered"), ["starts"]);
  assert.deepEqual(await told(file, "startFailed"), ["starts", "unopened"]);
  // One that no app opens by itself is shown in Files; where it cannot be, its folder is opened, and that says it.
  assert.deepEqual(await told(file, "noApp", "delivered"), ["starts"]);
  assert.deepEqual(await told(file, "noApp", "fileUnreadable"), ["starts", "unopened"]);
});
