// The menus of the window in front as the desktop's program has them (src/appMenus.ts): the compositor's feed is
// a real socket, whose lines this file writes, and in the place of `rouge-menus` is fakeReader.mjs. This file
// starts itself as the program, with the feed's end as its descriptor 3; a line on its input is what it does.
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, symlinkSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createInterface } from "node:readline";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath } from "node:url";

if (process.argv[2] === "program") {
  globalThis.__kitShellFeed = 3;
  const { chooseInAppMenu, readFrontMenus, watchAppMenus } = await import("../src/appMenus.ts");
  const reads = [];
  let stop = () => {};
  watchAppMenus();
  createInterface({ input: process.stdin }).on("line", (text) => {
    const { read, choose, from } = JSON.parse(text);
    if (read === true) {
      stop = readFrontMenus((menus) => {
        if (menus) reads.push(menus);
        process.stdout.write(`${JSON.stringify(menus ? { app: menus.appId, window: menus.menu.window, first: menus.rows[0].items?.[0].title } : null)}\n`);
      });
    } else if (read === false) {
      stop();
    } else {
      void chooseInAppMenu(reads.at(from).menu, choose);
    }
  });
} else {
  const until = async (isSo, what) => {
    for (let i = 0; i < 1200; i += 1) {
      if (isSo()) return;
      await sleep(10);
    }
    assert.fail(`never: ${what()}`);
  };

  const running = async (body, more = {}) => {
    const dir = mkdtempSync(join(tmpdir(), "kit-app-menus-"));
    symlinkSync(fileURLToPath(new URL("fakeReader.mjs", import.meta.url)), join(dir, "rouge-menus"));
    const env = { ...process.env, KIT_SYSTEM_HELPER: join(dir, "kit-system"), FAKE_READER_LOG: join(dir, "log"), ...more };
    const child = spawn(process.execPath, [fileURLToPath(import.meta.url), "program"], { env, stdio: ["pipe", "pipe", "pipe", "pipe"], timeout: 30_000 });
    const lines = (stream) => {
      const all = [];
      createInterface({ input: stream }).on("line", (line) => all.push(line));
      return all;
    };
    const [saw, logged, back] = [child.stdout, child.stderr, child.stdio[3]].map(lines);
    const feed = (line) => child.stdio[3].write(`${JSON.stringify(line)}\n`);
    const told = () => {
      try {
        return readFileSync(join(dir, "log"), "utf8").trim().split("\n").map((line) => JSON.parse(line));
      } catch {
        return [];
      }
    };
    const front = (window, path, more = {}) =>
      feed({ focus: { app_id: `org.example.App${window}`, title: "Private", window, isOnly: true, client: { process: 7 }, ...(path ? { menus: { service: ":1.4", path } } : {}), ...more } });
    const does = (what) => child.stdin.write(`${JSON.stringify(what)}\n`);
    /** Waits for as many reads as these, and that they are these. */
    const reads = async (...expected) => {
      await until(() => saw.length >= expected.length, () => JSON.stringify({ saw, told: told(), logged }));
      await sleep(50);
      assert.deepEqual(saw.splice(0).map((line) => JSON.parse(line)), expected);
    };
    /** Waits until the reader was told all of these lines, the last ones that it was told. */
    const isTold = async (...expected) => {
      await until(() => JSON.stringify(told().slice(-expected.length)) === JSON.stringify(expected), () => JSON.stringify({ told: told(), expected }));
    };
    feed({ feed: 1 });
    try {
      await body({ feed, front, does, reads, isTold, told, back, logged });
      assert.doesNotMatch(logged.join("\n"), /Private|New|File/, "what an app says is in no log");
    } finally {
      child.kill();
      rmSync(dir, { recursive: true, force: true });
    }
  };
  const menusOf = (window) => ({ app: `org.example.App${window}`, window, first: "New" });
  const all = (window, binding, n) => ({ window, binding, all: n });

  test("the reader is started for the first window with menus, is told what the compositor said, and reads only when asked", () => running(async ({ front, does, reads, isTold, told }) => {
    front(1);
    await sleep(200);
    assert.deepEqual(told(), []);
    front(2, "/menus");
    const line = { front: { window: 2, isOnly: true, client: { process: 7 }, menus: { service: ":1.4", path: "/menus" } } };
    await isTold("started", line);
    await sleep(100);
    await isTold("started", line);
    does({ read: true });
    await reads(menusOf(2));
    await isTold(all(2, 1, 1));
  }));

  test("another window in front: the menus before count no more, and nothing is read until they are asked for again", () => running(async ({ feed, front, does, reads, told }) => {
    does({ read: true });
    front(2, "/menus");
    await reads(menusOf(2));
    front(3, "/late");
    await reads(null);
    // An app that has other menus all the time is not read all the time.
    for (const path of ["/a", "/b", "/c"]) front(3, path);
    await sleep(200);
    await reads();
    assert.equal(told().filter((line) => line.all).length, 1);
    front(3, "/late");
    await sleep(100);
    does({ read: false });
    does({ read: true });
    await reads(menusOf(3));
    // One who has got none yet gets those that come: none for a silent window.
    front(4, "/silent");
    await reads(null);
    does({ read: false });
    does({ read: true });
    await reads();
    front(2, "/menus");
    await reads(menusOf(2));
    feed({ focus: null });
    await reads(null);
    does({ read: false });
    front(3, "/menus");
    await sleep(200);
    await reads();
  }));

  test("menus that are there no more, told with the next number: they count no more, and are not asked for", () => running(async ({ front, does, reads, told }) => {
    does({ read: true });
    front(2, "/ends");
    await reads(menusOf(2), null);
    does({ read: false });
    does({ read: true });
    await sleep(200);
    await reads();
    assert.equal(told().filter((line) => line.all).length, 1);
  }));

  test("asked for again before the first answer: that one is not taken for the second", () => running(async ({ front, does, reads, isTold }) => {
    does({ read: true });
    front(2, "/two");
    await isTold(all(2, 1, 1));
    does({ read: false });
    does({ read: true });
    await isTold(all(2, 1, 2));
    await reads(menusOf(2));
  }));

  test("lines that are none of the reader's are passed over", () => running(async ({ front, does, reads, logged }) => {
    does({ read: true });
    front(2, "/odd");
    await reads(menusOf(2));
    assert.equal(logged.filter((line) => line.includes("not one of its own")).length, 4);
  }));

  test("a program that speaks otherwise is not started again, also if its line comes after its end", () => running(async ({ front, told, logged }) => {
    front(2, "/menus");
    await until(() => logged.length === 2, () => JSON.stringify(logged));
    await sleep(1500);
    assert.deepEqual(told(), ["started"]);
    assert.match(logged[0], /another program, which is not known here/);
  }, { FAKE_READER: "otherwise" }));

  // (Far more than what is between two processes holds.)
  const FLOOD = 3000;
  const flood = async (front, path, told) => {
    front(3, path);
    await until(() => told().at(-1)?.front?.menus.path === path, () => JSON.stringify(told()));
    for (let i = 0; i < FLOOD; i += 1) front(5 + (i % 2), `/${"long".repeat(50)}`);
  };

  test("a reader that takes no lines for a while: nothing is kept for it, and then it is told what is so", () => running(async ({ front, does, reads, told }) => {
    does({ read: true });
    await flood(front, "/busy", told);
    front(2, "/menus");
    await until(() => told().at(-1).all, () => JSON.stringify(told().at(-1)));
    assert.equal(told().at(-2).front.window, 2);
    assert.ok(told().length < FLOOD, String(told().length));
    assert.equal(told().filter((line) => line === "started").length, 1);
    await reads(menusOf(2));
  }));

  test("a reader that takes no lines any more is ended and started again; an item that is chosen meanwhile goes nowhere", () => running(async ({ feed, front, does, reads, told, back, logged }) => {
    does({ read: true });
    front(2, "/menus");
    await reads(menusOf(2));
    await flood(front, "/stuck", told);
    front(2, "/menus");
    await reads(null);
    does({ choose: 2, from: 0 });
    await until(() => back.length === 1, () => "the compositor was not asked");
    feed({ app_menu: "now", n: 1 });
    await until(() => logged.some((line) => line.includes("does not listen")), () => JSON.stringify(logged));
    const starts = () => told().filter((line) => line === "started").length;
    await until(() => starts() === 2, () => JSON.stringify(logged));
    await sleep(300);
    const second = told().slice(told().lastIndexOf("started") + 1);
    assert.deepEqual(second.map((line) => line.front?.window), [2]);
  }));

  test("menus longer than a line may be are not there, and the next window's are read", () => running(async ({ front, does, reads, isTold }) => {
    does({ read: true });
    front(2, "/huge");
    await isTold(all(2, 1, 1));
    await sleep(200);
    await reads();
    front(3, "/menus");
    await reads(null);
    does({ read: false });
    does({ read: true });
    await reads(menusOf(3));
  }));

  test("a second window of the same app is no news to its menus", () => running(async ({ front, does, reads, isTold }) => {
    does({ read: true });
    front(2, "/menus");
    await reads(menusOf(2));
    front(2, "/menus", { isOnly: false });
    await isTold({ front: { window: 2, isOnly: false, client: { process: 7 }, menus: { service: ":1.4", path: "/menus" } } });
    await sleep(100);
    await reads();
    // They can be chosen from as before, and read again.
    does({ read: false });
    does({ read: true });
    await reads(menusOf(2));
    await isTold(all(2, 1, 2));
  }));

  test("an item that is chosen: the compositor is asked for its window first, and the reader is told only after its word", () => running(async ({ feed, front, does, reads, isTold, told, back, logged }) => {
    does({ read: true });
    front(2, "/menus");
    await reads(menusOf(2));
    does({ choose: 2, from: 0 });
    await until(() => back.length === 1, () => "the compositor was not asked");
    assert.deepEqual(JSON.parse(back[0]), { app_menu: "press", window: 2, n: 1 });
    await sleep(100);
    assert.equal(told().some((line) => line.press !== undefined), false);
    feed({ app_menu: "now", n: 1 });
    await isTold({ window: 2, binding: 1, press: 2 });
    // Refused: nothing of it goes on.
    does({ choose: 2, from: 0 });
    await until(() => back.length === 2, () => "the compositor was not asked again");
    feed({ app_menu: "refused", n: 2 });
    await until(() => logged.length === 1, () => "nothing was said of it");
    // The window changed while it was there to be chosen: it is still the first window that is asked for.
    front(3, "/menus");
    await reads(null);
    does({ choose: 2, from: 0 });
    await until(() => back.length === 3, () => "the compositor was not asked for the first window");
    assert.deepEqual(JSON.parse(back[2]), { app_menu: "press", window: 2, n: 3 });
    feed({ app_menu: "refused", n: 3 });
    await sleep(100);
    assert.equal(told().filter((line) => line.press !== undefined).length, 1);
  }));

  test("a reader that ends: nothing is there to choose, it is started again and told of the window, and an item read before goes nowhere", () => running(async ({ feed, front, does, reads, told, back }) => {
    does({ read: true });
    front(2, "/menus");
    await reads(menusOf(2));
    does({ choose: 66, from: 0 });
    await until(() => back.length === 1, () => "the compositor was not asked");
    feed({ app_menu: "now", n: 1 });
    await reads(null);
    does({ read: false });
    does({ read: true });
    await reads(menusOf(2));
    const before = told().length;
    does({ choose: 2, from: 0 });
    await until(() => back.length === 2, () => "the compositor was not asked again");
    feed({ app_menu: "now", n: 2 });
    await sleep(200);
    assert.equal(told().length, before);
    does({ choose: 2, from: 1 });
    await until(() => back.length === 3, () => "the compositor was not asked for the new one");
    feed({ app_menu: "now", n: 3 });
    await until(() => told().at(-1).press === 2, () => JSON.stringify(told()));
  }));
}
