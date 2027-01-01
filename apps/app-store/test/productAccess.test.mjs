import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { pathToFileURL } from "node:url";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { build } from "esbuild";
import { createElement } from "react";
import { act, create } from "react-test-renderer";
import lookReplies from "../../../os/tests/apps-service-answers/look.json" with { type: "json" };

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
      export { JobNotice } from "./src/jobNotice.tsx";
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
const { ProductAccess, JobNotice, useAppAccess, appsService, Button } = await import(pathToFileURL(bundle).href);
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
    buttons: () => tree.root.findAllByType(Button).length,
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
  assert.match(proposed, /Permission Requests.*store.*beta.*Partially Allowed.*All devices.*Graphics.*Request Refused.*Files folder.*Read and write/s);
  assert.match(current, /All devices.*Account setting/s);
  // The head of the page names an installed app's source; the branch is a detail.
  assert.doesNotMatch(current, /previous|stable|Refused|Graphics|Files folder/);
  await card.toggle();
  assert.match(card.text(), /Build next.*device · dri.*folder · home · write.*Current Access.*previous · stable.*Build old/s);
});

test("the recorded Look asks about personal files and refuses the session bus", async t => {
  const { asks, permissions } = lookReplies[0].parameters;
  const card = await render(t, { look: { asks, permissions } });
  assert.match(card.text(), /Shared appearance files · Read only.*Request Refused\nAccess the entire session bus/s);
  assert.doesNotMatch(card.text(), /Files folder/);
  await card.toggle();
  assert.match(card.text(), /Requested by the app\nFiles folder\nRead and write\nfolder · home · write/);
  assert.equal(card.text().match(/Request Refused/g)?.length, 1);
  assert.match(card.text(), /you’ll be asked about seeing and changing files in your folders\./);
});

test("Text Editor’s host request gives one files question and keeps unrelated folder refusals", async t => {
  const personal = ["host", "host-root", "~/files", "~/Projects", "xdg-pictures/Trips", "/run/media/disk"];
  const other = ["xdg-run/gvfs", "xdg-run/gvfsd", "xdg-config/example", "~/.hidden", "xdg-pictures-other", "/mnt-backup"];
  const refused = [...personal, ...other].map(name => ({ what: { kind: "folder", name, level: "read" }, part: [] }));
  const card = await render(t, { look: { asks: ["files"], permissions: { gets: [], refused } } });
  assert.doesNotMatch(card.text(), /Host files|host-root|Pictures|Projects/);
  for (const isExpanded of [false, true]) {
    if (isExpanded) {
      await card.toggle();
    }
    const text = card.text();
    assert.equal(text.match(/seeing and changing files in your folders/g)?.length, 1);
    assert.equal(text.match(/Request Refused/g)?.length, other.length);
    for (const name of other) {
      assert.ok(text.includes("Request Refused\nFiles — " + name + "\nRead only"), name);
    }
  }
  assert.match(card.text(), /Requested by the app\nHost files\nRead only\nfolder · host · read/);
});

test("pending questions belong to their build and preserve partial grants and an installed refusal", async t => {
  const home = { kind: "folder", name: "home", level: "write" };
  const read = { kind: "folder", name: "~/files", level: "read" };
  const card = await render(t, {
    look: { asks: ["notifications", "files", "reauthentication"], permissions: {
      gets: [{ what: read, from: "app", asked: true }],
      refused: [
        { what: home, part: [read] },
        { what: { kind: "session_name", name: "org.freedesktop.Notifications", level: "talk" }, part: [] },
        { what: { kind: "system_name", name: "org.freedesktop.PolicyKit1", level: "talk" }, part: [] },
        { what: { kind: "system_name", name: "org.freedesktop.Notifications", level: "talk" }, part: [] },
        { what: { kind: "session_name", name: "org.freedesktop.*", level: "own" }, part: [] },
      ],
    } },
    installed: { first_start: false, asks: ["files"], access: { gets: [], refused: [{ what: home, part: [] }] } },
  });
  const [proposed, current] = card.text().split("Current Access");
  assert.match(proposed, /Partially Allowed\nFiles folder.*Only the following access is allowed\nFiles — ~\/files\nRead only/s);
  assert.match(proposed, /Request Refused\nSystem bus — org.freedesktop.Notifications/);
  assert.match(proposed, /Request Refused\nSession bus — org\.freedesktop\.\*/);
  assert.equal(proposed.match(/Request Refused/g)?.length, 2);
  assert.match(proposed, /you’ll be asked about notifications, seeing and changing files in your folders, and letting the computer confirm it’s you\./);
  assert.match(current, /Request Refused\nFiles folder/);
  assert.doesNotMatch(current, /you’ll be asked/);
});

