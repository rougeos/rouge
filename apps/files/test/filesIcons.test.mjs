import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { build } from "esbuild";
import { createElement } from "react";
import { act, create } from "react-test-renderer";
import { byteNames } from "../src/byteNames.ts";
import { installIconHost } from "./iconHost.mjs";

installIconHost();

const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "files-icons-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "icons.mjs");
await build({
  stdin: {
    contents: `export { FilesIcons } from "./src/filesIcons.tsx";
      export { fileIcon, fileGlyph } from "./src/fileIcon.ts";
      export { FolderCacheContext } from "./src/useFolder.ts";
      export { FILES_KEYMAP, Open } from "./src/commands.ts";
      export { CommandRegistry, CommandWindow, SelectAll } from "@rouge-kit/commands";
      export { drawnIcons, IconGrid } from "@rouge-kit/components";
      export { Fakes, fake, useDisplayScale } from "@rouge-kit/react";`,
    resolveDir: app,
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  jsxImportSource: "@rouge-kit/react",
  bundle: true,
  external: ["react", "react/*", "bun:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins: [styleCompilerEsbuild()],
});
const {
  FilesIcons, fileIcon, fileGlyph, FolderCacheContext, FILES_KEYMAP, Open,
  CommandRegistry, CommandWindow, SelectAll, drawnIcons, IconGrid, Fakes, fake, useDisplayScale,
} = await import(pathToFileURL(bundle).href);

test("Files chooses a shared drawing and fallback glyph by actual kind and stored name", () => {
  const cases = [
    ["Work.pdf", "folder", "folder", "directory"],
    ["Budget.ods", "sheet", "file-spreadsheet"], ["weather.CSV", "sheet", "file-spreadsheet"],
    ["Tour.mp4", "video", "file-play"], ["waves.FlAc", "audio", "file-music"],
    ["coast.ts", "code", "file-code"], ["report.odp", "slides", "presentation"],
    ["plot.svg", "image", "image"], ["Map.PDF", "pdf", "file-text"], ["Intro.docx", "text", "file-text"],
    ["Bundle.tar", "archive", "archive"], ["Unknown", "file", "file"],
    ["alias.md", "file", "file", "symlink"], ["pipe.png", "file", "file", "other"],
  ];
  for (const [name, drawing, glyph, kind = "file"] of cases) {
    const entry = { name, kind };
    assert.equal(fileIcon(entry), drawnIcons[drawing], name);
    assert.equal(fileGlyph(entry).name, glyph, name);
  }
});

async function mount(t, cache) {
  globalThis.IS_REACT_ACT_ENVIRONMENT = true;
  const registry = new CommandRegistry({ keymap: FILES_KEYMAP, platform: "other" });
  const opened = [], selections = [];
  const fakes = [fake(useDisplayScale, () => 1.5)];
  let tree;
  await act(() => { tree = create(null); });
  t.after(async () => {
    await act(() => tree.unmount());
    delete globalThis.IS_REACT_ACT_ENVIRONMENT;
  });
  const show = async (rows, selected, isBusy = false) => {
    await act(() => tree.update(createElement(CommandWindow, { registry, isActive: false },
      createElement(Fakes, { fakes }, createElement(FolderCacheContext.Provider, { value: cache },
        createElement(FilesIcons, {
          rows, byName: new Map(rows.map(entry => [entry.name, entry])), selected, isBusy,
          path: "Pictures", contentKey: "/2/Pictures", title: "Pictures", emptyContent: undefined,
          snapshot: { entries: rows }, sort: { column: "size", direction: "descending" }, testID: "icons",
          onOpen: name => opened.push(name), onSelect: keys => selections.push(keys),
        }))))));
    return tree.root.findByType(IconGrid).props;
  };
  // The grid’s width probe includes one extra, partially visible cell.
  const fit = columns => act(() => {
    const probe = tree.root.find(node => node.type === "tlist" && node.props.scrollBar === false);
    probe.props.onRange(0, columns + 1);
  });
  const list = () => tree.root.find(node => node.type === "tlist" && node.props.testID === "icons-list").props;
  const key = key => act(() => tree.root.findByProps({ role: "grid" }).props.onKeyDown({ key }));
  return { show, fit, list, key, registry, opened, selections };
}

test("Large Icons keeps the sorted keys through keyboard, pointer, commands and refresh", async t => {
  const { show, fit, list, key, registry, opened, selections } = await mount(t);
  const [escaped, literal] = byteNames([
    { name: Buffer.concat([Buffer.of(255), Buffer.from(".csv")]) }, { name: Buffer.from("\\xFF.csv") },
  ]);
  const directory = { kind: "directory", name: "Work" };
  const rows = [directory, { ...escaped, kind: "file" }, { ...literal, kind: "file" }];
  const grid = await show(rows, ["Work"]);
  assert.equal(grid.contentKey, "size/descending//2/Pictures");
  assert.equal(grid.reveal, "Work");
  assert.equal(grid.iconSize, 96);
  await fit(2);
  const [first, second] = list().items;
  assert.deepEqual([first.k0, first.k1, second.k0], rows.map(row => row.name));
  // Kit binds the accessible Open action's disabled state to each cell.
  assert.deepEqual([first.x0, first.x1, second.x0], [false, true, true]);
  assert.equal(first.o0, true);
  assert.equal(grid.icon(directory), drawnIcons.folder);
  assert.ok(first.d0);
  assert.equal(first.t1, escaped.label);
  assert.equal(grid.icon(rows[1]), drawnIcons.sheet);
  assert.ok(first.d1);
  assert.equal(first.d1, second.d0);
  assert.notEqual(first.d0, first.d1);
  assert.equal(registry.invoke(Open), true);
  await key("ArrowRight");
  assert.deepEqual(selections.at(-1), [escaped.name]);
  assert.equal(registry.invoke(SelectAll), true);
  assert.deepEqual(selections.at(-1), rows.map(row => row.name));
  assert.equal((await show(rows, [escaped.name])).isOpenable, grid.isOpenable);
  assert.equal(registry.invoke(Open), false);
  const cells = node => node.props.role === "gridcell" ? [node] : (node.children ?? []).flatMap(cells);
  const actions = cells(list().template).map(cell => cell.on);
  const doublePress = column => act(() => list().onRowAction(first.key, actions[column].press, { count: 2 }));
  const accessibleOpen = column => act(() => list().onRowAction(first.key, actions[column].actions[0], {}));
  await doublePress(1);
  await accessibleOpen(1);
  assert.deepEqual(opened, ["Work"]);
  await doublePress(0);
  await accessibleOpen(0);
  assert.deepEqual(opened, ["Work", "Work", "Work"]);
  assert.deepEqual(selections.at(-1), ["Work"]);
  await fit(1);
  assert.deepEqual(list().items.map(line => line.k0), rows.map(row => row.name));
  assert.equal(list().items[1].o0, true);
  await show(rows, ["Work", literal.name]);
  assert.equal(registry.invoke(Open), false);
  await show(rows, ["Work"], true);
  assert.deepEqual(list().items.map(line => line.x0), [true, true, true]);
  assert.equal(registry.invoke(Open), false);
  assert.equal(registry.invoke(SelectAll), false);
  await doublePress(0);
  await accessibleOpen(0);
  await show([{ ...directory, kind: "file" }], ["Work"]);
  assert.equal(list().items[0].x0, true);
  assert.equal(registry.invoke(Open), false);
  await doublePress(0);
  await accessibleOpen(0);
  assert.deepEqual(opened, ["Work", "Work", "Work"]);
});

test("Large Icons requests visible pictures at display scale and drops a replaced file’s result", async t => {
  const reads = [];
  const cache = {
    readThumbnail: (path, entry, signal, decode) => decode(entry, {}, "home", request => {
      const work = Promise.withResolvers();
      reads.push({ path, entry, signal, request, finish: work.resolve });
      return work.promise;
    }),
  };
  const { show, fit, list } = await mount(t, cache);
  t.after(() => { for (const read of reads) read.finish({ kind: "canceled" }); });
  const rows = [
    { kind: "file", name: "photo.jpg" }, { kind: "file", name: "note.md" }, { kind: "file", name: "below.svg" },
  ];
  await show(rows, []);
  await fit(2);
  assert.equal(reads.length, 0);
  await act(() => list().onRange(0, 1));
  assert.deepEqual(reads.map(read => read.entry.name), ["photo.jpg"]);
  assert.equal(reads[0].path, "Pictures");
  assert.deepEqual(reads[0].request.size, { width: 144, height: 144 });
  const drawing = list().items[0].d0;
  assert.ok(drawing);
  assert.equal(list().items[0].m0, null);
  const replacement = { ...rows[0] };
  await show([replacement, ...rows.slice(1)], [replacement.name]);
  assert.equal(reads[0].signal.aborted, true);
  assert.equal(reads[1].entry, replacement);
  const current = { release: t.mock.fn() }, stale = { release: t.mock.fn() };
  await act(() => reads[1].finish({ kind: "picture", image: current }));
  await act(() => reads[0].finish({ kind: "picture", image: stale }));
  assert.equal(list().items[0].m0, current);
  assert.equal(list().items[0].d0, drawing);
  assert.equal(list().items[0].o0, true);
  assert.equal(stale.release.mock.callCount(), 1);
});
