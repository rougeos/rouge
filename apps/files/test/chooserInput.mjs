// Model only the native end. Kit routes generated events to real Window
// children, and the desktop adapter asks the public guard inside the press.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build } from "esbuild";
import { act, createElement as h } from "react";

const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "files-input-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "chooser.mjs");
await build({
  stdin: {
    contents: `
      export { LiveDb } from "@rouge-kit/live-query";
      export { FilesWindows } from "./src/windowState.ts";
      export { FilesWindowContext, useWindowState } from "./src/useWindowState.ts";
      export { FolderCacheContext, useFolder } from "./src/useFolder.ts";
      export { useTransferSelection } from "./src/useTransferSelection.ts";
      export { fileRequests, fileRequestServer } from "./src/fileRequests.ts";
      export { render, Window } from "@rouge-kit/react";
    `,
    resolveDir: app,
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  bundle: true,
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
});
const views = await import(pathToFileURL(bundle).href);
const { render, Window } = views;
export const {
  fileRequests, fileRequestServer, LiveDb, FilesWindows, FilesWindowContext, useWindowState,
  FolderCacheContext, useFolder, useTransferSelection,
} = views;

let send;
const recording = {
  connect(receive) { send = event => receive(JSON.stringify(event)); },
  apply() {},
  request() { return "null"; },
  dropBytes() {},
};

export async function chooserWindows(...views) {
  const mounts = views.map(() => Promise.withResolvers());
  const windows = views.map((view, i) => {
    let action;
    function invoke() { action(); }
    return h(Window, { key: view.windowKey, id: view.id, onShown: view.presented, onClose: view.dialog.cancel },
      h("view", {
        onPress: invoke, onDoublePress: invoke, onSubmit: invoke,
        onKeyDown: e => e.key === "Escape" ? view.dialog.cancel() : invoke(),
        accessibleActions: [{ name: "Open", onInvoke: invoke }],
        ref(node) {
          if (!node) return;
          const root = node.parent.id;
          function input(run, t = "press", early) {
            let result;
            action = () => { action = undefined; result = run(); };
            send({ t, root, id: node.id, key: "Enter", n: 0, seq: 1, v: "", early });
            assert.equal(action, undefined, "Kit did not route the input");
            return result;
          }
          mounts[i].resolve({
            root, input,
            escape: () => send({ t: "keydown", root, id: node.id, key: "Escape", early: "focus" }),
            shown: () => send({ t: "windowshown", root, ms: 1, shown: "display" }),
            confirm: (...args) => input(() => view.dialog.confirm(...args)),
          });
        },
      }));
  });
  function mount() {
    const previous = globalThis.__kitHost;
    try {
      globalThis.__kitHost = recording;
      render(windows);
    } finally {
      globalThis.__kitHost = previous;
    }
  }
  if (globalThis.IS_REACT_ACT_ENVIRONMENT) await act(mount);
  else mount();
  return Promise.all(mounts.map(mount => mount.promise));
}