// The service's words for folders, as Look gives them.
const downloads = { name: "xdg-download", level: "write" };
const documents = { name: "xdg-documents", level: "read" };
const refusedHome = { gets: [], refused: [{ what: { kind: "folder", name: "home", level: "write" }, part: [] }] };
const decide = /You decide whether to allow this when you first open the app\./;

test("T2891 a product page names the folders that the offered build asks for", async t => {
  const one = await render(t, { look: { asks: ["files"], folders: [downloads], permissions: refusedHome } });
  assert.match(one.text(), /See and change files in Downloads\nYou decide whether to allow this/);
  assert.doesNotMatch(one.text(), /your folders|you’ll be asked|No access without asking|Package from/);

  const mixed = await render(t, { look: { asks: ["notifications", "files"], folders: [downloads, documents], permissions: refusedHome } });
  assert.match(mixed.text(), /See and change files in Downloads\nOnly see files in Documents/);
  assert.match(mixed.text(), /you’ll be asked about notifications\./);

  const many = await render(t, { look: { asks: ["files"], permissions: refusedHome, folders: [
    downloads, documents, { name: "xdg-pictures", level: "read" }, { name: "~/files/Projects", level: "read" },
  ] } });
  assert.match(many.text(), /Use files in 4 of your folders.*See and change: Downloads.*Only see: Documents, Pictures, and Projects/s);
  await many.toggle();
  assert.match(many.text(), /Package from store · beta/);
});

test("T2891 folders that Look can’t name, or doesn’t list, are all folders", async t => {
  for (const folders of [undefined, [{ name: downloads.name, level: "append" }]]) {
    const card = await render(t, { look: { asks: ["files"], ...(folders && { folders }), permissions: refusedHome } });
    assert.match(card.text(), /you’ll be asked about seeing and changing files in your folders\./);
    assert.doesNotMatch(card.text(), /Downloads/);
    assert.doesNotMatch(card.text(), decide);
  }
});

test("T2891 an app that asks about no folder gets no folder words, and an installed copy’s grant is no request", async t => {
  const disks = await render(t, { look: { asks: [], permissions: { gets: [], refused: [
    { what: { kind: "folder", name: "/run/media", level: "write" }, part: [] },
  ] } } });
  assert.doesNotMatch(disks.text(), /You decide|in your folders|See and change/);
  const installed = await render(t, { installed: { asks: ["files"], folders: [downloads], first_start: false, access: empty } });
  assert.doesNotMatch(installed.text(), /Downloads|You decide/);
});

test("an empty or unavailable Look question list leaves refusals in place", async t => {
  const { permissions } = lookReplies[0].parameters;
  for (const fields of [{ asks: [] }, {}, { asks_missing: "not-readable" }, { asks_missing: "not-given" }]) {
    const card = await render(t, { look: { ...fields, permissions } });
    assert.match(card.text(), /Request Refused\nFiles folder/);
    assert.doesNotMatch(card.text(), /you’ll be asked/);
  }
});

test("Look questions survive a missing report but never a changed offer", async t => {
  const look = { asks: ["files"], permissions_missing: "rules-not-readable" };
  const proposed = await render(t, { look });
  assert.match(proposed.text(), /rules couldn’t be read.*you’ll be asked about seeing and changing files in your folders/s);
  const changed = await render(t, { look: { ...look, commit: "replacement" } });
  assert.match(changed.text(), /app changed/);
  assert.doesNotMatch(changed.text(), /you’ll be asked|rules couldn’t be read/);
});

test("without the person’s answers, what an installed app asks for is shown as a request, never as current access", async t => {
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
    const [proposed, installed] = card.text().split("\nPermissions\n");
    assert.match(proposed, /Permission Requests.*store.*beta.*Network/s);
    assert.match(installed, /without asking.*It asks you first before it uses: files in your folders\./s);
    assert.doesNotMatch(installed, /unavailable|Request Refused|you’ll be asked|Settings/);
  }
  // Refused here only because nobody was asked: it is listed in the details as a request.
  assert.match(card.text(), /Requested by the app\nFiles folder/);
  assert.doesNotMatch(card.text(), /Current Access/);
});

