// T2544. Keep the installed entry and both desktop actions. The two in-process
// readers alone need a fixture outside Kit's fake helper (see check.py).
import { existsSync, readFileSync, watchFile, unwatchFile } from "node:fs";
import { join, resolve } from "node:path";
import { mock } from "node:test";
import { apps } from "@rouge-kit/system";
import { observeRunningApps } from "@rouge-kit/system/testing";

const { HOME, KIT_SYSTEM_HELPER, FAKE_HELPER_PLAN } = process.env;
if (process.platform !== "linux" || !HOME || !FAKE_HELPER_PLAN ||
  KIT_SYSTEM_HELPER !== resolve("../../kit/packages/system/test/fakeHelper.mjs") ||
  !existsSync(KIT_SYSTEM_HELPER) || !existsSync(FAKE_HELPER_PLAN)) {
  throw new Error("Task Manager's Linux check requires its disposable account and Kit's fake helper.");
}

mock.method(apps.running, "observe", (read, unavailable) =>
  observeRunningApps(read, unavailable, { folder: join(HOME, "app.slice"), interval: 100 }));

// A replacement while the confirmation is open need not change the totals.
mock.method(apps.copies, "observe", read => {
  const file = join(HOME, "copies.json");
  const refresh = () => read(JSON.parse(readFileSync(file, "utf8")));
  watchFile(file, { interval: 50 }, refresh);
  const first = setImmediate(refresh);
  return () => {
    clearImmediate(first);
    unwatchFile(file, refresh);
  };
});

await import("../src/main.tsx");
