// Files with saved data it cannot use: a Trash action is a visible launch, and gets the
// explanation as any other.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build } from "esbuild";

const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "files-startup-"));
after(() => rm(dir, { recursive: true, force: true }));

for (const [name, error, title] of [
  ["a newer version's data", "NewerFilesDatabase", "Files Needs an Update"],
  ["no room for a backup", "NoRoomForFilesBackup", "Not Enough Disk Space"],
]) {
  test("a Trash action with " + name + " shows why", { skip: process.platform !== "linux" && "main.tsx runs on Linux" }, async () => {
    const bundle = join(dir, error + ".mjs");
    await build({
      entryPoints: [join(app, "src/main.tsx")],
      outfile: bundle,
      platform: "node",
      format: "esm",
      jsx: "automatic",
      bundle: true,
      plugins: [{
        name: "startup",
        setup(b) {
          b.onResolve({ filter: /./ }, ({ path, kind }) =>
            kind === "entry-point" ? undefined : { path, namespace: "stub" });
          b.onLoad({ filter: /.*/, namespace: "stub" }, () => ({
            contents: `
              const host = globalThis.__startup;
              // Each module stubbed here is a copy of this text, and main takes the two from different ones.
              export const NewerFilesDatabase = globalThis.__newer ??= class extends Error {};
              export const NoRoomForFilesBackup = globalThis.__noRoom ??= class extends Error {};
              export const openFilesDb = async () => { throw new ${error}(); };
              export const t = strings => strings[0];
              export const onLaunch = fn => { host.launch = fn; return () => {}; };
              export const onClosing = () => {};
              export const render = element => { host.element = element; };
              export const serveShowRequests = () => () => {};
              export const jsx = (type, props) => ({ type, props });
              export const jsxs = jsx;
              const nothing = () => {};
              export { nothing as startFiles, nothing as quit, nothing as Window, nothing as WindowFrame,
                nothing as EmptyState, nothing as Button, nothing as Tr, nothing as keepInDock, nothing as disks,
                nothing as filesFolder, nothing as desktopPeer, nothing as reportTrash, nothing as thumbnailStore, nothing as serveFileRequests, nothing as noAnswer };
            `,
          }));
        },
      }],
    });
    for (const action of ["open-trash", "empty-trash"]) {
      globalThis.__startup = {};
      await import(pathToFileURL(bundle).href + "?" + action);
      const host = globalThis.__startup;
      assert.equal(host.element, null);
      assert.equal(host.launch({ kind: "action", name: action }), undefined);
      assert.equal(host.element.props.children.props.children.props.title, title);
    }
  });
}
