// A web page's object over a native module that only writes down what it is asked (docs/web-view.md).
import { beforeEach, test } from "node:test";
import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fakeWebPage } from "../src/fakeWebPage.ts";
import { openWebPage } from "../src/openWebPage.ts";

let asked;
let profiles;
let said;
let wake;
let taken;

globalThis.__kitHost = {
  webOpen: (source, url, isTransparent, profile, onSaid) => {
    wake = onSaid;
    profiles.push(profile);
    asked.push(`open ${url}`);
    return 1;
  },
  webHear: () => JSON.stringify(said.splice(0)),
  webNavigate: (id, url) => asked.push(`go ${url}`),
  webCommand: (id, command) => asked.push(command),
  webShow: (id, isShown) => asked.push(isShown ? "show" : "hide"),
  webEval: () => asked.push("eval"),
  webClose: () => asked.push("close"),
  webTake: (offer, source, onSaid) => {
    asked.push(`take ${offer}`);
    if (offer === 10) {
      throw new Error("no surface");
    }
    if (offer === 9) {
      return 0;
    }
    taken = onSaid;
    return 2;
  },
  webRefuse: (offer) => asked.push(`refuse ${offer}`),
};

beforeEach(() => {
  asked = [];
  profiles = [];
  said = [];
});

const hear = (...events) => {
  said.push(...events);
  wake();
};

const state = (changes, life = "live") => ({ is: "state", life, state: { url: "a:1", title: "One", isLoading: false, canGoBack: false, canGoForward: false, error: null, ...changes } });

// Past the end of this turn.
const breath = () => new Promise((resolve) => setTimeout(resolve, 0));

test("a page is opened in its profile, the default one without it", () => {
  openWebPage({ address: "a:1" });
  openWebPage({ address: "a:1", profile: { id: "work" } });
  assert.deepEqual(profiles, ["default", "work"]);
});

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

// The engine's page about a failure: the state says what failed, and the address stays the last document's.
const shown = { address: "b:1", reason: "no" };
const failure = (changes) => state({ url: "about:blank", error: { ...shown }, ...changes });
const failing = () => {
  const page = openWebPage({ address: "about:blank" });
  hear(state({ url: "about:blank" }));
  page.go("b:1");
  hear(failure({ isLoading: true }), { is: "error", url: "b:1", message: "no" }, failure({}));
  return page;
};

test("a failed address stays while the engine's page about it is shown, through its later loadings", () => {
  const page = failing();
  assert.deepEqual([page.state.error, page.state.address, page.state.pending], [shown, "about:blank", undefined]);
  const first = page.state.error;
  hear(failure({ isLoading: true }));
  assert.deepEqual(page.state.error, shown);
  hear(failure({}));
  assert.equal(page.state.error, first, "the same failure is the same object");
});

test("another address is not the failed one, and the next document ends the failure", () => {
  const page = failing();
  page.go("a:2");
  assert.equal(page.state.error, undefined);
  hear(failure({ isLoading: true }));
  assert.deepEqual([page.state.error, page.state.pending?.address], [undefined, "a:2"]);
  hear(state({ url: "a:2", isLoading: true }), state({ url: "a:2" }));
  assert.deepEqual([page.state.error, page.state.address], [undefined, "a:2"]);
  hear({ is: "error", url: "b:1", message: "no" });
  assert.equal(page.state.error, undefined, "a failure that is told late is not shown");
});

test("a failure over a document leaves its address", () => {
  const page = openWebPage({ address: "a:1" });
  hear(state({}));
  hear(state({ isLoading: true }), { is: "error", url: "b:1", message: "no" }, state({ error: shown }));
  assert.deepEqual([page.state.address, page.state.error], ["a:1", shown]);
});

test("stopping what was asked for on the way leaves the failure that is still shown", () => {
  const page = failing();
  page.go("a:2");
  page.stop();
  assert.deepEqual([page.state.error, page.state.pending], [shown, undefined]);
});

test("going back keeps the failure until the document is there", () => {
  const page = failing();
  page.back();
  assert.deepEqual(page.state.error, shown);
  hear(failure({ isLoading: true }));
  assert.deepEqual(page.state.error, shown);
  hear(state({ url: "a:1" }));
  assert.equal(page.state.error, undefined);
});

