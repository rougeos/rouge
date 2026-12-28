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

const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "files-icons-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "icons.mjs");
await build({
  stdin: {
    contents: `export { FilesIcons } from "./src/filesIcons.tsx";
      export { fileIcon } from "./src/fileIcon.ts";
      export { FILE_COLUMNS } from "./src/filesTable.tsx";
      export { FolderCacheContext } from "./src/useFolder.ts";
      export { FILES_KEYMAP, Open } from "./src/commands.ts";
      export { CommandRegistry, CommandWindow, SelectAll } from "@rouge-kit/commands";
      export { IconGrid } from "@rouge-kit/components";
      export { folder } from "@rouge-kit/icons";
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
  FilesIcons, fileIcon, FILE_COLUMNS, FolderCacheContext, FILES_KEYMAP, Open,
  CommandRegistry, CommandWindow, SelectAll, IconGrid, folder, Fakes, fake, useDisplayScale,
} = await import(pathToFileURL(bundle).href);

test("Files chooses the drawing by actual kind and stored name at each browser size", () => {
  const directory = { kind: "directory", name: "Work.pdf" };
  const drawings = [fileIcon(directory), fileIcon(directory, 64), fileIcon(directory, 96)];
  assert.deepEqual(drawings.map(icon => icon.v), [16, 64, 96]);
  assert.equal(new Set(drawings.map(icon => icon.f)).size, 3);
  assert.ok(drawings.every(icon => icon.f && icon.faint));
  assert.equal(FILE_COLUMNS[0].icon(directory), folder);
  const cases = [
    ["Budget.ods", "file-spreadsheet"], ["weather.CSV", "file-spreadsheet"],
    ["Tour.mp4", "file-play"], ["waves.FlAc", "file-music"], ["coast.ts", "file-code"],
    ["report.odp", "presentation"], ["plot.svg", "image"], ["Unknown", "file"],
    ["alias.md", "file", "symlink"], ["pipe.png", "file", "other"],
  ];
  for (const [name, expected, kind = "file"] of cases) {
    assert.equal(fileIcon({ name, kind }, 96).name, expected, name);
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
          path: "Pictures", contentKey: "/2/Pictures", title: "Pictures", emptyText: "Empty",
          snapshot: { entries: rows }, sort: { column: "size", direction: "descending" }, testID: "icons",
          onOpen: name => opened.push(name), onSelect: keys => selections.push(keys),
        }))))));
    return tree.root.findByType(IconGrid).props;
  };
  const list = () => tree.root.find(node => node.type === "tlist" && node.props.testID === "icons-list").props;
  const key = key => act(() => tree.root.findByProps({ role: "grid" }).props.onKeyDown({ key }));
  return { show, list, key, registry, opened, selections };
}

test("Large Icons keeps the sorted keys through keyboard, pointer, commands and refresh", async t => {
  const { show, list, key, registry, opened, selections } = await mount(t);
  const [escaped, literal] = byteNames([
    { name: Buffer.concat([Buffer.of(255), Buffer.from(".csv")]) }, { name: Buffer.from("\\xFF.csv") },
  ]);
  const directory = { kind: "directory", name: "Work" };
  const rows = [directory, { ...escaped, kind: "file" }, { ...literal, kind: "file" }];
  const grid = await show(rows, ["Work"]);
  assert.equal(grid.contentKey, "size/descending//2/Pictures");
  assert.equal(grid.reveal, "Work");
  assert.equal(grid.iconSize, 96);
  const [first, second] = list().items;
  assert.deepEqual(list().items.map(item => item.key), rows.map(row => row.name));
  // Kit binds the accessible Open action's disabled state to each cell.
  assert.deepEqual(list().items.map(item => item.isShut), [false, true, true]);
  assert.equal(first.isSelected, true);
  assert.equal(first.ink, "accent");
  assert.equal(first.glyph.v, 96);
  assert.equal(second.title, escaped.label);
  assert.equal(second.glyph.name, "file-spreadsheet");
  assert.equal(registry.invoke(Open), true);
  await key("ArrowRight");
  assert.deepEqual(selections.at(-1), [escaped.name]);
  assert.equal(registry.invoke(SelectAll), true);
  assert.deepEqual(selections.at(-1), rows.map(row => row.name));
  assert.equal((await show(rows, [escaped.name])).isOpenable, grid.isOpenable);
  assert.equal(registry.invoke(Open), false);
  const cells = node => node.props.role === "gridcell" ? [node] : (node.children ?? []).flatMap(cells);
  const [{ on: actions }] = cells(list().template);
  const doublePress = item => act(() => list().onRowAction(rows[item].name, actions.press, { count: 2 }));
  const accessibleOpen = item => act(() => list().onRowAction(rows[item].name, actions.actions[0], {}));
  await doublePress(1);
  await accessibleOpen(1);
  assert.deepEqual(opened, ["Work"]);
  await doublePress(0);
  await accessibleOpen(0);
  assert.deepEqual(opened, ["Work", "Work", "Work"]);
  assert.deepEqual(selections.at(-1), ["Work"]);
  assert.equal(list().items[1].isSelected, true);
  await show(rows, ["Work", literal.name]);
  assert.equal(registry.invoke(Open), false);
  await show(rows, ["Work"], true);
  assert.deepEqual(list().items.map(item => item.isShut), [true, true, true]);
  assert.equal(registry.invoke(Open), false);
  assert.equal(registry.invoke(SelectAll), false);
  await doublePress(0);
  await accessibleOpen(0);
  await show([{ ...directory, kind: "file" }], ["Work"]);
  assert.equal(list().items[0].isShut, true);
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
  const { show, list } = await mount(t, cache);
  t.after(() => { for (const read of reads) read.finish({ kind: "canceled" }); });
  const rows = [
    { kind: "file", name: "photo.jpg" }, { kind: "file", name: "note.md" }, { kind: "file", name: "below.svg" },
  ];
  await show(rows, []);
  assert.equal(reads.length, 0);
  // The first two items, in a line of two.
  await act(() => list().onRange(0, 2, 2));
  assert.deepEqual(reads.map(read => read.entry.name), ["photo.jpg"]);
  assert.equal(reads[0].path, "Pictures");
  assert.deepEqual(reads[0].request.size, { width: 144, height: 144 });
  assert.equal(list().items[0].picture, null);
  const replacement = { ...rows[0] };
  await show([replacement, ...rows.slice(1)], [replacement.name]);
  assert.equal(reads[0].signal.aborted, true);
  assert.equal(reads[1].entry, replacement);
  const current = { release: t.mock.fn() }, stale = { release: t.mock.fn() };
  await act(() => reads[1].finish({ kind: "picture", image: current }));
  await act(() => reads[0].finish({ kind: "picture", image: stale }));
  assert.equal(list().items[0].picture, current);
  assert.equal(list().items[0].isSelected, true);
  assert.equal(stale.release.mock.callCount(), 1);
});
