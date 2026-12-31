import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { pathToFileURL } from "node:url";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { build } from "esbuild";
import { createElement } from "react";
import { act, create } from "react-test-renderer";

const app = join(import.meta.dirname, "..");
const scratch = join(app, "../../build");
await mkdir(scratch, { recursive: true });
const dir = await mkdtemp(join(scratch, "store-access-page-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "page.mjs");
await build({
  stdin: {
    contents: `export { ProductAccess } from "./src/productAccess.tsx";
      export { useAppAccess } from "./src/useAppAccess.ts";
      export { appsService } from "@rouge-kit/system";
      export { Button } from "@rouge-kit/components";`,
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
const { ProductAccess, useAppAccess, appsService, Button } = await import(pathToFileURL(bundle).href);
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const id = "org.example.Studio";
const offer = { id, source: "store", branch: "beta", commit: "next", can: "yes", disk: 40, download: 12, brings: [] };
const copy = { id, source: "previous", branch: "stable", commit: "old", place: "account" };
const empty = { gets: [], refused: [] };

// Exercise both Kit's decoder and the real summary used by the page.
async function render(t, { look, installed, page }) {
  const selection = { id, offer: look && offer, installed: installed && copy };
  const call = async method => ({
    kind: "done",
    value: method.read(method === appsService.look ? { ...offer, ...look } : { ...copy, ...installed }),
  });
  function Screen() {
    const { offered, installed: access } = useAppAccess(selection, call);
    return createElement(ProductAccess, {
      page: look || installed ? { selection, installed: selection.installed, offered, access } : page,
    });
  }
  let tree;
  await act(async () => { tree = create(createElement(Screen)); });
  t.after(() => act(() => tree.unmount()));
  return {
    text: () => tree.root.findAllByType("text").map(node => node.children.join("")).join("\n"),
    toggle: () => act(() => tree.root.findByType(Button).props.onPress()),
  };
}

test("a partially refused offer and an installed account grant stay separate", async t => {
  const graphics = { kind: "device", name: "dri" };
  const all = { kind: "device", name: "all" };
  const card = await render(t, {
    look: { permissions: {
      gets: [{ what: graphics, from: "app", asked: true }],
      refused: [{ what: all, part: [graphics] }, { what: { kind: "folder", name: "home", level: "write" }, part: [] }],
    } },
    installed: { first_start: false, access: { gets: [{ what: all, from: "account", asked: true }], refused: [] } },
  });
  const [proposed, current] = card.text().split("Current Access");
  assert.match(proposed, /Permission Requests.*store.*beta.*Partially Allowed.*All devices.*Graphics.*Request Refused.*Home folder.*Read and write/s);
  assert.match(current, /previous.*stable.*All devices.*Account setting/s);
  assert.doesNotMatch(current, /Refused|Graphics|Home folder/);
  await card.toggle();
  assert.match(card.text(), /Build next.*device · dri.*folder · home · write.*Current Access.*Build old/s);
});

test("withheld answers leave installed access unavailable while the offer can still be reviewed", async t => {
  const card = await render(t, {
    look: { permissions: { gets: [{ what: { kind: "share", name: "network" }, from: "app", asked: true }], refused: [] } },
    installed: {
      first_start_missing: "not-for-you", asks: ["files"],
      access: {
        gets: [{ what: { kind: "folder", name: "xdg-config/gtk-3.0/gtk.css", level: "read" }, from: "image", asked: false }],
        refused: [{ what: { kind: "folder", name: "home", level: "write" }, part: [] }],
      },
    },
  });
  for (const isExpanded of [false, true]) {
    if (isExpanded) {
      await card.toggle();
    }
    const [proposed, current] = card.text().split("Current Access");
    assert.match(proposed, /Permission Requests.*store.*beta.*Network/s);
    assert.match(current, /Installed from previous · stable.*Permission information is unavailable/s);
    assert.doesNotMatch(current, /without asking|Shared appearance|gtk.css|Request Refused|Home folder|you’ll be asked/);
  }
  assert.match(card.text(), /Build next.*Current Access.*Build old/s);
});

test("system defaults stay visible even with no requests, and details restore the shared styles", async t => {
  const css = ["3.0", "4.0"].map(version => ({
    what: { kind: "folder", name: `xdg-config/gtk-${version}/gtk.css`, level: "read" }, from: "image", asked: false,
  }));
  const folder = { what: { kind: "folder", name: "~/user", level: "write" }, from: "image", asked: false };
  const card = await render(t, { look: { permissions: { gets: [...css, folder], refused: [] } } });
  assert.match(card.text(), /no permission requests.*~\/user.*System default/s);
  assert.doesNotMatch(card.text(), /No access|gtk.css|Current Access/);
  await card.toggle();
  assert.match(card.text(), /gtk-3.0\/gtk.css.*gtk-4.0\/gtk.css/s);
  await card.toggle();
  assert.doesNotMatch(card.text(), /gtk.css/);
});

test("a new permission keeps its name, level and alternative conditions", async t => {
  const what = { kind: "future", name: "some\nright", level: "custom", only_if: ["a", "!b"] };
  const card = await render(t, { look: { permissions: { gets: [{ what, from: "future", asked: true }], refused: [] } } });
  assert.match(card.text(), /Unrecognized permission.*some�right.*custom.*a or !b.*Origin unknown/s);
  assert.doesNotMatch(card.text(), /no permission requests/);
});

test("a request covered by a system default and conditional audio are not treated as first-start questions", async t => {
  const gets = [
    { what: { kind: "folder", name: "~/user", level: "write" }, from: "image", asked: true },
    { what: { kind: "socket", name: "pulseaudio", only_if: ["has-wayland"] }, from: "app", asked: true },
  ];
  const card = await render(t, { installed: { access: { gets, refused: [] }, first_start: true, asks: [] } });
  assert.match(card.text(), /Read and write.*System default · Includes requested access.*Audio.*Only when Wayland is available/s);
  assert.doesNotMatch(card.text(), /no permission requests|microphone|record|you’ll be asked/i);
  await card.toggle();
  assert.match(card.text(), /has-wayland.*socket · pulseaudio/s);
});

test("a prompt needs both a pending first start and a declared question, independent of access", async t => {
  const card = await render(t, {
    look: { permissions: empty },
    installed: { first_start: true, asks: ["notifications", "files"], access_missing: "rules-not-readable" },
  });
  assert.match(card.text(), /No access without asking.*Current Access.*rules couldn’t be read.*notifications and files/s);
  for (const fields of [{ first_start: true, asks: [] }, { first_start: false, asks: ["files"] }, { first_start: true }]) {
    const current = await render(t, { installed: { ...fields, access: empty } });
    assert.match(current.text(), /Current Access.*no permission requests/s);
    assert.doesNotMatch(current.text(), /Permission Requests|you’ll be asked/);
  }
  const unknown = await render(t, { installed: { asks: ["files"], access: empty } });
  assert.match(unknown.text(), /Current Access.*unavailable/s);
  assert.doesNotMatch(unknown.text(), /you’ll be asked|no permission requests/);
});

test("Software describes identity checks only as a pending question for the installed app", async t => {
  const installed = { access: empty, asks: ["files", "reauthentication"] };
  const pending = await render(t, { installed: { ...installed, first_start: true } });
  assert.match(pending.text(), /No access without asking.*you’ll be asked about files and letting the computer confirm it’s you\./s);
  assert.doesNotMatch(pending.text(), /reauthentication/);
  const answered = await render(t, { installed: { ...installed, first_start: false } });
  assert.doesNotMatch(answered.text(), /you’ll be asked|reauthentication|confirm it’s you/);
});

test("unavailable or deferred permission reports never become an empty list", async t => {
  const selection = { id, offer };
  for (const [page, expected] of [
    [undefined, /Checking permissions/],
    [{ selection, offered: { kind: "loading" } }, /Checking permissions/],
    [{ selection, isLookDeferred: true }, /Reload.*online/],
    [{ selection, source: { isOn: false } }, /turned off/],
    [{ selection, offered: { kind: "changed" } }, /app changed/],
    [{ selection, offered: { kind: "unknown" } }, /complete permission report/],
    [{ selection, offered: { kind: "notSent" } }, /unavailable/],
    [{ selection, offered: { kind: "failed", error: "internal details" } }, /unavailable/],
    [{ selection, offered: { kind: "failed", error: "com.rougeos.Apps.Offline" } }, /Connect to the internet/],
  ]) {
    const card = await render(t, { page });
    assert.match(card.text(), expected);
    assert.doesNotMatch(card.text(), /no permission requests|No access|internal details/);
  }
  const missing = await render(t, { look: { permissions_missing: "not-given" }, installed: {} });
  assert.match(missing.text(), /source didn’t supply.*Current Access.*unavailable/s);
  assert.doesNotMatch(missing.text(), /no permission requests|No access/);
});
