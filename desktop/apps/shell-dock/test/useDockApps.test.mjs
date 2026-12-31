// What the dock says of a start of an app from its icon (useDockApps.ts, T2848): that nothing comes, where
// the app is not started or ends before its window, and nothing where it is started. The system, the feed
// and the app states are stand-ins.
import assert from "node:assert/strict";
import { createRequire, registerHooks } from "node:module";
import test from "node:test";
import { pathToFileURL } from "node:url";

globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const APP = "org.example.Mail";

const STAND_INS = {
  "@rouge-kit/react": "export const controller = hook => hook; export const log = () => {};",
  "@rouge-kit/apps": "export const startApp = async () => { const kind = globalThis.dock.answer; if (kind === 'error') throw new Error('no module'); return { kind }; };",
  "@rouge-kit/shell-app-states": "export const useAppStates = () => ({ states: [], ask: () => {} });",
  "@rouge-kit/shell-app-states/names": "export const useInstalledNames = () => globalThis.dock.installed;",
  "@rouge-kit/shell-feed": "export const leaveDock = () => {}, openLauncher = () => {}, quitApps = () => {}, showDock = () => {}; export const sayStarting = () => { globalThis.dock.said.push('starts'); return () => void globalThis.dock.said.push('unopened'); };",
  "@rouge-kit/shell-launcher/starts": "export const noteStart = () => {};",
  "@rouge-kit/system": "export const apps = { names: {} };",
  "./dockRow.ts": "export const canMove = () => false, hasEnded = () => false, minimizedWindows = () => []; export const dockRow = () => [{ id: '" + APP + "', condition: globalThis.dock.condition, windows: [], ...globalThis.dock.row }];",
  "./useDockSettings.ts": "export const useDockSettings = () => ({ isRead: true, kept: [], onKeep: () => {} });",
  "./useDockWindows.ts": "const none = []; export const useDockWindows = () => ({ windows: none, onBring: window => void globalThis.dock.said.push('brings ' + window) });",
};
// React is a dependency of the components, not of this folder.
const components = createRequire(new URL("../../../../kit/packages/components/package.json", import.meta.url));
const react = pathToFileURL(components.resolve("react")).href;
registerHooks({
  resolve: (name, context, next) => {
    // What a press does is the shared one, as it is (pressApp), over the same stand-ins.
    if (name in STAND_INS && (context.parentURL?.includes("/shell-dock/src/") || context.parentURL?.endsWith("/shell-app-states/src/pressApp.ts"))) {
      return { url: `data:text/javascript,${encodeURIComponent(STAND_INS[name])}`, shortCircuit: true };
    }
    return name === "react" ? { url: react, shortCircuit: true } : next(name, context);
  },
});
const React = components("react"), { act, create: render } = components("react-test-renderer");

test("an app that does not start, or ends before its window, is said; one that starts is not", async () => {
  const { useDockApps } = await import("../src/useDockApps.ts");
  globalThis.dock = { installed: { kind: "value", value: { isWhole: true } }, condition: "closed", said: [] };
  let dock;
  const Dock = () => {
    dock = useDockApps(false);
    return null;
  };
  let drawn;
  await act(async () => (drawn = render(React.createElement(Dock))));
  /** The names are another object, so that the row is made again. */
  const becomes = async condition => {
    Object.assign(globalThis.dock, { condition, installed: { kind: "value", value: { isWhole: true } } });
    await act(async () => drawn.update(React.createElement(Dock)));
  };
  const press = async answer => {
    Object.assign(globalThis.dock, { answer, said: [] });
    await act(async () => dock.onPress(dock.apps[0]));
    return globalThis.dock.said;
  };

  for (const [answer, said] of [["started", ["starts"]], ["activated", ["starts"]], ["noAnswer", ["starts"]], ["startFailed", ["starts", "unopened"]], ["refused", ["starts", "unopened"]], ["error", ["starts", "unopened"]]]) {
    assert.deepEqual(await press(answer), said, answer);
  }

  await press("started");
  await becomes("starting");
  await becomes("running");
  assert.deepEqual(globalThis.dock.said, ["starts"]);
  await becomes("closed");
  await press("started");
  await becomes("starting");
  await becomes("unopened");
  assert.deepEqual(globalThis.dock.said, ["starts", "unopened"]);
  // Its mark stays as it is pressed again, until the compositor tells of the new start.
  await press("started");
  assert.deepEqual(globalThis.dock.said, ["starts"]);
  await act(async () => drawn.unmount());
});

test("a press on the app in front asks for its window and starts nothing", async () => {
  const { useDockApps } = await import("../src/useDockApps.ts");
  const row = windows => ({ state: { condition: "open", windows: windows.length }, isInFront: true, windows });
  globalThis.dock = { installed: { kind: "value", value: { isWhole: true } }, condition: "running", said: [] };
  let dock;
  const Dock = () => {
    dock = useDockApps(false);
    return null;
  };
  const press = async windows => {
    Object.assign(globalThis.dock, { row: row(windows), said: [], installed: { kind: "value", value: { isWhole: true } } });
    let drawn;
    await act(async () => (drawn = render(React.createElement(Dock))));
    await act(async () => dock.onPress(dock.apps[0]));
    await act(async () => drawn.unmount());
    return globalThis.dock.said;
  };

  assert.deepEqual(await press([{ window: 7, isMinimized: false }]), ["brings 7"]);
  assert.deepEqual(await press([]), []);
});