test("system defaults stay visible even with no requests, and details restore the shared styles", async t => {
  const css = ["3.0", "4.0"].map(version => ({
    what: { kind: "folder", name: `xdg-config/gtk-${version}/gtk.css`, level: "read" }, from: "image", asked: false,
  }));
  const folder = { what: { kind: "folder", name: "~/files", level: "write" }, from: "image", asked: false };
  const card = await render(t, { look: { permissions: { gets: [...css, folder], refused: [] } } });
  assert.match(card.text(), /no permission requests.*~\/files.*System default/s);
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
    { what: { kind: "folder", name: "~/files", level: "write" }, from: "image", asked: true },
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
  assert.match(unknown.text(), /Permissions.*This app has no access without asking you\..*It asks you first before it uses/s);
  assert.doesNotMatch(unknown.text(), /you’ll be asked|Current Access/);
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
  assert.match(missing.text(), /source didn’t supply.*\nPermissions\n.*unavailable/s);
  assert.doesNotMatch(missing.text(), /no permission requests|No access/);
});

test("T851 an install or update that found no room says so", async t => {
  const controller = { request: { reply: { kind: "done" } }, job: { step: "failed", error: "NoRoom" } };
  let tree;
  await act(async () => { tree = create(createElement(JobNotice, { controller, isStillOpen: false })); });
  t.after(() => act(() => tree.unmount()));
  assert.match(JSON.stringify(tree.toJSON()), /There isn’t enough space on the disk\. Free up space, then try again\./);
});

test("T851 a removal says that the app is still open only when it is", async t => {
  const controller = { request: { reply: { kind: "done" } }, job: { step: "done", kind: "remove" } };
  let tree;
  await act(async () => { tree = create(createElement(JobNotice, { controller, isStillOpen: true })); });
  t.after(() => act(() => tree.unmount()));
  assert.match(JSON.stringify(tree.toJSON()), /App removed\. It’s still open and goes away when you close it\./);
  await act(() => tree.update(createElement(JobNotice, { controller, isStillOpen: false })));
  assert.match(JSON.stringify(tree.toJSON()), /"App removed\."/);
});

// The service's answer to Software as it sends it: what the build gets, and no word of the person's.
test("T3053 an installed app says what it asks for, though Software is not told the answers", async t => {
  const network = { kind: "share", name: "network" };
  const dri = { kind: "device", name: "dri" };
  const card = await render(t, {
    installed: {
      first_start_missing: "not-for-you", asks: ["files", "camera", "microphone", "notifications", "reauthentication"],
      access: {
        gets: [{ what: network, from: "app", asked: true }, { what: dri, from: "app", asked: true }],
        refused: [{ what: { kind: "folder", name: "home", level: "write" }, part: [] }, { what: { kind: "device", name: "all" }, part: [dri] }],
      },
    },
  });
  const short = card.text();
  // The camera is not a thing the image asks about, so the sentence does not promise it.
  assert.match(short, /^Permissions\nThis version has.*It asks you first before it uses: files in your folders, the microphone, notifications, the computer’s check that it’s you\./s);
  assert.match(short, /microphone and confirming it’s you is in Settings, under App Permissions\./);
  assert.doesNotMatch(short, /unavailable|Installed from|camera|Partially|All devices|Request Refused/);
  assert.equal(short.match(/Graphics/g).length, 1);
  await card.toggle();
  assert.match(card.text(), /Installed from previous · stable.*Partially Allowed.*All devices.*Graphics/s);
});

test("T3053 an installed app with nothing to list says it in one line and opens no details", async t => {
  const nothing = await render(t, { installed: { first_start_missing: "not-for-you", asks: [], access: empty } });
  assert.equal(nothing.text(), "Permissions\nThis app has no access without asking you.");
  assert.equal(nothing.buttons(), 0);
  const unread = await render(t, {
    installed: { first_start_missing: "not-for-you", asks_missing: "not-readable", access_missing: "not-readable" },
  });
  assert.equal(unread.text(), "Permissions\nThe package’s permissions couldn’t be read.");
  assert.equal(unread.buttons(), 0);
});
