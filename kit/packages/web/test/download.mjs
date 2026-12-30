// A real engine, its native module and the public page API, without a window. As for web_real.py the
// workflow has no real engine. With KIT_WEB_ENGINE set, run: node packages/web/test/download.mjs
import assert from "node:assert/strict";
import { mkdtemp, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { isMainThread, parentPort, Worker, workerData } from "node:worker_threads";
import { openWebPage } from "../src/openWebPage.ts";
import { profile } from "../src/profile.ts";

// The server lives on another thread. It can serve B and C even while the app holds A's offer of B.
function serve() {
  const { flag, first, isComplete } = workerData;
  let file;
  let hasChild = false;
  const server = createServer(async (req, res) => {
    const page = (script) => {
      res.setHeader("Content-Type", "text/html");
      res.end(`<!DOCTYPE html><body><script>${script}</script>`);
    };
    switch (req.url) {
      case "/studio":
        return page('document.cookie="who=studio";document.title="studio";');
      case "/a":
        return page(`
          document.cookie="who=personal";
          const b = window.open("/b");
          if (b) {
            const timer = setInterval(() => {
              if (b.closed) { clearInterval(timer); fetch("/closed"); }
            }, 20);
          }
        `);
      case "/b":
        return page(`
          async function download() {
            const a = document.createElement("a");
            a.download = "sample.txt";
            a.href = "/file";
            a.click();
            await fetch("/sent");
          }
          async function child() {
            window.open("/c");
            await fetch("/opened");
          }
          (async () => {
            ${first ? "await download(); await child();" : "await child(); await download();"}
            window.close();
          })();
        `);
      case "/c":
        hasChild = true;
        return page('document.title = document.cookie;');
      case "/file":
        res.setHeader("Content-Disposition", 'attachment; filename="sample.txt"');
        res.setHeader("Content-Type", "application/octet-stream");
        res.write(`file from ${req.headers.cookie}\n`);
        res.on("close", () => {
          if (!res.writableEnded) {
            Atomics.store(flag, 1, 1);
          }
        });
        file = res;
        if (isComplete) {
          file.end("the end\n");
        }
        return;
      case "/sent":
        while (!file) { await sleep(10); }
        // The two independent requests may reach Chromium on different threads.
        await sleep(250);
        break;
      case "/opened":
        while (!hasChild) { await sleep(10); }
        break;
      case "/closed":
        Atomics.store(flag, 0, 1);
        Atomics.notify(flag, 0);
        break;
    }
    res.end();
  });
  server.listen(0, "127.0.0.1", () => parentPort.postMessage(`http://127.0.0.1:${server.address().port}`));
  parentPort.on("message", () => file.end("the end\n"));
}

async function until(what, test, trace = []) {
  const limit = Date.now() + 20_000;
  while (!await test()) {
    assert.ok(Date.now() < limit, `waiting for ${what} after ${trace.join(", ")}`);
    await sleep(20);
  }
}

async function trial(folder, first, action) {
  const flag = new Int32Array(new SharedArrayBuffer(8));
  const isComplete = action === "small";
  const server = new Worker(new URL(import.meta.url), { workerData: { flag, first, isComplete } });
  const base = await new Promise((resolve) => server.once("message", resolve));
  const personal = profile("personal");
  let selected = personal;
  const trace = [];
  let a, b, c, download, result;
  const file = join(folder, "chosen");
  const studio = openWebPage({ address: base + "/studio", profile: profile("studio") });
  try {
    await until("studio", () => studio.state.title === "studio");
    if (action === "occupied") { await writeFile(file, "already here"); }
    a = openWebPage({
      address: base + "/a",
      profile: selected,
      onNewPage(offer) {
        // The app gets to this offer only after B has started both requests and closed itself.
        Atomics.wait(flag, 0, 0, 15_000);
        assert.equal(Atomics.load(flag, 0), 1, "A saw B close");
        assert.equal(selected.id, "studio");
        assert.equal(offer.profile, personal);
        b = offer.accept({
          onDownload: action === "absent" ? undefined : (it) => {
            trace.push("download");
            download = it;
            assert.equal(it.profile, personal);
            assert.equal(it.address, base + "/file");
            assert.equal(it.name, "sample.txt");
            void it.result.then((value) => { result = value; });
            if (action === "decline") {
              it.cancel();
            } else {
              it.save(file);
            }
          },
          onNewPage(child) {
            trace.push("child");
            assert.equal(child.profile, personal);
            c = child.accept();
          },
          onClosed() { trace.push("closed"); },
        });
        trace.push(b.state.life);
        b.close();
        b.close();
        trace.push("returned");
      },
    });
    selected = profile("studio");
    await until("closed and surviving child", () => trace.at(-1) === "closed" && c?.state.title === "who=personal", trace);
    const events = action === "absent" ? ["child"] : first ? ["download", "child"] : ["child", "download"];
    assert.deepEqual(trace, ["closed", "returned", ...events, "closed"]);
    if (action === "cancel") {
      await until("an unfinished file", async () => {
        const [staging] = await readdir(folder);
        return staging && (await readdir(join(folder, staging))).length > 0;
      }, trace);
      download.cancel();
      download.cancel();
    }
    if (["cancel", "decline", "absent"].includes(action)) {
      await until("the engine to close the unfinished response", () => Atomics.load(flag, 1), trace);
    } else if (!isComplete) {
      server.postMessage("finish");
    }
    if (action !== "absent") {
      await until("result", () => result, trace);
      const want = action === "save" || isComplete ? "saved" : action === "occupied" ? "failed" : "canceled";
      assert.equal(result, want);
    }
    if (result === "saved" || action === "occupied") {
      assert.equal(await readFile(file, "utf8"), result === "saved" ? "file from who=personal\nthe end\n" : "already here");
      await rm(file);
    }
    assert.deepEqual(await readdir(folder), []);
    assert.equal(c.state.life, "live");
    assert.equal(studio.state.title, "studio");
    console.log("PASS", action, trace.join(" "), result ?? "no handler");
  } finally {
    a?.close();
    b?.close();
    c?.close();
    studio.close();
    await server.terminate();
  }
}

if (isMainThread) {
  assert.ok(process.env.KIT_WEB_ENGINE);
  process.env.KIT_WEB_FLAGS = [
    process.env.KIT_WEB_FLAGS,
    "--ozone-platform=headless --disable-popup-blocking --disable-background-timer-throttling",
  ].filter(Boolean).join(" ");
  const folder = await mkdtemp(join(tmpdir(), "kit-test-download-"));
  try {
    for (const [first, action] of [
      [true, "save"],
      [false, "save"],
      [true, "cancel"],
      [false, "decline"],
      [true, "absent"],
      [false, "occupied"],
      [true, "small"],
    ]) {
      await trial(folder, first, action);
    }
  } finally {
    await rm(folder, { recursive: true, force: true });
  }
} else {
  serve();
}
