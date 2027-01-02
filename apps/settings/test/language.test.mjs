// Language & Time (T3220), over Kit's own accounts reader and change call, its stand-in for the
// accounts service and for what the computer remembers, and a made-up folder of locales.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { startFakeAccounts, startFakeComputer } from "@rouge-kit/system/testing";
import { build } from "esbuild";
import { createElement } from "react";
import { act, create } from "react-test-renderer";

const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "settings-language-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "language.mjs");
await build({
  stdin: {
    contents: `export { LanguagePage } from "./languagePage.tsx";
      export { TimePage } from "./timePage.tsx";
      export { KeyboardPage } from "./keyboardPage.tsx";
      export { TypingLanguages } from "./typingLanguages.tsx";
      export { useKeyboard } from "./useKeyboard.ts";
      export { useKeyboardLayouts } from "./useKeyboardLayouts.ts";
      export { useTime } from "./useTime.ts";
      export { localeNames, utf8Locales } from "./locales.ts";
      export { Button, Dialog, List, Menu, SearchField, Section, SectionRow } from "@rouge-kit/components";
      export { fake, Fakes } from "@rouge-kit/react";`,
    resolveDir: join(app, "src"),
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
const kit = await import(pathToFileURL(bundle).href);
const { LanguagePage, TimePage, KeyboardPage, TypingLanguages, useKeyboard, useKeyboardLayouts, useTime, localeNames, utf8Locales,
  Button, Dialog, List, Menu, SearchField, Section, SectionRow, fake, Fakes } = kit;
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

// The image's folders: UTF-8 ones, an older character set beside one, and what is no locale.
const LOCALES = ["en_US.UTF-8", "de_DE", "de_DE.UTF-8", "de_DE@euro", "de_CH.UTF-8", "fr_CH.UTF-8", "ko_KR.UTF-8", "hi_IN"];
const localesFolder = join(dir, "locale");
for (const name of LOCALES) {
  await mkdir(join(localesFolder, name), { recursive: true });
  await writeFile(join(localesFolder, name, "LC_CTYPE"), "");
}
await mkdir(join(localesFolder, "es_ES.UTF-8"));

const SESSION = { LANG: "en_US.UTF-8" };
const keyboardFakes = [
  fake(useKeyboard, () => ({ value: { kind: "value", value: { methods: [] } }, forgetting: "none", changes: undefined })),
  fake(useKeyboardLayouts, () => ({ own: undefined, layouts: [], available: [] })),
];

const plain = text => text === undefined ? undefined : String(text).replace(/[\u2068\u2069]/g, "");

async function until(condition) {
  const end = performance.now() + 5000;
  while (!condition()) {
    assert.ok(performance.now() < end, String(condition));
    await act(async () => sleep(5));
  }
}

/** For a test that does not care what the computer says: a page mounted with no stand-in would start
 *  the computer's family with no helper, and leave it so for the tests after it. */
async function standIn(t) {
  const machine = await startFakeComputer();
  t.after(machine.stop);
}

async function mount(t, element) {
  let tree;
  await act(async () => { tree = create(createElement(Fakes, { fakes: keyboardFakes }, element)); });
  t.after(async () => act(async () => tree.unmount()));
  const ids = (type, testID) => tree.root.findAllByType(type).filter(node => node.props.testID === testID);
  const row = name => {
    const [found] = ids(SectionRow, "settings-" + name);
    return found && Object.fromEntries(["label", "value", "detail"].map(key => [key, plain(found.props[key])]));
  };
  const note = name => plain(ids(Section, "settings-" + name)[0]?.props.note);
  const button = name => ids(Button, "settings-" + name)[0]?.props;
  const press = async name => {
    const props = button(name);
    assert.ok(props && !props.isDisabled, name);
    await act(async () => props.onPress());
  };
  const dialog = () => tree.root.findAllByType(Dialog)[0]?.props;
  const list = () => tree.root.findByType(List).props;
  const search = async words => act(async () => tree.root.findByType(SearchField).props.onChangeText?.(words)
    ?? tree.root.findByType(SearchField).props.onChange(words));
  const choose = async value => {
    await act(async () => list().onSelectionChange([value]));
    await act(async () => dialog().onConfirm());
  };
  const menu = async (locale, action) => {
    const found = tree.root.findAllByType(Menu).find(node => node.props.testID === "settings-language-menu-" + locale);
    await act(async () => found.props.onAction(action));
  };
  return { tree, row, note, button, press, dialog, list, search, choose, menu };
}

const ACCOUNT = {
  account: "self", name: "tester", display_name: "Tester", own: true, signed_in: true, revision: 1, administrator: false,
  may: ["change"],
};

/** The page over a stand-in service. `calls` are the parameters of each change; `end` replaces the usual end. */
async function open(t, account = {}, { computer = { inForce: "en_US.UTF-8", kept: { kind: "answered", value: "en_US.UTF-8" } }, session = SESSION } = {}) {
  const calls = [];
  const how = { end: (call, serve) => void serve() };
  const row = { ...ACCOUNT, ...account };
  const service = await startFakeAccounts({ version: 1, complete: true, accounts: [row] }, (call, serve) => {
    calls.push(call.parameters);
    how.end(call, serve);
  });
  const machine = await startFakeComputer({ language: computer });
  t.after(async () => {
    await service.stop();
    await machine.stop();
  });
  const page = await mount(t, createElement(LanguagePage, {
    accounts: service.accounts, accountsService: service.service, keyboardSettings: {}, localesFolder, session,
  }));
  // The folder of locales and the computer's language have both been read.
  await until(() => page.row("language-date") && page.button("language-change")?.isDisabled === false);
  const elsewhere = changes => act(async () => {
    await service.setList({ version: 1, complete: true, accounts: [{ ...row, ...changes }] });
    await service.accounts.read();
  });
  return { ...page, calls, how, service, elsewhere };
}

test("the image's UTF-8 locales are read from its folders' names, with names in both languages", () => {
  assert.deepEqual([...utf8Locales([...LOCALES, "C.utf8", "sr_RS@latin", "ru_UA.koi8u"])].sort(), [
    "de_CH.UTF-8", "de_DE.UTF-8", "en_US.UTF-8", "fr_CH.UTF-8", "hi_IN.UTF-8", "ko_KR.UTF-8", "sr_RS.UTF-8@latin",
  ]);
  assert.deepEqual(localeNames("ko_KR.UTF-8", "en"), { name: "Korean (South Korea)", own: "한국어(대한민국)" });
  assert.equal(localeNames("sr_RS.UTF-8@latin", "en").name, "Serbian (Latin, Serbia)");
  assert.equal(localeNames("zz_ZZ.UTF-8", "en").own, undefined);
});

test("an account that is not read, has no service, or must sign in again shows no language as its own", async t => {
  await standIn(t);
  let tell;
  const accounts = {
    list: { family: "test language accounts", name: "accounts.list", observe(value, noService, unknown) {
      tell = { value, noService, unknown };
      return () => {};
    } },
    read: async () => undefined,
  };
  const page = await mount(t, createElement(LanguagePage, {
    accounts, accountsService: {}, keyboardSettings: {}, localesFolder, session: SESSION,
  }));
  const nothingShown = label => {
    assert.equal(page.row("language-status").label, label);
    for (const name of ["language-own", "language-region", "language-date"]) {
      assert.equal(page.row(name), undefined, name);
    }
    assert.equal(page.tree.root.findAllByType(TypingLanguages).length, 1);
  };
  nothingShown("Language settings unknown");
  await act(async () => tell.noService());
  nothingShown("Language settings unavailable");
  await act(async () => tell.value({ own: { id: "self", revision: 1, isSignedIn: true, may: ["change"], moreLanguages: [] }, others: [] }));
  nothingShown("Sign in again to see your language settings");
});

test("a chosen language is saved, found by either name, and shown as waiting until the next sign-in", async t => {
  const page = await open(t);
  assert.match(page.note("language"), /next time you sign in/);
  assert.deepEqual(page.row("language-own"), { label: "Language", value: "The Computer’s Language", detail: "English (United States)" });
  await page.press("language-change");
  await until(() => page.list().items.length > 1);
  assert.equal(page.list().items[0].id, "computer");
  await page.search("francais");
  assert.deepEqual(page.list().items.map(item => [item.id, item.title, item.accessory]), [
    ["fr_CH.UTF-8", "French (Switzerland)", "français (Suisse)"],
  ]);
  // Return takes the first found.
  await act(async () => page.dialog().onConfirm());
  await until(() => page.row("language-own").value === "French (Switzerland)");
  assert.deepEqual(page.calls, [{ revision: 1, language: "fr_CH.UTF-8" }]);
  assert.equal(page.row("language-own").detail, "Waits until you sign in again");
  assert.equal(page.row("language-region").value, "Follows the Language");
  assert.equal(page.row("language-region").detail, "Waits until you sign in again");
  assert.equal(page.row("language-choice"), undefined);
});

test("what the session runs in does not wait", async t => {
  const page = await open(t, { language: "de_CH.UTF-8", more_languages: ["ko_KR.UTF-8", "en_US.UTF-8", "fr_CH.UTF-8"], formats: "fr_CH.UTF-8" }, {
    session: {
      LANG: "de_CH.UTF-8", LANGUAGE: "de_CH.UTF-8:ko_KR.UTF-8:en_US.UTF-8",
      PANGO_LANGUAGE: "de_CH.UTF-8:ko_KR.UTF-8:en_US.UTF-8:fr_CH.UTF-8", LC_TIME: "fr_CH.UTF-8",
    },
  });
  assert.equal(page.row("language-own").detail, undefined);
  assert.equal(page.row("language-region").detail, undefined);
  assert.doesNotMatch(page.note("language-more"), /waits/);
});

test("the computer's language with further languages saved clears them only with a yes, and keeps the formats", async t => {
  const page = await open(t, { language: "de_CH.UTF-8", more_languages: ["ko_KR.UTF-8"], formats: "fr_CH.UTF-8" });
  await page.press("language-change");
  await until(() => page.list().items.length > 1);
  await page.choose("computer");
  assert.equal(String(page.dialog().title), "Use the Computer’s Language?");
  assert.match(plain(page.dialog().description), /Korean \(South Korea\).*region stays/);
  await act(async () => page.dialog().onCancel());
  assert.deepEqual(page.calls, []);
  await page.press("language-change");
  await page.choose("computer");
  await act(async () => page.dialog().onConfirm());
  await until(() => page.row("language-own").value === "The Computer’s Language");
  assert.deepEqual(page.calls, [{ revision: 1, language: "", more_languages: [] }]);
  assert.equal(page.row("language-region").value, "French (Switzerland)");
});

test("further languages are added, ordered and removed, and one made the language leaves their list", async t => {
  const page = await open(t, { language: "de_CH.UTF-8" });
  await page.press("language-add");
  await until(() => page.list().items.length > 1);
  assert.ok(!page.list().items.some(item => item.id === "de_CH.UTF-8"));
  await page.choose("ko_KR.UTF-8");
  await until(() => page.row("language-more-ko_KR.UTF-8") && page.button("language-add").isDisabled === false);
  await page.press("language-add");
  await page.choose("fr_CH.UTF-8");
  await until(() => page.row("language-more-fr_CH.UTF-8") && page.button("language-add").isDisabled === false);
  await page.menu("fr_CH.UTF-8", "up");
  await until(() => page.calls.length === 3 && page.button("language-add").isDisabled === false);
  assert.deepEqual(page.calls.at(-1), { revision: 3, more_languages: ["fr_CH.UTF-8", "ko_KR.UTF-8"] });
  await page.menu("ko_KR.UTF-8", "remove");
  await until(() => page.calls.length === 4 && page.button("language-add").isDisabled === false);
  assert.deepEqual(page.calls.at(-1), { revision: 4, more_languages: ["fr_CH.UTF-8"] });
  await page.press("language-change");
  await page.choose("fr_CH.UTF-8");
  await until(() => page.calls.length === 5);
  assert.deepEqual(page.calls.at(-1), { revision: 5, language: "fr_CH.UTF-8", more_languages: [] });
});

test("the region is saved apart, follows the language again, and gives the example of date, time and number", async t => {
  const page = await open(t);
  assert.equal(page.row("language-date").value, "12/31/2026");
  assert.equal(page.row("language-number").value, "1,234,567.89");
  await page.press("language-region-change");
  await until(() => page.list().items.length > 1);
  assert.equal(page.list().items[0].id, "language");
  await page.choose("de_DE.UTF-8");
  await until(() => page.row("language-region").value === "German (Germany)");
  assert.deepEqual(page.calls, [{ revision: 1, formats: "de_DE.UTF-8" }]);
  assert.equal(page.row("language-date").value, "31.12.2026");
  assert.equal(page.row("language-time").value, "16:40");
  assert.equal(page.row("language-number").value, "1.234.567,89");
  await until(() => page.button("language-region-change").isDisabled === false);
  await page.press("language-region-change");
  await page.choose("language");
  await until(() => page.row("language-region").value === "Follows the Language");
  assert.deepEqual(page.calls.at(-1), { revision: 2, formats: "" });
});

test("a change made elsewhere is not written over, and the choice is kept for another look", async t => {
  const page = await open(t);
  await page.press("language-change");
  await until(() => page.list().items.length > 1);
  await page.elsewhere({ revision: 2, language: "ko_KR.UTF-8" });
  await page.choose("fr_CH.UTF-8");
  assert.deepEqual(page.calls, []);
  assert.equal(page.row("language-own").value, "Korean (South Korea)");
  assert.equal(page.row("language-choice").label, "Language: French (Switzerland)");
  assert.match(page.note("language-unsaved"), /changed elsewhere/);
  await page.press("language-retry");
  await until(() => page.row("language-own").value === "French (Switzerland)");
  assert.deepEqual(page.calls, [{ revision: 2, language: "fr_CH.UTF-8" }]);
  assert.equal(page.row("language-choice"), undefined);
});

for (const [name, end, words] of [
  ["a refusal", call => call.fail("Refused", { reason: "busy" }), /busy/],
  ["a lost reply", call => call.close(), /couldn’t confirm/],
]) {
  test(name + " keeps the choice, and nothing is sent again by itself", async t => {
    const page = await open(t);
    page.how.end = end;
    await page.press("language-region-change");
    await until(() => page.list().items.length > 1);
    await page.choose("de_DE.UTF-8");
    await until(() => page.row("language-choice") && page.button("language-retry").isDisabled === false);
    assert.equal(page.row("language-choice").label, "Region: German (Germany)");
    assert.match(page.note("language-unsaved"), words);
    assert.equal(page.row("language-region").value, "Follows the Language");
    await act(async () => sleep(100));
    assert.equal(page.calls.length, 1);
    await page.press("language-discard");
    assert.equal(page.row("language-choice"), undefined);
    assert.equal(page.calls.length, 1);
  });
}

test("Keyboard and Language & Time end with one and the same section", async t => {
  await standIn(t);
  const pages = [
    createElement(KeyboardPage, { accounts: {}, keyboardSettings: {} }),
    createElement(LanguagePage, {
      accounts: { list: { family: "test no accounts", name: "accounts.list", observe: () => () => {} } },
      accountsService: {}, keyboardSettings: {}, localesFolder, session: SESSION,
    }),
  ];
  for (const element of pages) {
    const page = await mount(t, element);
    const sections = page.tree.root.findAllByType(Section);
    assert.equal(page.tree.root.findAllByType(TypingLanguages).length, 1);
    assert.equal(String(sections.at(-1).props.title), "Languages You Type In");
    await act(async () => page.tree.update(createElement("view")));
  }
});

for (const [name, timeZone, value] of [
  ["a zone", { inForce: "Europe/Paris", kept: { kind: "answered", value: "Europe/Paris" } }, "Paris"],
  ["a city of two words", { inForce: "America/New_York", kept: { kind: "unknown" } }, "New York"],
  ["UTC that nobody chose", { inForce: "UTC", kept: { kind: "unanswered" } }, "Not Chosen"],
  ["no zone said", { kept: { kind: "unknown" } }, "Not Known"],
]) {
  test("Time shows " + name + ", and offers to set nothing", async t => {
    const machine = await startFakeComputer({ timeZone });
    t.after(machine.stop);
    const page = await mount(t, createElement(TimePage));
    await until(() => page.row("time-zone").value === value);
    assert.ok(page.row("time-date").value && page.row("time-clock").value);
    assert.equal(page.tree.root.findAllByType(Button).length, 0);
  });
}

test("the clock ticks at each minute, and only while it is shown", async t => {
  t.mock.timers.enable({ apis: ["setTimeout", "Date"], now: Date.UTC(2027, 0, 2, 10, 30, 20) });
  let time;
  function Read() {
    time = useTime();
    return null;
  }
  let tree;
  await act(async () => { tree = create(createElement(Read)); });
  assert.equal(time.now.getUTCMinutes(), 30);
  await act(async () => t.mock.timers.tick(40_100));
  assert.equal(time.now.getUTCMinutes(), 31);
  const cleared = t.mock.method(globalThis, "clearTimeout");
  await act(async () => tree.unmount());
  assert.ok(cleared.mock.callCount() > 0);
});
