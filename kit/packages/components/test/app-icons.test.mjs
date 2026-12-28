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
      export { AppIcons, appIcons, decodeAppIcon, decodedSide, iconShape, readAppIconsAhead } from "./src/app-icons.ts";
      export { AppIcon } from "./src/appIcon.tsx";
      export { approvedIconPixels } from "./canvas/approvedIcons.ts";
      export { APPROVED_ICON_PIXELS } from "./canvas/approvedIconPixels.ts";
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
const { APPROVED_ICON_PIXELS, AppIcon, AppIcons, approvedIconPixels, appIcons, decodeAppIcon, decodedSide, fake, Fakes, iconShape, readAppIconsAhead, useAppIcon, useAppIcons } = await import(pathToFileURL(join(dir, "app-icons.mjs")).href);

// In the native module's place: a picture is only named by what holds it. The pixels it was last
// given are kept, for what the decoding does to them.
let put;
globalThis.__kitHost = { putPixels: (width, height, rgba) => { put = rgba; return { id: 1, release() {} }; } };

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

test("ahead: two at a time in their order, after all that is shown, and each once", async () => {
  const { icons, end, names } = store();
  icons.show(iconOf("a"), 32, () => {});
  icons.readAhead("launcher", ["a", "b", "c", "d", "e"].map((name) => iconOf(name)), 32);
  assert.deepEqual(names(), ["a"], "what is shown first");
  await end("a");
  assert.deepEqual(names(), ["a", "b", "c"]);
  await end("b");
  assert.deepEqual(names(), ["a", "b", "c", "d"]);
  // Two are shown now, one of them ahead: neither waits for a place, and nothing new begins ahead.
  let told = 0;
  icons.show(iconOf("x"), 32, () => told++);
  const stopE = icons.show(iconOf("e"), 32, () => told++);
  assert.deepEqual(names().slice(4), ["x", "e"]);
  icons.readAhead("launcher", ["a", "b", "c", "d", "e", "f"].map((name) => iconOf(name)), 32);
  await end("c");
  await end("d");
  await end("x");
  assert.deepEqual(names().slice(4), ["x", "e"], "one that is shown is still read");
  await end("e");
  assert.deepEqual([names().slice(6), told], [["f"], 2]);
  await end("f");
  stopE();
  await settled();
  icons.readAhead("launcher", ["a", "b", "c", "d", "e", "f"].map((name) => iconOf(name)), 32);
  await settled();
  assert.equal(names().length, 7, "all are there");
  assert.equal(icons.image(iconOf("f"), 32).name, "f");
});

test("ahead: a shown one that is left before its turn holds up nothing", async () => {
  const { icons, end, names } = store();
  const [stopA, stopB, stopC] = ["a", "b", "c"].map((name) => icons.show(iconOf(name), 32, () => {}));
  icons.readAhead("launcher", [iconOf("d")], 32);
  await end("a");
  assert.deepEqual(names(), ["a", "b", "c"]);
  stopA();
  stopB();
  stopC();
  await settled();
  assert.deepEqual(names(), ["a", "b", "c", "d"], "those that are read for nobody any more do not count");
});

test("ahead: ended, it begins none; what is being read is kept, and a later call goes on", async () => {
  const { icons, end, names } = store();
  const all = ["a", "b", "c", "d", "e"].map((name) => iconOf(name));
  const stop = icons.readAhead("launcher", all, 32);
  stop();
  await end("a");
  await end("b");
  assert.deepEqual([names(), icons.image(iconOf("b"), 32).name], [["a", "b"], "b"]);
  // The end of an earlier one does not end a later one.
  icons.readAhead("launcher", all, 32);
  stop();
  await end("c");
  await end("d");
  assert.deepEqual(names(), ["a", "b", "c", "d", "e"]);
});

