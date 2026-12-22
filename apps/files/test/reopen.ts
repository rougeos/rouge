// Test entry only. T486 step 1 has no second-launch handler. Wait for each
// generated marker to reach the real idle cache, then ask Files itself to open.
import { appendFileSync, existsSync } from "node:fs";
import { createRequire } from "node:module";
import { join } from "node:path";
import { setTimeout } from "node:timers/promises";
import { notifyOnNextCommit, onClosing } from "@rouge-kit/react";
import { openFilesDb } from "../src/openFilesDb.ts";
import { startFiles } from "../src/startFiles.tsx";

const root = process.env.FILES_TRIAL;
if (!root || root !== process.env.HOME || process.platform !== "linux") {
  throw new Error("Missing generated test Home");
}
const note = (event: object) => appendFileSync(join(root, "events"), JSON.stringify(event) + "\n");

const session = await startFiles(join(root, "user"), await openFilesDb(root));
onClosing(reason => note({ reason }));
note({ ready: session.cache.get("")?.entries.length });

openings: for (let i = 0; ; i++) {
  const marker = ".revision-" + i;
  while (!session.cache.get("")?.entries.some(entry => entry.name === marker)) {
    if (existsSync(join(root, "quit"))) {
      createRequire(import.meta.url)(process.env.KIT_ADDON ?? "").quit();
      break openings;
    }
    await setTimeout(20);
  }
  const count = session.cache.get("")?.entries.length;
  const { heapUsed } = process.memoryUsage();
  const start = performance.timeOrigin + performance.now();
  const presented = notifyOnNextCommit();
  await session.open();
  const { ms } = await presented;
  note({ marker, count, heapUsed, ms: ms - start });
}
