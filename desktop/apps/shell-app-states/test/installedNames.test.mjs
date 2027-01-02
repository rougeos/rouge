// An app that is removed while it is open keeps its icon and its name until its last window closes (T2850):
// what is kept, and that the dock, the switcher and the menu bar show it. The system and the compositor's
// feed are stand-ins.
import assert from "node:assert/strict";
import { createRequire, registerHooks } from "node:module";
import test from "node:test";
import { pathToFileURL } from "node:url";

globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const STAND_INS = {
  "@rouge-kit/react": "export const controller = hook => hook; export const log = () => {}; export const surfacesHanded = async () => ({ isHanded: false }); export const useDisplayScale = () => 1, decodedImage = () => undefined;",
  "@rouge-kit/intl": "export const t = strings => strings.join(''); t.string = t; export const useLocale = () => ({ language: 'en', direction: 'ltr' });",
  "@rouge-kit/components": "export const readAppIconsAhead = (reader, icons) => { globalThis.desktop.ahead = icons; return () => {}; };",
  "@rouge-kit/shell-feed": "export const watchApps = listener => { globalThis.desktop.tellApps = listener; return { now: globalThis.desktop.told, stop: () => {} }; }; export const watchSwitcher = () => ({ now: globalThis.desktop.switching, stop: () => {} }); export const watchGameMode = () => ({ now: globalThis.desktop.game, stop: () => {} }), sayOfGameMode = () => {}; export const chooseSwitched = () => {}, saySwitcherDrawn = () => {};",
  "@rouge-kit/system": "export const apps = { names: {} }, statusIcons = { items: {} }; export const current = () => globalThis.desktop.read; export const watch = (source, onChange) => { globalThis.desktop.watchers.add(onChange); return () => globalThis.desktop.watchers.delete(onChange); }; export const useSystemValue = source => (source === statusIcons.items ? globalThis.desktop.statuses : globalThis.desktop.read);",
  "@rouge-kit/shell-app-states": "export const useAppStates = () => ({ states: globalThis.desktop.states, focused: undefined, ask: () => {}, end: async () => true });",
};
// React is a dependency of the components, not of this folder.
const components = createRequire(new URL("../../../../kit/packages/components/package.json", import.meta.url));
const react = pathToFileURL(components.resolve("react")).href;
registerHooks({
  resolve: (name, context, next) => {
    if (name === "@rouge-kit/shell-app-states/names") {
      return { url: new URL("../src/useInstalledNames.ts", import.meta.url).href, shortCircuit: true };
    }
    // The status icons' pictures, which none here has.
    if (name === "./pictureOnBlack.ts") {
      return { url: "data:text/javascript,export const pictureOnBlack = picture => picture;", shortCircuit: true };
    }
    if (name in STAND_INS && context.parentURL?.includes("/desktop/apps/shell-")) {
      return { url: `data:text/javascript,${encodeURIComponent(STAND_INS[name])}`, shortCircuit: true };
    }
    return name === "react" ? { url: react, shortCircuit: true } : next(name, context);
  },
});
const React = components("react"), { act, create: render } = components("react-test-renderer");

const ICON = { folder: "/exports/a", file: "editor.svg", stamp: "1" };
const names = (...rows) => ({
  kind: "value",
  value: {
    apps: new Map(rows.filter(row => row.isInstalled !== false).map(({ id }) => [id, { isSystem: false, isUnlisted: false, staysWithoutWindow: false }])),
    names: new Map(rows.map(({ id, name }) => [id, name])),
    icons: new Map(rows.flatMap(({ id, icon }) => (icon ? [[id, icon]] : []))),
    isWhole: true,
  },
});
const EDITOR = { id: "org.example.Editor", name: "Text Editor", icon: ICON };
const windows = (count, more) => ({ apps: [{ id: EDITOR.id, windows: count, answers: true, ...more }], programs: [], focus: undefined });

test("what is kept of an app that is removed, and until when", async () => {
  const { keepOpenNames } = await import("../src/installedNames.ts");
  const before = names(EDITOR).value, gone = names().value;
  assert.equal(keepOpenNames(before, gone, []), gone, "with no window nothing is kept");
  assert.equal(keepOpenNames(undefined, gone, [EDITOR.id]), gone, "removed before the desktop started");
  assert.equal(keepOpenNames(before, before, [EDITOR.id]), before, "nothing is missing");
  const kept = keepOpenNames(before, gone, [EDITOR.id]);
  assert.deepEqual([kept.names.get(EDITOR.id), kept.icons.get(EDITOR.id), kept.apps.has(EDITOR.id)], ["Text Editor", ICON, true]);
  // A declaration of the image still names it, without an icon.
  const declared = keepOpenNames(before, names({ ...EDITOR, name: "Editor", icon: undefined, isInstalled: false }).value, [EDITOR.id]);
  assert.deepEqual([declared.names.get(EDITOR.id), declared.icons.get(EDITOR.id), declared.apps.has(EDITOR.id)], ["Text Editor", ICON, true]);
  const anew = { ...ICON, stamp: "2" };
  assert.equal(keepOpenNames(kept, names({ ...EDITOR, icon: anew }).value, [EDITOR.id]).icons.get(EDITOR.id), anew, "installed again");
});

