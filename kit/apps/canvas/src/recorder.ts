// The switch recorder: one JSON line for every change of entry and for every hot update, written
// to KIT_CANVAS_SWITCH_LOG (open-mac passes build/kit-mac/switches.jsonl; with no path there is no
// file). On only in dev mode, where the launcher (kit-canvas dev) has checked that the path is in
// the project. tests/bench/switches-report.py reads it.
//
// A switch line: the wall time, the entry left and the entry opened, the stages from the press to
// the frame on screen (handler, React render, React commit, encode, apply, then the renderer: the
// rest up to the presented frame), bytes and ops, and the longest stage by name. A hot update
// line: the files and the time from the save to the frame.
//
// Lines are kept in memory and appended every 250 ms with an asynchronous write, so neither this
// thread nor the drawing thread waits on the disk. The file is capped (1 MB; KIT_CANVAS_SWITCH_LOG_CAP
// for checks): past the cap it is renamed to `.1`, replacing the previous one, and starts again.
// A failed write is dropped after one warning.
import { appendFile, mkdir, rename, stat } from "node:fs/promises";
import { dirname } from "node:path";
import { recordInputs, type InputTiming } from "@rouge-kit/react";

const path = process.env.NODE_ENV !== "production" ? process.env.KIT_CANVAS_SWITCH_LOG : undefined;
const cap = Number(process.env.KIT_CANVAS_SWITCH_LOG_CAP) || 1 << 20;

const r1 = (x: number) => Math.round(x * 10) / 10;

let buffer: string[] = [];
let size = -1; // unknown until the first write
let timer: ReturnType<typeof setTimeout> | undefined;
let warned = false;
let writing = false;

function push(o: object) {
  buffer.push(JSON.stringify(o) + "\n");
  timer ??= setTimeout(flush, 250);
}

async function flush() {
  timer = undefined;
  if (writing || !path) return; // the write in progress schedules the next
  writing = true;
  const chunk = buffer.join("");
  buffer = [];
  try {
    if (size < 0) {
      await mkdir(dirname(path), { recursive: true });
      size = await stat(path).then((s) => s.size, () => 0);
    }
    if (size > 0 && size + chunk.length > cap) {
      await rename(path, path + ".1");
      size = 0;
    }
    await appendFile(path, chunk);
    size += Buffer.byteLength(chunk);
  } catch (e) {
    if (!warned) console.error("canvas: the switch recorder could not write, and drops what it records:", (e as Error).message);
    warned = true;
  } finally {
    writing = false;
    if (buffer.length) timer ??= setTimeout(flush, 250);
  }
}

// The change of entry the next press or key is timed for: set by the canvas when its selection
// changes, inside the handler of that press or key.
let pending: { from: string | null; to: string; at: number } | null = null;

/** The canvas's selection changes from `from` to `to` (called from the press or key handler). */
export function noteSwitch(from: string | null, to: string) {
  if (!path || from === to) return;
  pending = { from, to, at: performance.timeOrigin + performance.now() };
}

function onInput(t: InputTiming) {
  const p = pending;
  // The press or key whose handler made the change: its handler ran from `at` to `at + handlerMs`.
  if (!p || p.at < t.at - 1 || p.at > t.at + t.handlerMs + 1) return;
  pending = null;
  const react = t.commitMs - t.encodeMs - t.applyMs;
  const stages: Record<string, number> = {
    handler: t.handlerMs, render: t.renderMs, commit: react, encode: t.encodeMs, apply: t.applyMs,
    renderer: t.totalMs - t.handlerMs - t.renderMs - t.commitMs,
  };
  const longest = Object.entries(stages).reduce((a, b) => (b[1] > a[1] ? b : a))[0];
  push({
    kind: "switch", time: new Date(t.at).toISOString(), from: p.from, to: p.to, input: t.t,
    handlerMs: r1(stages.handler), renderMs: r1(stages.render), commitMs: r1(stages.commit), encodeMs: r1(stages.encode),
    applyMs: r1(stages.apply), rendererMs: r1(stages.renderer), presentedMs: r1(t.totalMs), longest, bytes: t.bytes, ops: t.ops,
  });
}

if (path) {
  recordInputs(onInput);
  (globalThis as { __kitHotApplied?: (h: { files: string[]; saveToFrameMs: number | null; notifyToFrameMs?: number; unchanged?: boolean }) => void }).__kitHotApplied = (h) =>
    push({ kind: "hot", time: new Date().toISOString(), files: h.files, saveToFrameMs: h.saveToFrameMs, notifyToFrameMs: h.notifyToFrameMs ?? null, unchanged: !!h.unchanged });
}
