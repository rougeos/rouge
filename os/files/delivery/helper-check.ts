// TEST only (task T2068): put into the TEST app by os/elements/delivery/test-app.bst, so that test
// DL1 sees the installed app find its helper with appHelper() and start it by the rule of
// kit/docs/app-helper.md. It reads the catalogue that the test puts in the app's own data folder,
// once whole and once cut short, and writes what came of it to helper.json beside it.
import { spawnSync } from "node:child_process";
import { closeSync, existsSync, openSync, readFileSync, renameSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { appFolders, appHelper } from "@rouge-kit/system";

// The app's own data folder, the one place of the person's it can write.
const data = appFolders().data!;
const path = appHelper();

function read(name: string) {
  const file = openSync(join(data, name), "r");
  const child = spawnSync(path!, [String(process.pid)], {
    cwd: "/", env: {}, stdio: ["ignore", "pipe", "ignore", file], timeout: 10_000, killSignal: "SIGKILL",
  });
  closeSync(file);
  const lines = String(child.stdout ?? "").split("\n").filter(Boolean);
  // The rows of this app, and the last line, the reader's count.
  return {
    status: child.status, signal: child.signal,
    rows: lines.filter(line => line.includes("com.rougeos.TestSample")), last: lines.at(-1),
  };
}

// Written whole and then named, so that the test never reads half of it.
function say(what: object) {
  writeFileSync(join(data, "helper.tmp"), JSON.stringify(what));
  renameSync(join(data, "helper.tmp"), join(data, "helper.json"));
}

if (path !== undefined && existsSync(join(data, "catalog.xml.gz"))) {
  writeFileSync(join(data, "cut.xml.gz"), readFileSync(join(data, "catalog.xml.gz")).subarray(0, -1));
  say({ path, whole: read("catalog.xml.gz"), cut: read("cut.xml.gz") });
} else {
  say({ path: path ?? null });
}