test("the dock, the switcher and the menu bar show a removed app as it was until its last window closes", async () => {
  globalThis.desktop = {
    read: names(EDITOR), told: windows(2), states: [], watchers: new Set(),
    game: { id: EDITOR.id, isOn: true, isStopped: false },
    statuses: { kind: "value", value: { icons: [{ id: 1, appId: EDITOR.id, title: "", state: "active" }] } },
    switching: { number: 1, selected: 0, apps: [{ id: EDITOR.id, isStuck: false, isAsking: false }] },
  };
  const { useInstalledNames } = await import("../src/useInstalledNames.ts");
  const { useSwitcher } = await import("../../shell-switcher/src/useSwitcher.ts");
  const { useIconsAhead } = await import("../../shell-switcher/src/useIconsAhead.ts");
  const { useAppName } = await import("../../shell-menubar/src/useAppName.ts");
  const { useStuckApps } = await import("../../shell-menubar/src/useStuckApps.ts");
  const { useGameMode } = await import("../../shell-menubar/src/useGameMode.ts");
  const { useAppStatusIcons } = await import("../../shell-menubar/src/useAppStatusIcons.ts");
  let shown;
  const Desktop = () => {
    globalThis.desktop.states = [{ key: "a", appId: EDITOR.id, condition: "notAnswering" }];
    useIconsAhead();
    shown = { installed: useInstalledNames(), switched: useSwitcher().choice?.items[0], name: useAppName(EDITOR.id).name, stuck: useStuckApps().apps[0], game: useGameMode().game, status: useAppStatusIcons().icons[0] };
    return null;
  };
  let drawn;
  await act(async () => (drawn = render(React.createElement(Desktop))));
  const told = async change => act(async () => change(globalThis.desktop));
  const source = async read => told(desktop => {
    desktop.read = read;
    desktop.watchers.forEach(onChange => onChange());
  });
  const feed = async value => told(desktop => desktop.tellApps((desktop.told = value)));
  const seen = () => [
    shown.name,
    ...[shown.switched, shown.stuck, shown.game].flatMap(({ name, icon }) => [name, icon]),
    shown.status.name, shown.status.appIcon,
  ];
  const AS_IT_WAS = ["Text Editor", ...Array(4).fill(["Text Editor", ICON]).flat()];

  assert.deepEqual(seen(), AS_IT_WAS);
  await source(names());
  assert.deepEqual(seen(), AS_IT_WAS, "removed while open");
  // The switcher reads the icons before it shows them, a moment after each change of the apps.
  await act(() => new Promise(done => setTimeout(done, 2100)));
  assert.deepEqual(globalThis.desktop.ahead, [ICON]);
  // The source is read anew, the image's apps first.
  await source({ kind: "unknown" });
  await source(names());
  await feed(windows(1));
  assert.deepEqual(seen(), AS_IT_WAS, "one window is left");
  const before = shown.installed;
  await feed(windows(1, { answers: false }));
  assert.equal(shown.installed, before, "the same apps with a window: the same value");

  const anew = { ...ICON, stamp: "2" };
  await source(names({ ...EDITOR, icon: anew }));
  assert.deepEqual([shown.switched.icon, shown.stuck.icon], [anew, anew], "installed again while open");
  await source(names());
  assert.equal(shown.switched.icon, anew);

  await feed(windows(0));
  assert.deepEqual([shown.installed.value.apps.has(EDITOR.id), shown.switched.icon, shown.stuck.icon, shown.switched.name], [false, undefined, undefined, EDITOR.id], "its last window has closed");
  await feed(windows(1));
  assert.equal(shown.switched.icon, undefined, "what was let go does not come back");
  await act(async () => drawn.unmount());
});

test("an entry of a package keeps the package's row too", async () => {
  const { watchInstalledNames, currentInstalledNames } = await import("../src/installedNames.ts");
  const calc = { id: "org.example.Office.calc", name: "Calc" }, office = { id: "org.example.Office", name: "Office" };
  const stop = watchInstalledNames(() => {});
  const source = value => {
    globalThis.desktop.read = value;
    globalThis.desktop.watchers.forEach(onChange => onChange());
  };
  source(names(calc, office));
  globalThis.desktop.tellApps({ apps: [{ id: calc.id, windows: 1, of: office.id }], programs: [], focus: undefined });
  source(names());
  assert.deepEqual([...currentInstalledNames().value.names.values()].sort(), ["Calc", "Office"]);
  stop();
});
