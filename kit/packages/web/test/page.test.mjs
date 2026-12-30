// A web page's object over a native module that only writes down what it is asked (docs/web-view.md).
import { beforeEach, test } from "node:test";
import assert from "node:assert/strict";
import { fakeWebPage } from "../src/fakeWebPage.ts";
import { openWebPage } from "../src/openWebPage.ts";

let asked;
let said;
let wake;

globalThis.__kitHost = {
  webOpen: (source, url, isTransparent, onSaid) => {
    wake = onSaid;
    asked.push(`open ${url}`);
    return 1;
  },
  webHear: () => JSON.stringify(said.splice(0)),
  webNavigate: (id, url) => asked.push(`go ${url}`),
  webCommand: (id, command) => asked.push(command),
  webShow: (id, isShown) => asked.push(isShown ? "show" : "hide"),
  webEval: () => asked.push("eval"),
  webClose: () => asked.push("close"),
};

beforeEach(() => {
  asked = [];
  said = [];
});

const hear = (...events) => {
  said.push(...events);
  wake();
};

const state = (changes, life = "live") => ({ is: "state", life, state: { url: "a:1", title: "One", isLoading: false, canGoBack: false, canGoForward: false, ...changes } });

const breath = () => new Promise((resolve) => queueMicrotask(resolve));

test("a page without a view is hidden, and shown while one claims it", async () => {
  const page = openWebPage({ address: "a:1" });
  assert.deepEqual(asked, ["open a:1", "hide"]);
  const first = page.claim("first");
  assert.equal(page.viewer(), "first");
  const second = page.claim("second");
  assert.equal(page.viewer(), "second", "the newer view has it");
  second();
  assert.equal(page.viewer(), "first", "and gives it back");
  first();
  await breath();
  assert.deepEqual(asked.slice(2), ["show", "hide"]);
});

test("a move from one view to another does not hide the page", async () => {
  const page = openWebPage({ address: "a:1" });
  const first = page.claim("first");
  first();
  page.claim("second");
  await breath();
  assert.deepEqual(asked.slice(2), ["show"]);
});

test("the state is what the page said, and a new object at each change", () => {
  const page = openWebPage({ address: "a:1" });
  let changes = 0;
  page.subscribe(() => changes++);
  const before = page.state;
  hear(state({ canGoBack: true }));
  assert.notEqual(page.state, before);
  assert.equal(page.state.title, "One");
  assert.equal(page.state.canGoBack, true);
  assert.equal(changes, 1);
});

test("an address is pending until another document is there or the loading ends", () => {
  const page = openWebPage({ address: "a:1" });
  hear(state({}));
  page.go("a:2");
  assert.deepEqual(page.state.pending, { address: "a:2", isFromPerson: true });
  assert.equal(page.state.address, "a:1");
  hear(state({ isLoading: true }));
  assert.equal(page.state.pending?.address, "a:2");
  hear(state({ url: "a:2", isLoading: true }));
  assert.equal(page.state.pending, undefined);
  page.go("a:2");
  hear(state({ url: "a:2", isLoading: true }), state({ url: "a:2" }));
  assert.equal(page.state.pending, undefined, "the same address, loaded");
});

test("a failed load is the page's error until the next one begins or is asked for", () => {
  const page = openWebPage({ address: "a:1" });
  hear(state({ isLoading: true }), { is: "error", url: "a:1", message: "no" }, state({}));
  assert.deepEqual(page.state.error, { address: "a:1", reason: "no" });
  page.reload();
  assert.equal(page.state.error, undefined);
  hear({ is: "error", url: "a:1", message: "no" });
  hear(state({ isLoading: true }));
  assert.equal(page.state.error, undefined);
});

test("a page that stopped or does not answer says so", () => {
  const page = openWebPage({ address: "a:1" });
  hear(state({}, "silent"));
  assert.deepEqual([page.state.life, page.state.isAnswering], ["live", false]);
  hear(state({}, "stopped"));
  assert.deepEqual([page.state.life, page.state.isAnswering], ["crashed", true]);
});

for (const [who, closes] of [["the app", (page) => page.close()], ["the page", () => hear(state({}, "closed"), state({ title: "after" }))]]) {
  test(`closed by ${who}: told once, and nothing is asked of it after`, () => {
    let told = 0;
    const page = openWebPage({ address: "a:1", onClosed: () => told++ });
    closes(page);
    page.close();
    page.go("a:2");
    page.back();
    page.reload();
    page.eval("1");
    assert.equal(told, 1);
    assert.equal(page.state.life, "closed");
    assert.notEqual(page.state.title, "after");
    assert.deepEqual(asked, ["open a:1", "hide", "close"]);
  });
}

test("a made-up page has the state it was given, loads nothing and closes", () => {
  const page = fakeWebPage({ address: "https://rouge.example/", title: "Made up", canGoBack: true });
  assert.equal(page.state.title, "Made up");
  page.back();
  page.go("a:2");
  assert.equal(page.state.pending?.address, "a:2");
  assert.equal(page.state.address, "https://rouge.example/");
  page.close();
  page.go("a:3");
  assert.equal(page.state.life, "closed");
  assert.equal(page.state.pending, undefined);
  assert.deepEqual(asked, []);
});
