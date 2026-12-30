// The question for a network's password (src/wifiPassword.tsx, T1897): when its "Show Password" switch
// draws the letters. The components and the word of the lock are stand-ins.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import * as React from "react";
import { act, create as render } from "react-test-renderer";

globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const app = fileURLToPath(new URL("..", import.meta.url));
const kit = join(app, "..", "..", "..", "kit");
// Inside the components' package (gitignored by node_modules), so `react` resolves.
mkdirSync(join(kit, "packages/components/node_modules"), { recursive: true });
const dir = mkdtempSync(join(kit, "packages/components/node_modules", ".test-"));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));

const STAND_INS = {
  "@rouge-kit/components": `
    import { createElement } from "react";
    const stand = (name) => (props) => createElement(name, props, props.children);
    export const Button = stand("a-button");
    export const PasswordInput = stand("a-password");
    export const Popover = stand("a-popover");
    export const Switch = stand("a-switch");
    export const Text = stand("a-text");`,
  "@rouge-kit/intl": `
    export const t = (parts) => parts.join("");
    t.string = t;
    export const Tr = (props) => props.children;`,
  "@rouge-kit/shell-feed": `export const watchLocked = (listener) => globalThis.lock.watch(listener);`,
  "@rouge-kit/style": `
    const tiwi = () => () => (props) => props.children;
    tiwi.view = tiwi();
    export { tiwi };`,
};
await build({
  entryPoints: [join(app, "src/wifiPassword.tsx")],
  outfile: join(dir, "wifiPassword.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  tsconfigRaw: {},
  external: ["react", "react/*"],
  plugins: [{
    name: "stand-ins",
    setup: (on) => {
      on.onResolve({ filter: /^@rouge-kit\// }, (it) => ({ path: it.path, namespace: "stand-in" }));
      on.onLoad({ filter: /.*/, namespace: "stand-in" }, (it) => ({ contents: STAND_INS[it.path], loader: "js" }));
    },
  }],
  logLevel: "error",
});
const { WifiPassword } = await import(pathToFileURL(join(dir, "wifiPassword.mjs")).href);

/** The question, open over a screen that is not locked. */
async function open(isLocked = false) {
  let hear;
  globalThis.lock = {
    watch: (listener) => {
      hear = listener;
      return { now: isLocked, stop: () => undefined };
    },
  };
  const question = { opening: 1, name: "Studio", password: { isEmpty: false }, isJoining: false, refusal: undefined, join: () => undefined, cancel: () => undefined };
  const element = (more) => React.createElement(WifiPassword, { question: { ...question, ...more }, anchor: "a", testID: "q" });
  let view;
  await act(async () => void (view = render(element())));
  const one = (type) => view.root.findByType(type).props;
  const does = (what) => act(async () => what());
  return {
    isShown: () => one("a-password").isRevealed,
    switch: () => one("a-switch"),
    field: () => one("a-password"),
    join: () => view.root.findAllByType("a-button")[1].props,
    press: (isOn) => does(() => one("a-switch").onChange(isOn)),
    locked: (value) => does(() => hear(value)),
    asks: (more) => does(() => view.update(element(more))),
    does,
  };
}

test("the letters show only after the switch was pressed in this opening", async () => {
  const it = await open();
  assert.deepEqual([it.isShown(), it.switch().isChecked], [false, false]);
  await it.press(true);
  assert.deepEqual([it.isShown(), it.switch().isChecked], [true, true]);
  await it.press(false);
  assert.equal(it.isShown(), false);
  // Another question takes the open one's place: another network, or the same one asked again.
  await it.press(true);
  await it.asks({ opening: 2, name: "Office" });
  assert.deepEqual([it.isShown(), it.switch().isChecked], [false, false]);
});

test("Join and Return bring the dots back, and the switch is off limits while the join runs", async () => {
  for (const by of [(it) => it.join().onPress(), (it) => it.field().onSubmit()]) {
    const it = await open();
    await it.press(true);
    await it.does(() => by(it));
    assert.equal(it.isShown(), false);
    await it.asks({ isJoining: true });
    assert.equal(it.switch().isDisabled, true);
    await it.press(true);
    assert.equal(it.isShown(), false);
    // The join ended, the password was wrong: the switch works again, from dots.
    await it.asks({ refusal: "wrong" });
    assert.equal(it.switch().isDisabled, false);
  }
});

test("a lock and a press of the switch in either order leave dots", async () => {
  const it = await open();
  await it.press(true);
  await it.locked(true);
  assert.deepEqual([it.isShown(), it.switch().isChecked], [false, false]);
  await it.locked(false);
  assert.equal(it.isShown(), false);
  // The press that was on its way as the screen locked.
  await it.locked(true);
  await it.press(true);
  assert.equal(it.isShown(), false);
  await it.locked(false);
  assert.equal(it.isShown(), false);
  // Opened behind the lock.
  const behind = await open(true);
  await behind.press(true);
  assert.equal(behind.isShown(), false);
  // Before the lock was said either way.
  const early = await open(null);
  await early.press(true);
  assert.equal(early.isShown(), false);
});
