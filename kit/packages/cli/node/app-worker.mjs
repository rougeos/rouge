// A built app's worker thread (launch.mjs, the worker model): loads the app's bundle, and ends the
// start when the bundle fails while loading (start-failure.mjs, T384). The bundle runs in this
// thread as it would as the worker's own file: the same workerData, argv and environment.
import { workerData } from "node:worker_threads";
import { createRequire } from "node:module";
import { pathToFileURL } from "node:url";
import { failStart } from "./start-failure.mjs";

try {
  await import(pathToFileURL(workerData.bundle).href);
} catch (e) {
  failStart(createRequire(import.meta.url)(process.env.KIT_ADDON), "start", `the app's bundle ${workerData.bundle} failed to load`, e);
}