test("ahead: one that gives no picture is not read again until it is shown or drawn anew", async () => {
  const { icons, end, fail, names } = store();
  const all = ["a", "b", "c"].map((name) => iconOf(name));
  icons.readAhead("launcher", all, 32);
  await end("a", false);
  await fail("b");
  await end("c");
  icons.readAhead("launcher", all, 32);
  await settled();
  assert.deepEqual(names(), ["a", "b", "c"]);
  icons.show(iconOf("b"), 32, () => {});
  assert.deepEqual(names(), ["a", "b", "c", "b"]);
  await end("b");
  icons.readAhead("launcher", [iconOf("a", "2"), iconOf("b"), iconOf("c"), iconOf("d")], 32);
  assert.deepEqual(names().slice(4), ["a", "d"], "the changed one and the new one, and no other");
  // An app that went and comes back is a new one.
  await end("a", false);
  await end("d");
  icons.readAhead("launcher", [iconOf("d")], 32);
  icons.readAhead("launcher", [iconOf("a", "2"), iconOf("d")], 32);
  assert.deepEqual(names().slice(6), ["a"]);
});

test("ahead: it stops where there is no room, and lets none go for another", async () => {
  const bytes = 10 * 10 * 4;
  const { icons, released, end, names } = store(3 * bytes);
  const all = ["a", "b", "c", "d", "e"].map((name) => iconOf(name));
  icons.show(iconOf("x"), 10, () => {});
  await end("x");
  icons.readAhead("launcher", all, 10);
  await end("a");
  await end("b");
  assert.deepEqual([names(), released], [["x", "a", "b"], []], "what is shown takes room too");
  icons.readAhead("launcher", all, 10);
  await settled();
  assert.equal(names().length, 3);
  // One that is gone leaves its room.
  icons.readAhead("launcher", all.slice(1), 10);
  assert.deepEqual([names().slice(3), released], [["c"], ["a"]]);
});

test("ahead: at another size the pictures of the one before go, those still shown once they are not", async () => {
  const { icons, reads, released, end } = store();
  const all = ["a", "b", "c"].map((name) => iconOf(name));
  const stop = icons.show(iconOf("a"), 48, () => {});
  icons.show(iconOf("other"), 16, () => {})();
  await end("a");
  await end("other");
  const stopAhead = icons.readAhead("launcher", all, 48);
  await end("b");
  stopAhead();
  icons.readAhead("launcher", all, 96);
  assert.deepEqual(released, ["b"], "one that is being read goes as it ends");
  await end("c", true, 48);
  assert.deepEqual(released, ["b", "c"]);
  stop();
  await settled();
  assert.deepEqual(released, ["b", "c", "a"]);
  for (const name of ["a", "b", "c"]) await end(name, true, 96);
  assert.deepEqual(reads.map(({ name, side }) => `${name} ${side}`), ["a 48", "other 16", "b 48", "c 48", "a 96", "b 96", "c 96"]);
  assert.equal(icons.image(iconOf("other"), 16).name, "other", "another place's size stays");
  // And back.
  icons.readAhead("launcher", all, 48);
  await end("a", true, 48);
  assert.deepEqual(released, ["b", "c", "a", "a", "b", "c"]);
  const stopAgain = icons.show(iconOf("a"), 48, () => {});
  icons.readAhead("launcher", all, 96);
  icons.readAhead("launcher", all, 48);
  stopAgain();
  await settled();
  assert.equal(icons.image(iconOf("a"), 48).name, "a", "the size before is this one again");
});

test("ahead: two parts of a program each have all of theirs, whichever asks last", async () => {
  const all = ["a", "b", "c", "d"].map((name) => iconOf(name));
  for (const order of [["launcher", "switcher"], ["switcher", "launcher"]]) {
    const { icons, reads, released, end } = store();
    const sides = { launcher: 48, switcher: 96 };
    const [first, second] = order;
    const stops = { [first]: icons.readAhead(first, all, sides[first]) };
    await end("a", true, sides[first]);
    stops[second] = icons.readAhead(second, all, sides[second]);
    for (let i = 1; i < reads.length; i++) await end(reads[i].name, true, reads[i].side);
    assert.deepEqual(reads.map(({ name, side }) => `${name} ${side}`).sort(), ["a 48", "a 96", "b 48", "b 96", "c 48", "c 96", "d 48", "d 96"], order.join());
    // One asks again, as the launcher does each time it is closed: nothing of the other's goes.
    stops.launcher();
    icons.readAhead("launcher", all, 48);
    await settled();
    assert.deepEqual([reads.length, released], [8, []]);
  }
});

