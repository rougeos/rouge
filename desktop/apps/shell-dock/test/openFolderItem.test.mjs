// Open Folder asks for a new window, so that what the person has open stays as it is (T2760).
import assert from "node:assert/strict";
import { registerHooks } from "node:module";
import test from "node:test";

const STAND_INS = {
  "@rouge-kit/react": "export const log = () => {};",
  "@rouge-kit/fs": "export const identifyEntries = undefined;",
  "@rouge-kit/apps": `
    export const appsForFile = async () => globalThis.apps;
    export const openFile = async (path, options) => (globalThis.asked.push([String(path), undefined, options]), { kind: "delivered" });
    export const openFileWith = async (path, id, options) => (globalThis.asked.push([String(path), id, options]), { kind: "delivered" });
    export const showInFiles = undefined;`,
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
