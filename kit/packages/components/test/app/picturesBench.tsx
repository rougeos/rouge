// The cost of off-screen pictures (test/pictures.py's bench; docs/pictures.md): run with node
// alone, a process that opens no window and only renders pictures. Each piece is rendered once
// (first), then 3 times to warm up, then 50 times; prints one JSON line with the first time, the
// median and worst of the 50 in milliseconds from the call to the pixels, and the process's
// resident size before the first picture, after each piece's first, and after the last. Then
// 1,000 more of the first piece, the resident size every 100: a size that still grows there is a
// leak, not a cache (`kbPerPictureLastHalf`, over the last 500).
import { readFileSync } from "node:fs";
import type { ReactElement } from "react";
import { renderPicture, type PictureSpec } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const RUNS = 50;
const WARM = 3;

//
// Style.
//

const Ground = tiwi.view`
  w-full
  h-full
  items-center
  justify-center
`;

const Title = tiwi.text`
  text-[13px]
  font-semibold
  text-black
`;

const Raised = tiwi.view`
  w-[160px]
  h-[160px]
  rounded-[12px]
  bg-white
  shadow-window
`;

//
// Component.
//

const PIECES: readonly { readonly name: string; readonly tree: ReactElement; readonly spec: PictureSpec }[] = [
  { name: "title-2048x128", tree: <Ground><Title>Documents — Rouge</Title></Ground>, spec: { width: 1024, height: 64, scale: 2 } },
  { name: "shadow-512x512", tree: <Ground><Raised /></Ground>, spec: { width: 256, height: 256, scale: 2 } },
];

/** The resident size after a full garbage collection (node --expose-gc), twice with a turn of
 *  the loop between, so that the pictures' buffers the script no longer holds are freed (the
 *  native module's buffers are given back by finalizers that run after a collection). */
async function settledRssKb(): Promise<number> {
  const gc = (globalThis as { gc?: () => void }).gc;
  for (let i = 0; i < 2; i++) {
    gc?.();
    await new Promise(r => setImmediate(r));
  }
  return rssKb();
}

function rssKb(): number {
  try {
    const m = /VmRSS:\s+(\d+)/.exec(readFileSync("/proc/self/status", "utf8"));
    if (m) return Number(m[1]);
  } catch {}
  return Math.round(process.memoryUsage().rss / 1024);
}

async function timed(tree: ReactElement, spec: PictureSpec): Promise<number | string> {
  const t0 = performance.now();
  try {
    await renderPicture(tree, spec);
    return performance.now() - t0;
  } catch (e) {
    return String((e as Error)?.message ?? e);
  }
}

async function main() {
  const before = await settledRssKb();
  const out: Record<string, unknown> = { rssKbBefore: before };
  for (const p of PIECES) {
    const first = await timed(p.tree, p.spec);
    out[`rssKbAfterFirst-${p.name}`] = await settledRssKb();
    if (typeof first === "string") {
      out[p.name] = { failed: first };
      continue;
    }
    for (let i = 0; i < WARM; i++) await timed(p.tree, p.spec);
    const ms: number[] = [];
    for (let i = 0; i < RUNS; i++) ms.push((await timed(p.tree, p.spec)) as number);
    ms.sort((a, b) => a - b);
    out[p.name] = { firstMs: +first.toFixed(2), medianMs: +ms[RUNS >> 1].toFixed(2), worstMs: +ms[RUNS - 1].toFixed(2) };
  }
  out.rssKbAfter = await settledRssKb();
  // The curve over 1,000 more of the first piece, a point every 100: flat is no leak.
  const curve: number[] = [];
  for (let i = 1; i <= 1000; i++) {
    await timed(PIECES[0].tree, PIECES[0].spec);
    if (i % 100 === 0) curve.push(await settledRssKb());
  }
  out.rssKbEvery100 = curve;
  // The slope over the last half: past the step glibc's allocator takes as it keeps the freed
  // pixel buffers' arena (docs/pictures.md, "Memory"), what still grows.
  out.kbPerPictureLastHalf = +((curve[curve.length - 1] - curve[4]) / 500).toFixed(2);
  // Where it is: JavaScript's heap and its buffers, the rest is native.
  const m = process.memoryUsage();
  out.jsHeapKb = Math.round(m.heapUsed / 1024);
  out.jsExternalKb = Math.round(m.external / 1024);
  process.stdout.write(JSON.stringify(out) + "\n");
  process.exit(0);
}

void main();
