import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, beforeEach, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build } from "esbuild";
import { act, createElement, StrictMode } from "react";

const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "settings-invitation-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "receive.mjs");
await build({
  stdin: {
    contents: `export { useDefaultApps } from "./useDefaultApps.ts";
      export { setLanguage } from "@rouge-kit/intl";
      export { render } from "@rouge-kit/react";`,
    resolveDir: join(app, "src"),
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  bundle: true,
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
});

// Deliver launches through Kit's real queue. No window, native module or preference writer.
let send;
const lists = [];
const reads = [];
beforeEach(() => {
  lists.length = reads.length = 0;
  setLanguage("en");
});

function nativeRow({ group, name, extensions, ...found }) {
  return { group, name: name ?? null, extensions, found: { kind: "apps", ...found } };
}

globalThis.__kitHost = {
  connect(receive) { send = receive; },
  apply() {},
  request(json) {
    assert.equal(JSON.parse(json).op, "language");
    return "null";
  },
  appsForKinds(kind) {
    const pending = Promise.withResolvers();
    if (kind === null) {
      lists.push(pending);
    } else {
      reads.push({
        kind,
        reject: pending.reject,
        resolve(answer) {
          if (answer.kind === "apps") pending.resolve({ kinds: [nativeRow(answer)] });
          else pending.resolve({ kinds: [], unavailable: answer.reason });
        },
      });
    }
    return pending.promise;
  },
  dropBytes() {},
};
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const { useDefaultApps, setLanguage, render } = await import(pathToFileURL(bundle).href);
const link = uri => send(JSON.stringify({ t: "launch", kind: "link", uri }));
const resolveList = rows => act(async () => lists.at(-1).resolve({ kinds: rows.map(nativeRow) }));
const page = "rouge-settings:apps.defaults";
const pdf = "application/pdf";
const browser = "x-scheme-handler/https";
const mail = "x-scheme-handler/mailto";
const appChoice = { id: "org.example.Reader", name: "Reader" };
const row = {
  kind: "apps", fileKind: pdf, group: "file", name: "PDF document", extensions: ["pdf"],
  apps: [appChoice], defaultId: undefined, defaultFrom: undefined, reason: "savedAppUnavailable",
};

test("first and later invitations select only local choices and keep Files' reasons and defaults", async () => {
  let current;
  const Read = () => {
    current = useDefaultApps("").detail;
    return null;
  };
  await act(async () => {
    render(createElement(Read));
    link(page + "?kind=application%2Fpdf&app=caller");
  });
  assert.equal(reads.length, 0);
  await resolveList([]);
  assert.deepEqual(current, { kind: "loading" });
  assert.equal(reads[0].kind, pdf);
  await act(async () => reads[0].resolve(row));
  assert.deepEqual(current, row);

  for (const choice of [
    { ...row, reason: "choicesUnreadable" },
    ...["person", "system", "onlyApp"].map(defaultFrom => ({ ...row, defaultId: appChoice.id, defaultFrom, reason: undefined })),
  ]) {
    await act(async () => link(page + "?kind=" + pdf));
    assert.deepEqual(current, { kind: "loading" });
    await act(async () => reads.at(-1).resolve(choice));
    assert.deepEqual(current, choice);
  }
  await act(async () => link("rouge-settings:accounts?kind=text/plain"));
  assert.equal(current.defaultFrom, "onlyApp");
  await act(async () => link(page + "?kind=text/" + "a".repeat(512)));
  assert.equal(current.defaultFrom, "onlyApp");
  assert.equal(reads.length, 5);

  await act(async () => link(page + "?kind=application/x-pdf"));
  assert.equal(reads.at(-1).kind, "application/x-pdf");
  const noHandlers = { ...row, apps: [], reason: "noDefault" };
  await act(async () => reads.at(-1).resolve(noHandlers));
  assert.deepEqual(current, noHandlers);

  await act(async () => link(page + "?kind=" + browser));
  const slow = reads.at(-1);
  assert.equal(slow.kind, browser);
  await act(async () => link(page + "?kind=" + browser));
  const latest = { ...noHandlers, fileKind: browser, group: "web", name: undefined, extensions: [] };
  await act(async () => reads.at(-1).resolve(latest));
  await act(async () => slow.resolve({ kind: "unknownKind" }));
  assert.deepEqual(current, latest);

  for (const reason of ["sandboxed", "timedOut"]) {
    await act(async () => link(page + "?kind=" + mail));
    await act(async () => reads.at(-1).resolve({ kind: "unavailable", reason }));
    assert.deepEqual(current, { kind: "unavailable", reason });
  }
  await act(async () => link(page + "?kind=" + pdf));
  const delayed = reads.at(-1);
  await act(async () => link(page + "?kind=" + mail));
  assert.equal(reads.at(-1).kind, mail);
  const mailRow = { ...noHandlers, fileKind: mail, group: "mail", name: undefined, extensions: [] };
  await act(async () => reads.at(-1).resolve(mailRow));
  await act(async () => delayed.resolve({ kind: "unavailable", reason: "timedOut" }));
  assert.deepEqual(current, mailRow);

  for (const kind of ["unknown/caller", "x-scheme-handler/http"]) {
    await act(async () => link(page + "?kind=" + kind));
    assert.equal(reads.at(-1).kind, kind);
    await act(async () => reads.at(-1).resolve({ kind: "unknownKind" }));
    assert.deepEqual(current, { kind: "unknownKind" });
  }
  await act(async () => link(page + "?kind=" + pdf));
  await act(async () => reads.at(-1).reject(new Error("private")));
  assert.deepEqual(current, { kind: "failed" });

  await act(async () => link(page + "?kind=" + pdf));
  const beforePage = reads.length;
  for (const suffix of ["", "?kind=%ZZ", "?kind=x-scheme-handler/rouge-settings"]) {
    await act(async () => link(page + suffix));
    assert.deepEqual(current, { kind: "page" });
  }
  await act(async () => reads.at(-1).resolve(row));
  assert.deepEqual(current, { kind: "page" });
  assert.equal(reads.length, beforePage);
  await act(async () => link(page + "?kind=" + pdf));
  await act(async () => render(null));
  await act(async () => reads.at(-1).resolve(row));
  assert.deepEqual(current, { kind: "loading" });
});

test("only a missing invited detail needs a lookup, scoped to its selection and list", async () => {
  const { kind, ...listed } = row;
  const browserRow = { ...listed, fileKind: browser, group: "web", name: undefined, extensions: [] };
  const noViewer = { ...row, apps: [], reason: "noDefault" };
  const installed = { ...listed, defaultId: appChoice.id, defaultFrom: "onlyApp", reason: undefined };
  let current;
  const Read = ({ query }) => {
    current = useDefaultApps(query);
    return null;
  };
  const show = (query = "") => act(async () => render(createElement(Read, { query })));
  const invite = kind => act(async () => link(page + "?kind=" + kind));
  const refresh = async rows => {
    await act(async () => current.refresh());
    await resolveList(rows);
  };

  await show();
  await resolveList([browserRow]);
  await invite("application/x-pdf");
  assert.equal(reads[0].kind, "application/x-pdf");
  await act(async () => reads[0].resolve(noViewer));
  assert.deepEqual(current.detail, noViewer);
  assert.deepEqual(current.list.kinds, [browserRow]);
  for (const query of [".pdf", "pdf", "browser", ""]) {
    await show(query);
    assert.deepEqual(current.detail, noViewer);
    assert.deepEqual(current.list.kinds, query.includes("pdf") ? [] : [browserRow]);
  }
  assert.equal(reads.length, 1);

  // Refresh the unlisted canonical type once. Installation wins even if
  // that read is still in flight, and a filter never hides the detail.
  await refresh([browserRow]);
  assert.equal(reads[1].kind, pdf);
  assert.equal(current.detail.kind, "loading");
  await refresh([browserRow, installed]);
  await act(async () => reads[1].resolve({ kind: "unavailable", reason: "timedOut" }));
  await show("browser");
  assert.deepEqual(current.detail, { kind, ...installed });
  assert.deepEqual(current.list.kinds, [browserRow]);
  await invite(pdf);
  assert.deepEqual(current.detail, { kind, ...installed });
  assert.equal(reads.length, 2);

  await refresh([browserRow]);
  assert.equal(current.detail.kind, "loading");
  await act(async () => current.select(browser));
  await act(async () => reads[2].resolve(noViewer));
  assert.deepEqual(current.detail, { kind, ...browserRow });

  await invite(pdf);
  await act(async () => current.select(undefined));
  await act(async () => reads[3].resolve(noViewer));
  assert.equal(current.detail, undefined);
  await refresh([browserRow]);
  assert.equal(reads.length, 4);

  await invite(pdf);
  await refresh([browserRow]);
  await act(async () => reads[4].resolve(noViewer));
  assert.equal(current.detail.kind, "loading");
  await act(async () => reads[5].resolve({ kind: "unknownKind" }));
  assert.deepEqual(current.detail, { kind: "unknownKind" });

  await invite(pdf);
  await invite(browser);
  await act(async () => reads[6].reject(new Error("retired")));
  assert.deepEqual(current.detail, { kind, ...browserRow });
  assert.equal(reads.length, 7);

  // A raw alias cannot choose a list row. Once Kit resolves it, the
  // canonical row belongs to this list, even through a hidden selection.
  await refresh([installed, browserRow]);
  await show("browser");
  await invite("application/x-pdf");
  assert.equal(current.detail.kind, "loading");
  await act(async () => reads[7].resolve(noViewer));
  assert.deepEqual(current.detail, { kind, ...installed });
  assert.deepEqual(current.list.kinds, [browserRow]);
  assert.equal(reads.length, 8);
  await act(async () => render(null));
});

test("refresh keeps the intent through failure and coalesces pending reads, including repeated mount effects", async () => {
  const { kind, ...listed } = row;
  const installed = { ...listed, defaultId: appChoice.id, defaultFrom: "person", reason: undefined };
  const browserRow = { ...listed, fileKind: browser, group: "web", name: undefined, extensions: [] };
  const mailRow = { ...browserRow, fileKind: mail, group: "mail" };
  let current;
  const Read = ({ query }) => {
    current = useDefaultApps(query);
    if (current.list.kind !== "kinds") {
      assert.equal(current.list.kinds, undefined);
      assert.equal(current.detail, undefined);
    }
    return null;
  };
  const show = (query = "") => act(async () => render(createElement(StrictMode, null, createElement(Read, { query }))));
  const refresh = () => act(async () => current.refresh());
  const invite = type => act(async () => link(page + "?kind=" + type));
  const unavailable = reason => act(async () => lists.at(-1).resolve({ kinds: [], unavailable: reason }));

  await show();
  await invite(pdf);
  await refresh();
  await refresh();
  await show(".pdf");
  assert.equal(lists.length, 1);
  assert.equal(reads.length, 0);
  await unavailable("timedOut");
  assert.deepEqual(current.list, { kind: "unavailable", reason: "timedOut" });
  await refresh();
  await resolveList([installed]);
  assert.deepEqual(current.detail, { kind, ...installed });

  await refresh();
  assert.equal(current.list.kind, "loading");
  await refresh();
  assert.equal(lists.length, 3);
  await unavailable("sandboxed");
  assert.deepEqual(current.list, { kind: "unavailable", reason: "sandboxed" });
  await refresh();
  await act(async () => lists.at(-1).reject(new Error("private")));
  assert.deepEqual(current.list, { kind: "failed" });
  await refresh();
  await resolveList([listed]);
  assert.equal(current.detail.reason, "savedAppUnavailable");
  await act(async () => current.select(pdf));
  await refresh();
  await unavailable("timedOut");
  await refresh();
  await resolveList([{ ...listed, reason: "choicesUnreadable" }]);
  assert.equal(current.detail.reason, "choicesUnreadable");
  assert.equal(lists.length, 7);

  await refresh();
  await invite("application/x-pdf");
  await invite(mail);
  await resolveList([browserRow, mailRow]);
  assert.equal(current.detail.fileKind, mail);
  await show("browser");
  assert.deepEqual(current.list.kinds, [browserRow]);
  await act(async () => setLanguage("pseudo-long"));
  await show("Måîļ");
  assert.deepEqual(current.list.kinds, [mailRow]);
  await act(async () => setLanguage("en"));
  assert.equal(lists.length, 8);
  assert.equal(reads.length, 0);

  // Neither a previous detail nor a pending list may restore the selection
  // after leaving. A fresh mount must not inherit either answer.
  await invite(pdf);
  assert.equal(reads.length, 1);
  await refresh();
  await act(async () => reads[0].resolve(row));
  await act(async () => current.select(undefined));
  await resolveList([installed]);
  assert.equal(current.detail, undefined);
  await refresh();
  const retired = lists.at(-1);
  await act(async () => render(null));
  await show();
  await resolveList([]);
  await act(async () => retired.resolve({ kinds: [nativeRow(installed)] }));
  assert.deepEqual(current.list, { kind: "kinds", kinds: [] });
  assert.equal(current.detail, undefined);
  assert.equal(lists.length, 11);
  await act(async () => render(null));
});

test("an older host without the reader fails cleanly and the invitation survives retry", async () => {
  let current;
  const Read = () => {
    current = useDefaultApps("");
    return null;
  };
  const host = globalThis.__kitHost;
  const reader = host.appsForKinds;
  host.appsForKinds = undefined;
  try {
    await act(async () => {
      render(createElement(Read));
      link(page + "?kind=" + pdf);
    });
    assert.deepEqual(current.list, { kind: "failed" });
    assert.equal(current.detail, undefined);
  } finally {
    host.appsForKinds = reader;
  }
  await act(async () => current.refresh());
  await resolveList([row]);
  assert.deepEqual(current.detail, row);
  assert.equal(lists.length, 1);
  assert.equal(reads.length, 0);
  await act(async () => render(null));
});

test("a page invitation waits for a successful list and can be retired before retry", async () => {
  let current;
  const Read = () => {
    current = useDefaultApps("");
    return null;
  };
  await act(async () => {
    render(createElement(Read));
    link(page);
  });
  assert.equal(current.list.kind, "loading");
  assert.equal(current.detail, undefined);
  await act(async () => lists[0].resolve({ kinds: [], unavailable: "timedOut" }));
  assert.equal(current.detail, undefined);
  await act(async () => link(page));
  assert.equal(current.detail, undefined);
  await act(async () => current.refresh());
  assert.equal(current.detail, undefined);
  await resolveList([]);
  assert.deepEqual(current.detail, { kind: "page" });

  await act(async () => current.refresh());
  assert.equal(current.detail, undefined);
  await act(async () => current.select(undefined));
  await resolveList([row]);
  assert.equal(current.detail, undefined);
  assert.equal(lists.length, 3);
  assert.equal(reads.length, 0);
  await act(async () => render(null));
});
