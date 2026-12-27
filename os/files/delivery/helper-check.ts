// TEST only (task T2068): put into the TEST app by os/elements/delivery/test-app.bst, so that test
// DL1 sees the installed app find its helper with appHelper() and start it by the rule of
// kit/docs/app-helper.md. It reads the catalogue that the test puts in the app's own data folder,
// once whole and once cut short, and says what came of it in one line of the app's journal.
import { spawnSync } from "node:child_process";
import { closeSync, existsSync, openSync, readFileSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { appHelper } from "@rouge-kit/system";

const data = join(homedir(), ".var/app/com.rougeos.TestSample/data");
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

if (path !== undefined && existsSync(join(data, "catalog.xml.gz"))) {
  writeFileSync(join(data, "cut.xml.gz"), readFileSync(join(data, "catalog.xml.gz")).subarray(0, -1));
  console.log(`T2068 helper: ${JSON.stringify({ path, whole: read("catalog.xml.gz"), cut: read("cut.xml.gz") })}`);
} else {
  console.log(`T2068 helper: ${JSON.stringify({ path: path ?? null })}`);
}