test("ahead: one part that ends its reading ends no other's, and what two want is read once", async () => {
  const { icons, reads, released, end, names } = store();
  const [a, b, c, d] = ["a", "b", "c", "d"].map((name) => iconOf(name));
  const stop = icons.readAhead("launcher", [a, b, c], 48);
  icons.readAhead("dock", [b, c, d], 48);
  icons.readAhead("switcher", [a], 96);
  stop();
  await end("a");
  await end("b");
  assert.deepEqual(reads.map(({ name, side }) => `${name} ${side}`), ["a 48", "b 48", "c 48", "d 48"], "the smaller pictures first");
  await end("c");
  await end("d");
  assert.deepEqual(names(), ["a", "b", "c", "d", "a"]);
  // One that a part wants no more stays for the other.
  icons.readAhead("launcher", [], 48);
  assert.deepEqual(released, ["a"]);
  icons.readAhead("dock", [d], 48);
  assert.deepEqual(released, ["a", "b", "c"]);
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

/** The elements drawn by the library's component of that name. */
const parts = (shown, name) => shown.root.findAll((node) => node.type.name === name);
const drawn = (shown, type) => shown.root.findAll((node) => node.type === type);
const placeOf = (shown) => shown.root.find((node) => node.type === "view" && node.props.testID === "icon").props;

/** Pixels of one color, `side` each way, with the pixels of `clear` as faint as `alpha`. */
function pixels(side, clear = [], alpha = 0) {
  const rgba = new Uint8Array(side * side * 4).fill(255);
  for (const at of clear) {
    rgba[at * 4 + 3] = alpha;
  }
  return { width: side, height: side, rgba };
}

const imageOf = (of) => {
  const result = decodeAppIcon(of);
  assert.equal(result.kind, "decoded");
  return result.image;
};

test("the stand-in, then the icon, at one size; the name only where it is given", async () => {
  let image;
  const tree = (props) => h(Fakes, { fakes: [fake(useAppIcon, () => ({ image }))] }, h(AppIcon, { icon: iconOf("a"), size: 48, testID: "icon", ...props }));
  let shown;
  act(() => { shown = create(tree({})); });
  const { style } = placeOf(shown);
  assert.deepEqual([placeOf(shown).role, placeOf(shown)["aria-label"], drawn(shown, "image").length, parts(shown, "AppIconStandIn").length], ["none", undefined, 0, 1]);
  image = { width: 96, height: 96 };
  act(() => shown.update(tree({ label: "Notes" })));
  assert.deepEqual([placeOf(shown).role, placeOf(shown)["aria-label"], drawn(shown, "image").length, parts(shown, "AppIconStandIn").length], ["image", "Notes", 1, 0]);
  assert.equal(drawn(shown, "image")[0].props.image.source.pixels, image);
  assert.deepEqual(placeOf(shown).style, style);
  act(() => shown.unmount());
});

/** A picture 128 wide, opaque where `is` says so of a point of a box of 1024. */
function cover(is, side = 128) {
  const rgba = new Uint8Array(side * side * 4).fill(255);
  for (let at = 0; at < side * side; at++) {
    rgba[at * 4 + 3] = is((at % side + 0.5) * 1024 / side, (Math.floor(at / side) + 0.5) * 1024 / side) ? 255 : 0;
  }
  return { width: side, height: side, rgba };
}

/** A square from `from` to 1024 - `from` with round corners of `radius`. */
const roundSquare = (from, radius) => (x, y) => {
  const [u, v] = [x, y].map((at) => Math.max(Math.abs(at - 512) - (512 - from - radius), 0));
  return Math.max(Math.abs(x - 512), Math.abs(y - 512)) <= 512 - from && Math.hypot(u, v) <= radius;
};

/** How <AppIcon> draws a picture, 1024 wide: the tile under it, and where the picture is. */
function drawing(picture) {
  let shown;
  act(() => { shown = create(h(AppIcon, { icon: imageOf(picture), size: 1024 })); });
  const [{ props }] = drawn(shown, "image");
  const under = drawn(shown, "view").filter((node) => node.props.style?.radius !== undefined).map((node) => [node.props.style.abs, node.props.style.w, node.props.tw?.fill]);
  act(() => shown.unmount());
  return { at: [props.style.abs, props.style.w], radius: props.style.radius, under };
}

const OUR_TILE = [[96, 96], 832];

test("a full square is scaled into our tile", () => {
  const picture = cover(() => true);
  assert.equal(iconShape(imageOf(picture)), "square");
  assert.deepEqual(drawing(picture), { at: OUR_TILE, radius: 208, under: [] });
});

test("a picture opaque over our whole tile is cut to it, over our shadow, on no plate", () => {
  // Ours, the store's catalog's, and a tile with smaller corners that reaches past our shape.
  for (const [name, picture] of [["our shape", cover(roundSquare(96, 208))], ["a catalog's", cover(roundSquare(72, 140))], ["smaller corners", cover(roundSquare(80, 20))]]) {
    assert.equal(iconShape(imageOf(picture)), "tile", name);
    assert.deepEqual(drawing(picture), { at: [[0, 0], 1024], radius: undefined, under: [[...OUR_TILE, undefined]] }, name);
  }
});

test("our own icons are cut to the tile at every size, never put on a plate", () => {
  for (const [app, sides] of Object.entries(APPROVED_ICON_PIXELS)) {
    for (const side of Object.keys(sides).map(Number)) {
      assert.equal(iconShape(imageOf(approvedIconPixels(app, side))), "tile", `${app} at ${side}`);
    }
  }
});

test("any other picture is shown whole on a plain tile", () => {
  const others = {
    round: cover((x, y) => Math.hypot(x - 512, y - 512) <= 480),
    wide: cover((x, y) => Math.abs(y - 512) < 240),
    "smaller than our tile": cover(roundSquare(120, 40)),
    "a hole in it": cover((x, y) => Math.hypot(x - 512, y - 512) > 60),
    "no square": { width: 8, height: 4, rgba: new Uint8Array(128).fill(255) },
  };
  for (const [name, picture] of Object.entries(others)) {
    assert.equal(iconShape(imageOf(picture)), "other", name);
    const { at, under } = drawing(picture);
    const [[x, y], side] = at;
    assert.deepEqual([Math.round(x * 10), Math.round(y * 10), Math.round(side * 10)], [1792, 1792, 6656], name);
    assert.equal(under.length, 1, name);
    assert.deepEqual(under[0].slice(0, 2), OUR_TILE, name);
    assert.ok(under[0][2], `${name}: the plate is filled`);
  }
});

test("the cut takes what is outside our tile, and softens its edge once", () => {
  // At 48 pixels our tile's edge at 96 is the middle of the fifth.
  const side = 48;
  const at = (x, y) => (y * side + x) * 4 + 3;
  const given = cover(roundSquare(40, 20), side);
  given.rgba[at(30, 4)] = 100;
  imageOf(given);
  assert.deepEqual([put[at(24, 2)], put[at(5, 5)], put[at(24, 24)], put[at(24, 4)], put[at(30, 4)]], [0, 0, 255, 128, 100]);
  assert.equal(given.rgba[at(24, 2)], 255, "the picture's own pixels are left");
});

test("an app that does not answer: our tile darkened, with a spinner", (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  let image;
  const of = (icon, isNotResponding) => {
    let shown;
    act(() => { shown = create(h(Fakes, { fakes: [fake(useAppIcon, () => ({ image }))] }, h(AppIcon, { icon, size: 48, isNotResponding }))); });
    return shown;
  };
  const veils = (shown) => drawn(shown, "view").filter((node) => node.props.tw?.fill === "#000000a6").length;
  const turning = (shown) => drawn(shown, "view").filter((node) => node.props.tw?.loop?.k === "spin").length;

  image = imageOf(cover((x, y) => Math.hypot(x - 512, y - 512) <= 480));
  const answering = of(iconOf("a"), false);
  assert.deepEqual([veils(answering), turning(answering)], [0, 0]);

  const veiled = of(iconOf("a"), true);
  assert.deepEqual([veils(veiled), turning(veiled)], [1, 1]);
  act(() => t.mock.timers.tick(10_000));
  assert.equal(turning(veiled), 0, "after 10 s it stands still");
  image = undefined;
  assert.equal(veils(of(undefined, true)), 1, "as is the stand-in");
});

test("places of nearly one size share a picture; a small one has its own", () => {
  assert.deepEqual([16, 20, 22, 32, 36, 48, 56, 87, 96, 128].map((size) => decodedSide(size, 1)), [16, 20, 48, 48, 48, 48, 96, 96, 96, 128]);
  assert.deepEqual([decodedSide(22, 2), decodedSide(20.5, 1.5)], [96, 72]);
});

test("icons are read ahead at the size that their place then asks for", (t) => {
  const asked = [];
  t.mock.method(appIcons, "readAhead", (reader, icons, side) => {
    asked.push([reader, side]);
    return () => {};
  });
  readAppIconsAhead("launcher", [iconOf("a")], 32, 2);
  assert.deepEqual(asked, [["launcher", 96]]);
});

test("while an icon is read at one size, the one kept at another is drawn", async () => {
  const { icons, end } = store();
  icons.show(iconOf("a"), 48, () => {});
  await end("a");
  assert.equal(icons.anyImage(iconOf("a")).name, "a");
  assert.equal(icons.anyImage(iconOf("a", "2")), undefined, "another drawing is another icon");
  assert.equal(icons.anyImage(iconOf("b")), undefined);
});

test("a new value of the source with the same icon reads nothing; another icon does", (t) => {
  const asked = [];
  t.mock.method(appIcons, "show", (icon, side) => {
    asked.push(`${icon.file} ${side}`);
    return () => asked.push(`${icon.file} left`);
  });
  const again = t.mock.method(appIcons, "tryAgain", () => {});
  const tree = (icon) => h(AppIcon, { icon, size: 20 });
  let shown;
  act(() => { shown = create(tree(iconOf("a"))); });
  act(() => shown.update(tree({ ...iconOf("a") })));
  assert.deepEqual(asked, ["a.svg 20"]);
  assert.equal(again.mock.callCount(), 2, "but it may be read now, if it could not be");
  act(() => shown.update(tree(iconOf("b"))));
  act(() => shown.update(tree(undefined)));
  act(() => shown.unmount());
  assert.deepEqual(asked, ["a.svg 20", "a.svg left", "b.svg 20", "b.svg left"]);
});

test("a small place takes the picture of a larger one that shows the same apps, at its own size", (t) => {
  const asked = [];
  t.mock.method(appIcons, "show", (icon, side) => {
    asked.push(`${icon.file} ${side}`);
    return () => {};
  });
  let shown;
  act(() => { shown = create(h(AppIcon, { icon: iconOf("a"), size: 22, testID: "icon" })); });
  assert.deepEqual([asked, shown.root.find((node) => node.type === "view" && node.props.testID === "icon").props.style], [["a.svg 48"], { w: 22, h: 22 }]);
  act(() => shown.unmount());
});

test("rows draw at once an icon that is kept at another size", async (t) => {
  const { icons, end } = store();
  t.mock.method(appIcons, "show", (...of) => icons.show(...of));
  t.mock.method(appIcons, "image", (...of) => icons.image(...of));
  t.mock.method(appIcons, "anyImage", (...of) => icons.anyImage(...of));
  t.mock.method(appIcons, "tryAgain", () => {});
  icons.show(iconOf("a"), 48, () => {});
  await end("a");
  const seen = [];
  const Rows = () => {
    seen.push(useAppIcons(["org.a"], new Map([["org.a", iconOf("a")]]), 16).pictures);
    return null;
  };
  let shown;
  await act(async () => { shown = create(h(Rows)); });
  assert.equal(seen[0].get("org.a")?.name, "a", "in the first render, before its own size is read");
  act(() => shown.unmount());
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
