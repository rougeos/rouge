// The link to a page of Settings: what the helper writes, Settings reads back, and text that anybody
// may have written. Runs anywhere. That it goes to Settings and to no other app is checked in Rust
// (crates/core/src/apps.rs), and in real processes in openFile.test.mjs.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { openSettings, readSettingsLink } from "../src/index.ts";
import { BUILT_SETTINGS_PAGES, PAGES, settingsLink } from "../src/settingsLink.ts";

const page = "apps.defaults";

test("a link reads back as what it was written from", () => {
  assert.equal(settingsLink({ page }), "rouge-settings:apps.defaults");
  assert.equal(settingsLink({ page, kind: "application/pdf" }), "rouge-settings:apps.defaults?kind=application/pdf");
  assert.deepEqual(readSettingsLink(settingsLink({ page })), { page });
  for (const other of ["battery", "sound", "wifi", "bluetooth", "keyboard", "storage", "account", "environments"]) {
    assert.equal(settingsLink({ page: other }), `rouge-settings:${other}`);
    assert.deepEqual(readSettingsLink(`rouge-settings:${other}`), { page: other });
  }
  // Every character a kind may have: some of them end a query, or are a space in one.
  for (const kind of ["application/pdf", "x-scheme-handler/https", "image/svg+xml", "a/b!#$&^_.+-c", "A/B"]) {
    const link = settingsLink({ page, kind });
    assert.match(link, /^[!-~]+$/);
    assert.deepEqual(readSettingsLink(link), { page, kind }, link);
  }
});

test("the pages Settings has now are pages that an app may open", () => {
  assert.deepEqual(BUILT_SETTINGS_PAGES.filter((built) => !PAGES.includes(built)), []);
});

test("a page or a kind that is none is a mistake in the code", () => {
  for (const to of [{ page: "apps" }, { page: "" }, { page: "toString" }, {}]) {
    assert.throws(() => settingsLink(to), /expected a page of Settings/, JSON.stringify(to));
  }
  for (const kind of ["", "pdf", "image/*", "a/b/c", "a/ b", "a/b\n", ".a/b", "x-scheme-handler/rouge-settings", "X-Scheme-Handler/Rouge-Settings", `a/${"b".repeat(128)}`]) {
    assert.throws(() => settingsLink({ page, kind }), /expected a kind of file/, JSON.stringify(kind));
  }
  assert.throws(() => settingsLink({ page, kind: `${"a#".repeat(63)}/${"a#".repeat(63)}` }), /too long/);
});

test("what Settings reads from a link it did not write is a page of the list and a well-formed kind, or nothing", () => {
  for (const [link, want] of [
    ["ROUGE-SETTINGS:apps.defaults?kind=image/png", { page, kind: "image/png" }],
    ["rouge-settings:apps.defaults?kind=image%2Fpng#there", { page, kind: "image/png" }],
    ["rouge-settings:apps.defaults?app=org.example.Pushy&kind=image/png&kind=a/b", { page, kind: "image/png" }],
    // Bad kinds: the page stands.
    ["rouge-settings:apps.defaults?kind=", { page }],
    ["rouge-settings:apps.defaults?kind=image/*", { page }],
    ["rouge-settings:apps.defaults?kind=%zz", { page }],
    ["rouge-settings:apps.defaults?kind=%3Cb%3E/x", { page }],
    ["rouge-settings:apps.defaults?kind=a/b%0A", { page }],
    ["rouge-settings:apps.defaults?KIND=image/png", { page }],
    ["rouge-settings:apps.defaults?kind=x-scheme-handler/rouge-settings", { page }],
    ["rouge-settings:apps.defaults#kind=image/png", { page }],
    // No page of the list.
    ["rouge-settings:apps", undefined],
    ["rouge-settings:apps.defaults/../accounts", undefined],
    ["rouge-settings://apps.defaults", undefined],
    ["rouge-settings:Apps.Defaults", undefined],
    ["rouge-settings:", undefined],
    [" rouge-settings:apps.defaults", undefined],
    ["https://example.com/rouge-settings:apps.defaults", undefined],
    ["", undefined],
    [`rouge-settings:apps.defaults?x=${"a".repeat(512)}`, undefined],
  ]) {
    assert.deepEqual(readSettingsLink(link), want, link);
  }
});

test("the native side has the same pages: a link to any other is given to nobody", () => {
  const rust = readFileSync(new URL("../../../crates/core/src/apps.rs", import.meta.url), "utf8");
  const [, pages] = /^const SETTINGS_PAGES: \[&str; \d+\] = (\[.*\]);$/m.exec(rust);
  assert.deepEqual(JSON.parse(pages), PAGES);
});

test("an app learns that its link was confirmed or was not, and no more", async () => {
  const sent = [];
  let answer;
  globalThis.__kitHost = {
    OpenRequest: class {
      constructor(count) {
        assert.equal(count, 1);
      }
    },
    openSettings: async (link) => (sent.push(link), [answer]),
  };
  try {
    const app = { id: "com.rougeos.Settings", name: "Settings" };
    for (const [native, kind] of [
      [{ kind: "delivered", app }, "delivered"],
      [{ kind: "appMissing" }, "unconfirmed"],
      [{ kind: "startFailed", app }, "unconfirmed"],
      [{ kind: "noAnswer", app }, "unconfirmed"],
      [{ kind: "refused", reason: "byApp", app }, "unconfirmed"],
      [{ kind: "refused", reason: "sandboxed" }, "unconfirmed"],
    ]) {
      answer = native;
      assert.deepEqual(await openSettings({ page, kind: "application/pdf" }), { kind });
    }
    assert.deepEqual(new Set(sent), new Set(["rouge-settings:apps.defaults?kind=application/pdf"]));
    await assert.rejects(openSettings({ page: "accounts" }), TypeError);
    assert.equal(sent.length, 6);
    globalThis.__kitHost = { OpenRequest: class {} };
    await assert.rejects(openSettings({ page }), /older than @rouge-kit\/apps/);
  } finally {
    delete globalThis.__kitHost;
  }
});

// (The same ids as desktop/portal/src/app_settings.rs: one grammar, that of rouge-apps, which says
// what is installed.)
test("an app's id in a link is one that can be installed", () => {
  const to = (app) => readSettingsLink(`rouge-settings:apps?app=${app}`)?.app;
  for (const app of ["org.example.Film", "com.rougeos.Files", "org.example.An-App_2", "_a._b.c", "a.b.c.d", `a.b.${"c".repeat(251)}`]) {
    assert.equal(to(app), app);
  }
  for (const app of ["", "a.b", "org.2fa.App", "org.example.2D", "2rg.example.App", "my-org.example.App", "org.my-org.App", "a..b.c", ".a.b.c", "a.b.c.", "a.b.c d", "a.b.é", `a.b.${"c".repeat(252)}`]) {
    assert.equal(to(encodeURIComponent(app)), undefined, app);
  }
});
