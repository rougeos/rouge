#!/usr/bin/env node
// A program in the picture helper's place. The open file it is given says what it does: a JSON list
// of steps, and where to note its arguments; `facts` are the steps of one started with `--facts`.
// It reads the file from its start, as the helper does,
// wherever the caller's own reading has come to.
import { spawn } from "node:child_process";
import { appendFileSync, readFileSync, readSync, writeSync } from "node:fs";

const buffer = Buffer.alloc(1 << 20);
const { note, steps, facts } = JSON.parse(buffer.toString("utf8", 0, readSync(0, buffer, 0, buffer.length, 0)));
appendFileSync(note, `${JSON.stringify({ pid: process.pid, args: process.argv.slice(2) })}\n`);

/** The whole of it, on a pipe that takes only a part at a time. */
function write(bytes) {
  for (let at = 0; at < bytes.length;) {
    try {
      at += writeSync(1, bytes, at);
    } catch (error) {
      if (error.code !== "EAGAIN") process.exit(1);
    }
  }
}

for (const [what, value, fill] of process.argv.includes("--facts") ? facts : steps) {
  if (what === "line") write(Buffer.from(`${JSON.stringify(value)}\n`));
  if (what === "text") write(Buffer.from(value));
  if (what === "error") writeSync(2, value);
  if (what === "use the file") {
    // What a decoder that was taken over could do with the open file it was given.
    readSync(0, Buffer.alloc(10), 0, 10, null);
    let isWritten = true;
    try {
      writeSync(0, "x", 0);
    } catch {
      isWritten = false;
    }
    const flags = Number.parseInt(/^flags:\s*(\d+)/m.exec(readFileSync("/proc/self/fdinfo/0", "utf8"))[1], 8);
    appendFileSync(note, `${JSON.stringify({ isWritten, access: flags & 3 })}\n`);
  }
  if (what === "bytes") write(Buffer.alloc(value, fill ?? 0));
  if (what === "wait") await new Promise((done) => setTimeout(done, value));
  if (what === "leave") {
    // Another process that keeps the output open after this one has gone.
    const left = spawn(process.execPath, ["-e", "setTimeout(() => {}, 60000)"], { detached: true, stdio: ["ignore", 1, "ignore"] });
    appendFileSync(note, `${JSON.stringify({ pid: left.pid, isLeft: true })}\n`);
  }
  if (what === "endless") for (;;) write(Buffer.alloc(65536));
  if (what === "exit") process.exit(value);
}
