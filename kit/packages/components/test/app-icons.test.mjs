// The store of the installed apps' decoded icons (src/app-icons.ts), with a reader of the test's
// own, and <AppIcon> and useAppIcons over it: one decode for each icon and size, two at a time, what is kept and
// what is let go. No file is opened and nothing is decoded: readPicture has its own tests, and its
// helper is on the base's image alone.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h } from "react";
import { act, create } from "react-test-renderer";
import { styleCompilerEsbuild } from "../../style/src/plugins.mjs";

globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const pkg = fileURLToPath(new URL("..", import.meta.url));
mkdirSync(join(pkg, "node_modules"), { recursive: true });
const dir = mkdtempSync(join(pkg, "node_modules", ".test-"));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));
await build({
  stdin: {
    contents: `
      export { AppIcons, appIcons } from "./src/app-icons.ts";
      export { AppIcon } from "./src/appIcon.tsx";
      export { useAppIcon } from "./src/useAppIcon.ts";
      export { useAppIcons } from "./src/useAppIcons.ts";
      export { fake, Fakes } from "@rouge-kit/react";`,
    resolveDir: pkg,
    loader: "ts",
  },
  outfile: join(dir, "app-icons.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  jsxImportSource: "@rouge-kit/react",
  define: { "process.env.NODE_ENV": '"development"' },
  external: ["react", "react/*", "react-test-renderer", "bun:sqlite", "bun:jsc", "node:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins: [styleCompilerEsbuild()],
  logLevel: "error",
});
const { AppIcon, AppIcons, appIcons, fake, Fakes, useAppIcon, useAppIcons } = await import(pathToFileURL(join(dir, "app-icons.mjs")).href);

const iconOf = (name, stamp = "1") => ({ folder: "/icons", file: `${name}.svg`, stamp });
const settled = () => new Promise((resolve) => setImmediate(resolve));

/** A store whose reads the test ends itself: `end(name, …)` with a picture, or with none; `fail(name)`
 *  as one that may do better another time. Each the last read of that name, or of that size too. */
function store(maxUnshown) {
  const reads = [];
  const released = [];
  const icons = new AppIcons((icon, side) => new Promise((resolve, reject) => {
    const name = icon.file.replace(".svg", "");
    reads.push({ name, side, stamp: icon.stamp, resolve, reject });
  }), maxUnshown);
  const lastOf = (name, size) => reads.findLast((read) => read.name === name && (size === undefined || read.side === size));
  const fail = async (name) => {
    lastOf(name).reject(new Error("not now"));
    await settled();
  };
  const end = async (name, hasPicture = true, size) => {
    const { resolve, side } = lastOf(name, size);
    resolve(hasPicture ? { name, width: side, height: side, release: () => released.push(name) } : undefined);
    await settled();
  };
  return { icons, reads, released, end, fail, names: () => reads.map((read) => read.name) };
}

test("an icon in two places is read once, and each is told", async () => {
  const { icons, end, names } = store();
  const told = [];
  icons.show(iconOf("a"), 32, () => told.push("first"));
  icons.show({ ...iconOf("a") }, 32, () => told.push("second"));
  assert.equal(icons.image(iconOf("a"), 32), undefined);
  await end("a");
  assert.deepEqual([names(), told, icons.image(iconOf("a"), 32).name], [["a"], ["first", "second"], "a"]);
  icons.show(iconOf("a"), 32, () => told.push("third"));
  await settled();
  assert.deepEqual([names(), told], [["a"], ["first", "second"]], "one that is there is not read again");
});

test("another size, and an icon drawn anew, are read of their own", async () => {
  const { icons, reads, end } = store();
  icons.show(iconOf("a"), 32, () => {});
  icons.show(iconOf("a"), 64, () => {});
  await end("a", true, 32);
  assert.deepEqual([icons.image(iconOf("a"), 32)?.width, icons.image(iconOf("a"), 64)], [32, undefined]);
  icons.show(iconOf("a", "2"), 32, () => {});
  assert.deepEqual(reads.map(({ side, stamp }) => [side, stamp]), [[32, "1"], [64, "1"], [32, "2"]]);
  assert.equal(icons.image(iconOf("a", "2"), 32), undefined, "never the drawing from before");
});

test("two at a time, in the order in which they were shown, and none that nobody waits for", async () => {
  const { icons, end, names } = store();
  const [, , stopC] = ["a", "b", "c", "d"].map((name) => icons.show(iconOf(name), 32, () => {}));
  assert.deepEqual(names(), ["a", "b"]);
  stopC();
  await end("b");
  assert.deepEqual(names(), ["a", "b", "d"]);
  icons.show(iconOf("c"), 32, () => {});
  await end("a", false);
  assert.deepEqual(names(), ["a", "b", "d", "c"], "one with no picture gives its place up too");
});

test("one left just as a read ends is not read", async () => {
  const { icons, reads, names } = store();
  const [, , stopC] = ["a", "b", "c", "d"].map((name) => icons.show(iconOf(name), 32, () => {}));
  // In this order the end of the read is heard before c is let go.
  reads[1].resolve(undefined);
  stopC();
  await settled();
  assert.deepEqual(names(), ["a", "b", "d"]);
});

test("one whose read failed is read again as the list comes, three times, and one that is no picture never", async () => {
  const { icons, end, fail, names } = store();
  let told = 0;
  for (const name of ["a", "b"]) {
    icons.show(iconOf(name), 32, () => told++);
  }
  icons.tryAgain(iconOf("a"), 32);
  await end("b", false);
  assert.deepEqual(names(), ["a", "b"], "not while it is read");
  for (const times of [2, 3, 4, 4]) {
    await fail("a");
    icons.tryAgain(iconOf("a"), 32);
    icons.tryAgain(iconOf("a"), 32);
    icons.tryAgain(iconOf("b"), 32);
    icons.tryAgain(iconOf("never shown"), 32);
    assert.equal(names().filter((name) => name === "a").length, times);
  }
  assert.equal(names().filter((name) => name === "b").length, 1);
  // One that is there at last is told, and stays.
  icons.show(iconOf("c"), 32, () => told++);
  await fail("c");
  icons.tryAgain(iconOf("c"), 32);
  told = 0;
  await end("c");
  icons.tryAgain(iconOf("c"), 32);
  assert.deepEqual([told, icons.image(iconOf("c"), 32).name, names().filter((name) => name === "c").length], [1, "c", 2]);
});

test("one left while it is read is kept for the next time", async () => {
  const { icons, end, names } = store();
  let told = 0;
  icons.show(iconOf("a"), 32, () => told++)();
  await end("a");
  assert.equal(told, 0);
  assert.equal(icons.image(iconOf("a"), 32).name, "a");
  icons.show(iconOf("a"), 32, () => told++);
  assert.deepEqual([names(), told], [["a"], 0]);
});

test("one with no picture is not tried again while it is shown, and is the next time", async () => {
  const { icons, reads, end, names } = store();
  const stop = icons.show(iconOf("a"), 32, () => {});
  await end("a", false);
  const stopOther = icons.show(iconOf("a"), 32, () => {});
  assert.deepEqual(names(), ["a"]);
  stop();
  stop();
  await settled();
  icons.show(iconOf("a"), 32, () => {})();
  assert.deepEqual(names(), ["a"], "still shown by the other");
  stopOther();
  await settled();
  icons.show(iconOf("a"), 32, () => {});
  assert.deepEqual(names(), ["a", "a"]);
  // A reader that throws is one with no picture.
  reads.at(-1).reject(new Error("the folder is gone"));
  await settled();
  assert.equal(icons.image(iconOf("a"), 32), undefined);
});

test("what nothing shows is let go, the first left first, and never what is shown", async () => {
  const bytes = 10 * 10 * 4;
  const { icons, released, end, names } = store(2 * bytes);
  const stops = {};
  for (const name of ["a", "b", "c", "d", "e"]) {
    stops[name] = icons.show(iconOf(name), 10, () => {});
    await end(name);
  }
  const leave = async (stop) => {
    stop();
    await settled();
  };
  await leave(stops.b);
  await leave(stops.a);
  assert.deepEqual(released, []);
  // Shown again and left again: the last to be left now.
  await leave(icons.show(iconOf("b"), 10, () => {}));
  await leave(stops.c);
  assert.deepEqual(released, ["a"]);
  await leave(stops.d);
  assert.deepEqual(released, ["a", "b"]);
  assert.deepEqual(["a", "b", "c", "d", "e"].map((name) => icons.image(iconOf(name), 10)?.name), [undefined, undefined, "c", "d", "e"]);
  icons.show(iconOf("a"), 10, () => {});
  assert.equal(names().at(-1), "a", "read again");
});

test("one that a render shows elsewhere is not let go on the way", async () => {
  const { icons, released, end, names } = store(0);
  const stop = icons.show(iconOf("a"), 32, () => {});
  await end("a");
  stop();
  const stopNext = icons.show(iconOf("a"), 32, () => {});
  await settled();
  assert.deepEqual([names(), released], [["a"], []]);
  stopNext();
  await settled();
  assert.deepEqual(released, ["a"]);
});

test("the stand-in, then the icon, at one size; the name only where it is given", async () => {
  const standIn = h("text", { testID: "stand-in" }, "?");
  let image;
  const tree = (props) => h(Fakes, { fakes: [fake(useAppIcon, () => ({ image }))] }, h(AppIcon, { icon: iconOf("a"), size: 48, standIn, testID: "icon", ...props }));
  let shown;
  act(() => { shown = create(tree({})); });
  const place = () => shown.root.find((node) => node.type === "view" && node.props.testID === "icon").props;
  const pictures = () => shown.root.findAll((node) => node.type === "image");
  const standIns = () => shown.root.findAll((node) => node.props.testID === "stand-in" && typeof node.type === "string");
  const { style } = place();
  assert.deepEqual([place().role, place()["aria-label"], pictures().length, standIns().length], ["none", undefined, 0, 1]);
  image = { width: 96, height: 96 };
  act(() => shown.update(tree({ label: "Notes" })));
  assert.deepEqual([place().role, place()["aria-label"], pictures().length, standIns().length], ["image", "Notes", 1, 0]);
  assert.equal(pictures()[0].props.image.source.pixels, image);
  assert.deepEqual(place().style, style);
  act(() => shown.unmount());
});

test("a new value of the source with the same icon reads nothing; another icon does", (t) => {
  const asked = [];
  t.mock.method(appIcons, "show", (icon, side) => {
    asked.push(`${icon.file} ${side}`);
    return () => asked.push(`${icon.file} left`);
  });
  const again = t.mock.method(appIcons, "tryAgain", () => {});
  const tree = (icon) => h(AppIcon, { icon, size: 20.5, standIn: null });
  let shown;
  act(() => { shown = create(tree(iconOf("a"))); });
  act(() => shown.update(tree({ ...iconOf("a") })));
  assert.deepEqual(asked, ["a.svg 21"], "whole pixels, rounded up");
  assert.equal(again.mock.callCount(), 2, "but it may be read now, if it could not be");
  act(() => shown.update(tree(iconOf("b"))));
  act(() => shown.update(tree(undefined)));
  act(() => shown.unmount());
  assert.deepEqual(asked, ["a.svg 21", "a.svg left", "b.svg 21", "b.svg left"]);
});

test("the icons of many: the same map until one of them changes, whatever the order", async (t) => {
  const { icons, end, names, released } = store(0);
  t.mock.method(appIcons, "show", (...of) => icons.show(...of));
  t.mock.method(appIcons, "image", (...of) => icons.image(...of));
  const tried = t.mock.method(appIcons, "tryAgain", () => {});
  const seen = [];
  const Rows = ({ ids, files }) => {
    seen.push(useAppIcons(ids, new Map(files.map((file) => [`org.${file.file[0]}`, file])), 16).pictures);
    return null;
  };
  const ended = (...of) => act(() => end(...of));
  const files = () => ["a", "b", "c"].map((name) => iconOf(name));
  let shown;
  await act(async () => { shown = create(h(Rows, { ids: ["org.a", "org.none", "org.b", "org.c"], files: [] })); });
  const draw = (ids, of = files()) => act(async () => shown.update(h(Rows, { ids, files: of })));
  assert.deepEqual([names(), seen.at(-1).size], [[], 0], "no list of apps yet");

  await draw(["org.a", "org.none", "org.b", "org.c"]);
  await ended("a", false);
  assert.equal(seen.at(-1), seen[0], "a broken icon is a row's own affair");
  await ended("c");
  const withC = seen.at(-1);
  assert.deepEqual([...withC.keys()], ["org.c"], "one still to come holds up no other");
  await ended("b");
  const both = seen.at(-1);
  assert.deepEqual([...both.keys()], ["org.b", "org.c"]);
  assert.equal(both.get("org.c"), withC.get("org.c"));

  await draw(["org.c", "org.b", "org.none", "org.a"]);
  assert.equal(seen.at(-1), both, "sorted anew, in a new value of the source");
  await draw(["org.c", "org.a"]);
  assert.deepEqual([[...seen.at(-1).keys()], released, names()], [["org.c"], ["b"], ["a", "b", "c"]], "a row that goes takes its own icon alone");
  await draw(["org.c", "org.a"], [iconOf("a"), iconOf("c", "2")]);
  assert.equal(seen.at(-1).size, 0, "drawn anew");
  await ended("c");
  const again = seen.at(-1).get("org.c");
  assert.equal(again?.name, "c");
  assert.notEqual(again, withC.get("org.c"));
  assert.ok(tried.mock.callCount() > 0, "each new list may bring one that could not be read");
  await act(async () => shown.unmount());
  assert.deepEqual(released, ["b", "c", "c"]);
});
