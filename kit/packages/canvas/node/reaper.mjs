// Nothing of an off-screen run stays behind, however the run ends (T2924). A run that is stopped by a
// signal ends its programs itself; one that is killed, or dies with its own parent, cannot. So a
// program of its own, in a group of its own, holds a pipe from the run: when the pipe closes without
// a "done", the run is gone, and it ends what the run started.
import { spawn } from "node:child_process";

const REAP = `
const { rmSync } = require("node:fs");
const { pids, folders } = JSON.parse(process.argv[1]);
let said = "";
process.stdin.on("data", (d) => { said += d; });
process.stdin.on("end", () => {
  if (said.includes("done")) return;
  for (const pid of pids) try { process.kill(pid, "SIGKILL"); } catch {}
  for (const dir of folders) try { rmSync(dir, { recursive: true, force: true }); } catch {}
});
`;

/** Watches over these programs (a negative number: a process group) and temporary folders until
 *  `done` is called. */
export function watchOver(pids, folders) {
  const child = spawn(process.execPath, ["-e", REAP, JSON.stringify({ pids: pids.filter(Boolean), folders })], { stdio: ["pipe", "ignore", "ignore"], detached: true });
  child.unref();
  child.stdin.unref?.();
  child.stdin.on("error", () => {});
  return { done: () => { if (!child.stdin.writableEnded) child.stdin.end("done"); } };
}
