// The app's helper (src/appHelper.ts): what the launcher named, in a worker too, and none otherwise.
import { test } from "node:test";
import assert from "node:assert/strict";
import { Worker } from "node:worker_threads";
import { appHelper } from "../src/index.ts";

test("the path the launcher named, in the app's workers too, or none", async () => {
  delete process.env.KIT_APP_HELPER;
  assert.equal(appHelper(), undefined);
  process.env.KIT_APP_HELPER = "/app/lib/app/bin/catalog-reader";
  assert.equal(appHelper(), "/app/lib/app/bin/catalog-reader");
  const index = new URL("../src/index.ts", import.meta.url).href;
  const worker = new Worker(`import(${JSON.stringify(index)}).then((m) => require("node:worker_threads").parentPort.postMessage(m.appHelper()))`, { eval: true });
  assert.equal(await new Promise((done, fail) => worker.once("message", done).once("error", fail)), "/app/lib/app/bin/catalog-reader");
});
