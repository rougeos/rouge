#!/usr/bin/env node
// A program in the picture helper's place. The open file it is given says what it does: a JSON list
// of steps, and where to note its arguments. It reads the file from its start, as the helper does,
// wherever the caller's own reading has come to.
import { appendFileSync, readSync, writeSync } from "node:fs";

const buffer = Buffer.alloc(1 << 20);
const { note, steps } = JSON.parse(buffer.toString("utf8", 0, readSync(0, buffer, 0, buffer.length, 0)));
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

for (const [what, value, fill] of steps) {
  if (what === "line") write(Buffer.from(`${JSON.stringify(value)}\n`));
  if (what === "text") write(Buffer.from(value));
  if (what === "bytes") write(Buffer.alloc(value, fill ?? 0));
  if (what === "wait") await new Promise((done) => setTimeout(done, value));
  if (what === "endless") for (;;) write(Buffer.alloc(65536));
  if (what === "exit") process.exit(value);
}