test("an address that comes to nothing leaves the failure that is still shown", () => {
  const page = failing();
  page.go("a:2");
  hear(failure({ isLoading: true }), failure({}));
  assert.deepEqual([page.state.error, page.state.pending], [shown, undefined]);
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

const offered = (offer) => ({ is: "offered", offer, url: "a:new", isFromPress: true });

for (const [how, onNewPage] of [
  ["no handler", undefined],
  ["a handler that does not answer", () => {}],
  ["a handler that declines", (offer) => offer.decline()],
]) {
  test(`a new page is refused with ${how}`, () => {
    openWebPage({ address: "a:1", onNewPage });
    hear(offered(7));
    assert.deepEqual(asked.slice(2), ["refuse 7"]);
  });
}

test("a new page is refused when its handler throws", () => {
  openWebPage({ address: "a:1", onNewPage: () => { throw new Error("no"); } });
  assert.throws(() => hear(offered(7)));
  assert.deepEqual(asked.slice(2), ["refuse 7"]);
});

test("an accepted page has handlers of its own, also for what it opens", () => {
  let offer;
  let child;
  const heard = [];
  openWebPage({
    address: "a:1",
    onNewPage: (it) => {
      offer = it;
      child = it.accept({ onNewPage: (next) => heard.push(next.address), onClosed: () => heard.push("closed") });
    },
  });
  hear(offered(7));
  assert.deepEqual(asked.slice(2), ["take 7", "hide"]);
  assert.equal(child.state.address, "a:new");
  assert.throws(() => offer.accept(), /once/);
  assert.throws(() => offer.decline(), /once/);
  said.push(offered(8));
  taken();
  child.close();
  assert.deepEqual(heard, ["a:new", "closed"]);
});

test("a new page that has closed meanwhile is accepted closed, and said to be so after the handler", async () => {
  const order = [];
  let child;
  openWebPage({
    address: "a:1",
    onNewPage: (offer) => {
      child = offer.accept({ onClosed: () => order.push("closed") });
      order.push(child.state.life);
    },
  });
  hear(offered(9));
  await breath();
  assert.deepEqual(order, ["closed", "closed"]);
  child.close();
  child.go("a:2");
  assert.deepEqual(asked.slice(2), ["take 9"]);
});

test("what a page opened is offered also when the page was closed meanwhile", () => {
  const page = openWebPage({ address: "a:1", onNewPage: (offer) => offer.decline() });
  page.close();
  hear(offered(7));
  assert.equal(asked.at(-1), "refuse 7");
});

test("a page taken by another view later in the same turn is not hidden", async () => {
  const page = openWebPage({ address: "a:1" });
  const first = page.claim("first");
  first();
  await Promise.resolve();
  await Promise.resolve();
  page.claim("second");
  await breath();
  assert.deepEqual(asked.slice(2), ["show"]);
});

test("an offer that cannot be taken is refused", () => {
  openWebPage({ address: "a:1", onNewPage: (offer) => offer.accept() });
  assert.throws(() => hear(offered(10)), /no surface/);
  assert.deepEqual(asked.slice(2), ["take 10", "refuse 10"]);
});

test("what the page says of an address does not clear one that was asked for after it", () => {
  const page = openWebPage({ address: "a:1" });
  hear(state({}));
  page.go("a:2");
  page.go("a:3");
  hear({ is: "error", url: "a:2", message: "no" });
  assert.equal(page.state.pending?.address, "a:3");
  assert.equal(page.state.error, undefined);
  hear(state({ url: "a:2", isLoading: true }));
  assert.equal(page.state.address, "a:2", "that is what is there");
  assert.equal(page.state.pending?.address, "a:3");
  hear(state({ url: "a:3", isLoading: true }));
  assert.equal(page.state.pending, undefined);
});

test("an address that was replaced on its way does not stay pending when the later one comes to nothing", () => {
  const page = openWebPage({ address: "a:1" });
  hear(state({}));
  page.go("a:2");
  page.go("a:3");
  hear(state({ url: "a:2", isLoading: true }));
  hear(state({ url: "a:2", isLoading: false }));
  assert.equal(page.state.pending, undefined);
});

test("letting a claim go a second time takes nobody else's", () => {
  const page = openWebPage({ address: "a:1" });
  const first = page.claim("first");
  page.claim("second");
  first();
  first();
  assert.equal(page.viewer(), "second");
});

const download = { is: "download", download: 11, url: "a:file", name: "notes.txt" };
globalThis.__kitHost.webCancel = (id) => asked.push(`cancel ${id}`);

test("a download without an answer is refused once, also when the handler throws", async () => {
  let declined;
  for (const onDownload of [undefined, (it) => { declined = it; }, (it) => { it.cancel(); it.cancel(); }]) {
    openWebPage({ address: "a:1", onDownload });
    hear(download);
    assert.equal(asked.at(-1), "cancel 11");
  }
  assert.equal(await declined.result, "canceled");
  assert.throws(() => declined.save("too late"), /once/);
  openWebPage({ address: "a:1", onDownload: () => { throw new Error("declined"); } });
  assert.throws(() => hear(download), /declined/);
  assert.equal(asked.filter((s) => s === "cancel 11").length, 4);
});

test("a web download needs an absolute path supplied by the app", async () => {
  let invalid;
  openWebPage({ address: "a:1", onDownload: (it) => {
    invalid = it;
    it.save(it.name);
  } });
  hear(download);
  assert.equal(await invalid.result, "failed");
  assert.deepEqual(asked.slice(2), ["cancel 11"]);
  assert.throws(() => invalid.save("another"), /once/);
});

for (const first of [true, false]) {
  test(`an already closed page gives its ${first ? "download" : "child"} first and closes once`, async () => {
    const profile = { id: "personal" };
    const order = [];
    let child, source, saved;
    globalThis.__kitHost.webHasClosed = (id) => id === 2;
    try {
      openWebPage({
        address: "a:1",
        profile,
        onNewPage(offer) {
          assert.equal(offer.profile, profile);
          source = offer.accept({
            onNewPage(it) {
              assert.equal(it.profile, profile);
              order.push("child");
              child = it.accept();
            },
            onDownload(it) {
              assert.equal(it.profile, profile);
              assert.equal(it.address, "a:file");
              assert.equal(it.name, "notes.txt");
              order.push("download");
              saved = it.result;
              it.cancel();
            },
            onClosed() { order.push("closed"); },
          });
          assert.equal(source.state.life, "closed");
          source.reload();
          source.go("a:never");
          assert.equal(source.state.pending, undefined);
          source.close();
          order.push("returned");
        },
      });
      hear(offered(7));
      globalThis.__kitHost.webHasClosed = () => false;
      said.push(...(first ? [download, offered(8)] : [offered(8), download]), state({}, "closed"));
      taken();
      source.close();
      assert.equal(await saved, "canceled");
      assert.equal(child.state.life, "live");
      assert.deepEqual(order, first ? ["returned", "download", "child", "closed"] : ["returned", "child", "download", "closed"]);
      assert.equal(asked.filter((s) => s === "close").length, 1);
    } finally {
      delete globalThis.__kitHost.webHasClosed;
    }
  });
}

test("a save publishes complete bytes once and does not replace an existing name", async () => {
  const build = new URL("../../../../build/", import.meta.url);
  await mkdir(build, { recursive: true });
  const folder = await mkdtemp(new URL("web-save-", build));
  const path = join(folder, "chosen");
  const transfers = [];
  globalThis.__kitHost.webSave = (id, to, finish) => {
    transfers.push({ id, to, finish });
  };
  try {
    let it;
    const page = openWebPage({ address: "a:1", onDownload: (request) => {
      it = request;
      it.save(path);
    } });
    for (const [id, status] of [[11, "saved"], [12, "failed"], [13, "canceled"]]) {
      hear({ ...download, download: id });
      assert.throws(() => it.save(path), /once/);
      const deadline = Date.now() + 5000;
      while (!transfers.length) {
        assert.ok(Date.now() < deadline, "the engine was asked to save");
        await breath();
      }
      const writing = transfers.shift();
      assert.equal(writing.id, id);
      assert.notEqual(writing.to, path);
      await writeFile(writing.to, String(id));
      if (id === 11) {
        await assert.rejects(readFile(path), { code: "ENOENT" });
      }
      if (id === 13) {
        page.close();
        it.cancel();
        it.cancel();
      }
      writing.finish(true);
      assert.equal(await it.result, status);
      assert.equal(await readFile(path, "utf8"), "11");
      assert.deepEqual(await readdir(folder), ["chosen"]);
    }
    assert.equal(asked.filter((s) => s === "cancel 13").length, 1);
  } finally {
    delete globalThis.__kitHost.webSave;
    await rm(folder, { recursive: true, force: true });
  }
});
