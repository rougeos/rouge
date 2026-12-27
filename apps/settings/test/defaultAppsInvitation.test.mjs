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

// Kit's real queue, readers and writer with a controlled host. No window or real preferences.
let send;
const lists = [];
const reads = [];
const writes = [];
beforeEach(() => {
  lists.length = reads.length = writes.length = 0;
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
  saveDefaultApp(fileKind, appId) {
    const pending = Promise.withResolvers();
    writes.push({ fileKind, appId, ...pending });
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

  // A newer alias answer lost the old viewer. Recheck the full list,
  // keeping the canonical invitation even if the type is now absent.
  await refresh([installed, browserRow]);
  await show("browser");
  await invite("application/x-pdf");
  assert.equal(current.detail.kind, "loading");
  await act(async () => reads[7].resolve(noViewer));
  assert.equal(current.list.kind, "loading");
  assert.equal(current.detail, undefined);
  assert.equal(current.save, undefined);
  await resolveList([browserRow]);
  assert.equal(reads[8].kind, pdf);
  await act(async () => reads[8].resolve(noViewer));
  assert.deepEqual(current.detail, noViewer);
  assert.equal(current.save, undefined);
  assert.deepEqual(current.list.kinds, [browserRow]);
  assert.equal(reads.length, 9);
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

const only = { ...row, defaultFrom: "onlyApp", defaultId: appChoice.id, reason: undefined };
const web = { ...row, fileKind: browser, group: "web", name: undefined, extensions: [] };

async function choices(t, rows = [only, web]) {
  let current;
  function Read({ query }) {
    current = useDefaultApps(query);
    return null;
  }
  const show = (query = "") => act(async () => render(createElement(StrictMode, {}, createElement(Read, { query }))));
  await show();
  t.after(() => act(async () => render(null)));
  await resolveList(rows);
  return {
    get current() { return current; },
    show,
    select: kind => act(async () => current.select(kind)),
    invite: kind => act(async () => link(page + "?kind=" + kind + "&app=caller")),
    press: () => act(async () => current.save(appChoice.id)),
    refresh: () => act(async () => current.refresh()),
  };
}

test("a changed viewer behind the same id retires a hidden choice through a failed refresh", async t => {
  const s = await choices(t);
  await s.show("browser");
  await s.select(pdf);
  const stale = s.current.save;
  await s.invite("application/x-pdf");
  const changed = { ...only, apps: [{ ...appChoice, name: "System Reader" }] };
  await act(async () => reads[0].resolve(changed));
  assert.equal(s.current.list.kind, "loading");
  assert.equal(s.current.detail, undefined);
  assert.equal(s.current.save, undefined);
  await s.refresh();
  assert.equal(lists.length, 2);
  await act(async () => lists[1].reject(new Error("unreadable")));
  assert.equal(s.current.list.kind, "failed");
  assert.equal(s.current.detail, undefined);
  assert.equal(s.current.save, undefined);
  await s.refresh();
  await resolveList([changed, web]);
  assert.deepEqual(s.current.list.kinds.map(r => r.fileKind), [browser]);
  assert.deepEqual(s.current.detail, changed);
  assert.equal(reads.length, 1);
  assert.equal(lists.length, 3);
  await act(async () => stale(appChoice.id));
  assert.equal(writes.length, 0);
  await s.press();
  assert.equal(writes.length, 1);
  assert.equal(writes[0].fileKind, pdf);
  await act(async () => writes[0].resolve({ kind: "saved", didOthersChange: false }));
  await resolveList([{ ...changed, defaultFrom: "person" }, web]);
  assert.equal(s.current.detail.defaultFrom, "person");
});

test("an alias with the same choices needs no refresh, a changed default needs one", async t => {
  const apps = [appChoice, { id: "org.example.Second", name: "Second" }];
  const original = { ...only, apps, defaultFrom: "system" };
  const s = await choices(t, [original, web]);
  await s.invite("application/x-pdf");
  await act(async () => reads[0].resolve({ ...original, apps: [...apps].reverse() }));
  assert.deepEqual(s.current.detail, original);
  assert.equal(lists.length, 1);
  await s.invite("application/x-pdf");
  const chosen = { ...original, defaultFrom: "person" };
  await act(async () => reads[1].resolve(chosen));
  assert.equal(lists.length, 2);
  await s.invite(browser);
  await resolveList([chosen, web]);
  assert.deepEqual(s.current.detail, web);
  assert.equal(s.current.list.kinds.find(r => r.fileKind === pdf).defaultFrom, "person");
  assert.equal(reads.length, 2);
  assert.equal(writes.length, 0);
});

test("an alias refresh cannot confirm a pending save or displace its later reading", async t => {
  const s = await choices(t);
  await s.select(browser);
  await s.press();
  await s.invite("application/x-pdf");
  const changed = { ...only, apps: [{ id: "org.example.New", name: appChoice.name }], defaultId: "org.example.New" };
  await act(async () => reads[0].resolve(changed));
  assert.equal(lists.length, 2);
  assert.equal(s.current.saveBlocked, "saving");
  await act(async () => writes[0].resolve({ kind: "timedOut" }));
  assert.equal(lists.length, 3);
  await resolveList([changed, web]);
  await act(async () => lists[1].resolve({ kinds: [nativeRow(only)] }));
  assert.deepEqual(s.current.detail, changed);
  assert.equal(s.current.saveState, undefined);
  assert.equal(reads.length, 1);
  assert.equal(writes.length, 1);
});

test("only a current explicit choice can save, including a sole handler", async t => {
  const s = await choices(t);
  assert.equal(s.current.save, undefined);
  await s.invite(pdf);
  const first = s.current.save;
  await act(async () => {
    first("caller");
    s.current.select(browser);
    first(appChoice.id);
  });
  await s.select(pdf);
  await s.show("browser");
  await act(async () => first(appChoice.id));
  const old = s.current.save;
  await act(async () => {
    s.current.refresh();
    old(appChoice.id);
  });
  assert.equal(s.current.save, undefined);
  await resolveList([only, web]);
  await act(async () => old(appChoice.id));
  assert.equal(writes.length, 0);
  const press = s.current.save;
  await act(async () => {
    press(appChoice.id);
    press(appChoice.id);
  });
  assert.equal(writes.length, 1);
  assert.equal(writes[0].fileKind, pdf);
  assert.equal(writes[0].appId, appChoice.id);
  assert.equal(s.current.save, undefined);
  assert.equal(s.current.saveState.result.kind, "saving");
  assert.equal(s.current.detail.defaultFrom, "onlyApp");
  await act(async () => writes[0].resolve({ kind: "saved", didOthersChange: false }));
  assert.equal(s.current.detail, undefined);
  assert.deepEqual(s.current.saveState.result, { kind: "saved", didOthersChange: false });
  await resolveList([{ ...only, defaultFrom: "person" }, web]);
  assert.equal(s.current.detail.defaultFrom, "person");
  assert.equal(lists.length, 3);
  const retired = s.current.save;
  await act(async () => render(null));
  await act(async () => retired(appChoice.id));
  assert.equal(writes.length, 1);
});

test("a browser save is one HTTPS call and a read that ends before it cannot confirm it", async t => {
  const s = await choices(t);
  await s.select(browser);
  await s.press();
  await s.refresh();
  await resolveList([only, web]);
  assert.equal(s.current.save, undefined);
  assert.equal(s.current.detail.reason, "savedAppUnavailable");
  await act(async () => writes[0].resolve({ kind: "saved", didOthersChange: false }));
  assert.equal(lists.length, 3);
  assert.equal(s.current.list.kind, "loading");
  const chosen = { ...web, defaultId: appChoice.id, defaultFrom: "person", reason: undefined };
  await resolveList([only, chosen]);
  assert.deepEqual(s.current.detail, chosen);
  assert.deepEqual(writes.map(({ fileKind, appId }) => [fileKind, appId]), [[browser, appChoice.id]]);
});

for (const kind of ["saved", "failed"]) {
  test(`a ${kind} reply reports other changes and refreshes every kind without rewriting them`, async t => {
    const s = await choices(t);
    await s.select(pdf);
    await s.press();
    const result = { kind, didOthersChange: true };
    await act(async () => writes[0].resolve(result));
    assert.deepEqual(s.current.saveState, { fileKind: pdf, appId: appChoice.id, result });
    assert.equal(s.current.list.kind, "loading");
    assert.equal(lists.length, 2);
    const document = kind === "saved" ? { ...only, defaultFrom: "person" } : only;
    const changed = { ...web, defaultId: appChoice.id, defaultFrom: "person", reason: undefined };
    await resolveList([document, changed]);
    assert.deepEqual(s.current.detail, document);
    assert.deepEqual(s.current.saveState.result, result);
    await s.select(browser);
    assert.deepEqual(s.current.detail, changed);
    assert.equal(s.current.saveState, undefined);
    assert.equal(reads.length, 0);
    assert.deepEqual(writes.map(({ fileKind, appId }) => [fileKind, appId]), [[pdf, appChoice.id]]);
  });
}

test("a late write refreshes the new selection without reviving its old visit or an older list", async t => {
  const s = await choices(t);
  await s.select(pdf);
  await s.press();
  await s.select(browser);
  assert.equal(s.current.saveState, undefined);
  assert.equal(s.current.save, undefined);
  await s.refresh();
  const earlier = lists.at(-1);
  await act(async () => writes[0].resolve({ kind: "failed", didOthersChange: true }));
  assert.equal(lists.length, 3);
  const changed = { ...web, defaultId: appChoice.id, defaultFrom: "person", reason: undefined };
  await resolveList([changed]);
  await act(async () => earlier.resolve({ kinds: [nativeRow(only)] }));
  assert.deepEqual(s.current.detail, changed);
  assert.equal(s.current.saveState, undefined);
  await s.press();
  await s.invite("application/x-pdf");
  assert.equal(reads.length, 1);
  await act(async () => writes[1].resolve({ kind: "saved", didOthersChange: true }));
  await resolveList([web]);
  assert.equal(reads.length, 2);
  await act(async () => reads[0].resolve({ kind: "unknownKind" }));
  assert.equal(s.current.detail.kind, "loading");
  await act(async () => reads[1].resolve(row));
  assert.deepEqual(s.current.detail, row);
  assert.equal(s.current.saveState, undefined);
  await s.press();
  assert.equal(writes[2].fileKind, pdf);
  await s.select(undefined);
  await act(async () => writes[2].resolve({ kind: "timedOut" }));
  await resolveList([web, only]);
  assert.equal(s.current.detail, undefined);
  assert.equal(s.current.saveState, undefined);
  assert.equal(writes.length, 3);
});

test("unsavable details and a writer that found unreadable preferences disable the choice", async t => {
  const s = await choices(t, [{ ...row, reason: "choicesUnreadable" }, web]);
  await s.select(browser);
  assert.equal(s.current.save, undefined);
  await s.select(pdf);
  assert.equal(s.current.save, undefined);
  await s.invite(mail);
  await act(async () => reads[0].resolve({ ...web, fileKind: mail, group: "mail", apps: [], reason: "noDefault" }));
  assert.equal(s.current.save, undefined);
  await s.invite("unknown/test");
  await act(async () => reads[1].resolve({ kind: "unknownKind" }));
  assert.equal(s.current.save, undefined);
  await s.refresh();
  await s.select(pdf);
  await resolveList([only]);
  assert.equal(writes.length, 0);
  await s.press();
  await act(async () => writes[0].resolve({ kind: "choicesUnreadable" }));
  await resolveList([only, web]);
  assert.equal(s.current.saveState.result.kind, "choicesUnreadable");
  assert.equal(s.current.save, undefined);
  await s.invite(browser);
  assert.equal(s.current.save, undefined);
  assert.equal(s.current.saveState, undefined);
  assert.equal(s.current.saveBlocked, "choicesUnreadable");
  await s.refresh();
  await resolveList([only, web]);
  assert.equal(s.current.detail.fileKind, browser);
  assert.equal(typeof s.current.save, "function");
  assert.equal(writes.length, 1);
});

for (const [answer, expected] of [
  ["appUnavailable", { kind: "appUnavailable" }],
  ["unknownKind", { kind: "unknownKind" }],
  ["failed", { kind: "failed", didOthersChange: false }],
  ["sandboxed", { kind: "unavailable", reason: "sandboxed" }],
  ["timedOut", { kind: "unavailable", reason: "timedOut" }],
  [undefined, { kind: "unknown" }],
]) {
  test(`a ${answer ?? "rejected"} save stays distinct from readback and never automatically repeats`, async t => {
    const s = await choices(t);
    await s.select(browser);
    await s.press();
    await act(async () => {
      if (answer) writes[0].resolve(answer === "failed" ? { kind: answer, didOthersChange: false } : { kind: answer });
      else writes[0].reject(new Error("private"));
    });
    assert.equal(lists.length, 2);
    assert.equal(s.current.save, undefined);
    assert.deepEqual(s.current.saveState, { fileKind: browser, appId: appChoice.id, result: expected });
    await act(async () => lists.at(-1).resolve({ kinds: [], unavailable: "timedOut" }));
    assert.equal(s.current.detail, undefined);
    assert.equal(s.current.save, undefined);
    await s.refresh();
    await resolveList([{ ...web, apps: [] }]);
    assert.deepEqual(s.current.saveState.result, expected);
    assert.equal(s.current.save, undefined);
    assert.equal(writes.length, 1);
  });
}

test("a removed handler cannot be chosen again from the refreshed list", async t => {
  const editor = { id: "org.example.Editor", name: "Editor" };
  const s = await choices(t, [{ ...only, apps: [appChoice, editor], defaultFrom: "system" }]);
  await s.select(pdf);
  const old = s.current.save;
  await act(async () => old(editor.id));
  assert.equal(writes[0].appId, editor.id);
  assert.equal(s.current.detail.defaultId, appChoice.id);
  await act(async () => writes[0].resolve({ kind: "appUnavailable" }));
  await resolveList([only]);
  assert.equal(s.current.saveState.result.kind, "appUnavailable");
  await act(async () => {
    old(editor.id);
    s.current.save(editor.id);
  });
  assert.equal(writes.length, 1);
  await s.press();
  assert.equal(writes[1].appId, appChoice.id);
  await act(async () => render(null));
  await act(async () => writes[1].resolve({ kind: "saved", didOthersChange: true }));
  assert.equal(lists.length, 2);
  assert.equal(writes.length, 2);
});
