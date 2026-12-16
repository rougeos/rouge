#!/usr/bin/env node
// Runs on the host (started by `open`): watches folders and copies each change into the VM over
// one long-lived SSH connection, so an edit reaches the guest's disk a few milliseconds after it
// is saved and the canvas's hot reload picks it up there. The file's modification time is kept,
// so the canvas can report the time from the save on the host to the new frame on the VM.
//
//   CANVAS_SSH='["ssh", ...options, "user@host"]' sync-watch.mjs HOSTDIR=GUESTDIR ...
//
// GUESTDIR is relative to the guest's home. Deletions are copied too. Build output and
// dependencies are skipped, as in the initial rsync.
import { spawn } from "node:child_process";
import { watch, statSync, readFileSync } from "node:fs";
import { join, sep } from "node:path";

const ssh = JSON.parse(process.env.CANVAS_SSH ?? "null");
if (!ssh) throw new Error("CANVAS_SSH is not set");
const maps = process.argv.slice(2).map((a) => {
  const i = a.indexOf("=");
  return { host: a.slice(0, i).replace(/\/$/, ""), guest: a.slice(i + 1).replace(/\/$/, "") };
});

const SKIP = /(^|\/)(node_modules|target|dist|\.git|\.ext|\.vite)(\/|$)|^tests\/(results|run)\/|^fonts\/files\/|\.db(-wal|-shm)?$|(^|\/)\.DS_Store$|~$|\.swp$/;

// The receiver, in the guest: a header line, then the bytes. Writes go to a temporary file that
// is renamed over the target, so the watcher in the guest never sees half a file.
const RECEIVER = String.raw`
import json, os, sys
home = os.path.expanduser("~")
tmpdir = os.path.join(home, ".kit-canvas", "incoming")
os.makedirs(tmpdir, exist_ok=True)
inp = sys.stdin.buffer
while True:
    line = inp.readline()
    if not line:
        break
    h = json.loads(line)
    p = os.path.join(home, h["path"])
    try:
        if h["op"] == "write":
            data = inp.read(h["size"])
            os.makedirs(os.path.dirname(p), exist_ok=True)
            tmp = os.path.join(tmpdir, "file")
            with open(tmp, "wb") as f:
                f.write(data)
            os.utime(tmp, ns=(h["mtime_ns"], h["mtime_ns"]))
            os.replace(tmp, p)
        elif h["op"] == "delete":
            if os.path.isfile(p):
                os.remove(p)
        sys.stdout.write("ok\n"); sys.stdout.flush()
    except Exception as e:
        sys.stderr.write("sync: %s: %s\n" % (h.get("path"), e)); sys.stderr.flush()
`;

let child;
function connect() {
  // The remote shell sees only base64 text, so no quoting can go wrong.
  const code = Buffer.from(RECEIVER).toString("base64");
  child = spawn(ssh[0], [...ssh.slice(1), `python3 -u -c 'import base64; exec(base64.b64decode("${code}"))'`], { stdio: ["pipe", "ignore", "inherit"] });
  child.on("exit", (code) => {
    log(`the connection to the VM closed (${code}); reconnecting`);
    setTimeout(connect, 1000);
  });
}
connect();

function log(s) {
  process.stdout.write(`[sync ${new Date().toISOString().slice(11, 23)}] ${s}\n`);
}

const pending = new Map();
function changed(map, rel) {
  if (!rel || SKIP.test(rel)) return;
  const key = `${map.host}/${rel}`;
  clearTimeout(pending.get(key));
  pending.set(key, setTimeout(() => {
    pending.delete(key);
    send(map, rel);
  }, 15));
}

function send(map, rel) {
  const src = join(map.host, rel);
  const path = `${map.guest}/${rel.split(sep).join("/")}`;
  let st;
  try { st = statSync(src, { bigint: true }); } catch { st = null; }
  if (!st) {
    child.stdin.write(JSON.stringify({ op: "delete", path }) + "\n");
    log(`deleted ${rel}`);
    return;
  }
  if (!st.isFile()) return;
  let data;
  try { data = readFileSync(src); } catch { return; }
  child.stdin.write(JSON.stringify({ op: "write", path, size: data.length, mtime_ns: Number(st.mtimeNs) }) + "\n");
  child.stdin.write(data);
  log(`${rel} (${data.length} bytes, ${Date.now() - Number(st.mtimeMs)} ms after the save)`);
}

for (const map of maps) {
  watch(map.host, { recursive: true }, (_ev, name) => changed(map, name && String(name)));
  log(`watching ${map.host} -> ~/${map.guest}`);
}
