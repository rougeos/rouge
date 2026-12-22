// Private synthetic host. One child and one outstanding edit per page. Closing a page
// invalidates its callbacks even if a replacement uses the same revision numbers.
import { spawn } from "node:child_process";
import { fileURLToPath } from "node:url";
import { receive } from "./lines.mjs";

export function openSession(onState, scenario = "confirm", timeout = 2000) {
  const child = spawn(process.execPath, [fileURLToPath(new URL("./child.mjs", import.meta.url)), scenario],
    { stdio: ["pipe", "pipe", "inherit"] });
  let closed = false;
  let revision = -1;
  let isChecked = false;
  let requested;
  let timer = setTimeout(fail, 2000);

  function close() {
    closed = true;
    clearTimeout(timer);
    child.kill("SIGKILL");
  }

  function fail() {
    if (!closed) {
      close();
      onState({ revision, isChecked, status: "unavailable" });
    }
  }

  child.once("exit", fail);
  child.once("error", fail);
  child.stdin.on("error", fail);
  child.stdout.once("end", fail);
  receive(child.stdout, reply => {
    if (closed) {
      return;
    }
    const first = revision === -1;
    const refused = reply.status === "refused";
    const expected = first || refused ? isChecked : requested;
    if (reply.version !== 1 || Object.keys(reply).length !== 4 || reply.revision !== revision + 1 ||
        (first ? refused : requested === undefined) || reply.isChecked !== expected ||
        (!refused && reply.status !== (expected ? "on" : "off"))) {
      fail();
      return;
    }
    clearTimeout(timer);
    revision = reply.revision;
    isChecked = reply.isChecked;
    requested = undefined;
    onState({ revision, isChecked, status: reply.status });
  }, fail);

  onState({ revision, isChecked, status: "loading" });
  return {
    close,
    change(value) {
      if (closed || revision < 0 || requested !== undefined || value !== !isChecked) {
        return;
      }
      requested = value;
      timer = setTimeout(fail, timeout);
      child.stdin.write(JSON.stringify({ version: 1, revision, isChecked: value }) + "\n");
      onState({ revision, isChecked: value, status: "pending" });
    },
  };
}
