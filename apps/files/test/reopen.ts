// Test entry only. Isolate in-process timing from the CLI. Wait for each
// marker to reach the idle cache or rename it synchronously before opening.
import { appendFileSync, existsSync, renameSync } from "node:fs";
import { createRequire } from "node:module";
import { join } from "node:path";
import { setTimeout } from "node:timers/promises";
import { notifyOnNextCommit, onClosing } from "@rouge-kit/react";
import { appFolders } from "@rouge-kit/system";
import { openFilesDb } from "../src/openFilesDb.ts";
import { startFiles } from "../src/startFiles.tsx";

const root = process.env.FILES_TRIAL;
if (!root || root !== process.env.HOME || process.platform !== "linux") {
  throw new Error("Missing generated test Home");
}
if (appFolders().data !== join(root, "apps", process.env.KIT_APP_ID ?? "", "data")) {
  throw new Error("Missing generated test data folder");
}
const note = (event: object) => appendFileSync(join(root, "events"), JSON.stringify(event) + "\n");

const session = await startFiles(join(root, "files"), await openFilesDb());
onClosing(reason => note({ reason }));
note({ ready: session.cache.get("")?.entries.length });

openings: for (let i = 0; ; i++) {
  const marker = ".revision-" + i;
  while (!session.cache.get("")?.entries.some(entry => entry.name === marker)) {
    if (existsSync(join(root, "rename-" + i))) {
      // An immediate open races the watch callback in the same JS turn.
      renameSync(join(root, "files", ".revision-" + (i - 1)), join(root, "files", marker));
      break;
    }
    if (existsSync(join(root, "quit"))) {
      createRequire(import.meta.url)(process.env.KIT_ADDON ?? "").quit();
      break openings;
    }
    await setTimeout(20);
  }
  const before = session.cache.get("");
  const ready = before?.entries.some(entry => entry.name === marker);
  const { heapUsed } = process.memoryUsage();
  const start = performance.timeOrigin + performance.now();
  const presented = notifyOnNextCommit();
  await session.open();
  const { ms } = await presented;
  note({ marker, ready, count: before?.entries.length, heapUsed, ms: ms - start });
}
