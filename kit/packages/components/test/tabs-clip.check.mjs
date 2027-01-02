// A segmented control whose labels cross-fade cuts the leaving and arriving words at its track, at
// every width on the way, growing and shrinking, in light and dark, and its track springs to that
// width with no spring around it; with Reduce Motion the words change at once (T372; owner,
// 2027-01-02: "they should be clipped by their box"). Films tabs-clip/ with `kit-canvas film`:
// needs the native module; no compositor, on Linux a Vulkan driver.
//
//   node kit/packages/components/test/tabs-clip.check.mjs
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { readPng } from "@rouge-kit/inspect/png";

const here = dirname(fileURLToPath(import.meta.url));
const cli = join(here, "../../canvas/node/cli.mjs");
const root = mkdtempSync(join(tmpdir(), "tabs-clip-"));
process.on("exit", () => rmSync(root, { recursive: true, force: true }));
const TIMES = "0,20,40,60,80,100,130,160,200,260,320,500";
const SCALE = 2;

function film(name, entry, ...more) {
  const out = join(root, name);
  const done = spawnSync(process.execPath, [cli, "film", join(here, "tabs-clip"), "--only", `Film/${entry}`, "--press", "change", "--at", TIMES, "--measure", "tabs", "--out", out, ...more], { encoding: "utf8", timeout: 180_000 });
  assert.equal(done.status, 0, done.stderr);
  const { frames } = JSON.parse(readFileSync(join(out, "film.json"), "utf8"));
  return frames.map((f) => ({ t: f.t, track: f.rects.tabs.bounds, png: readPng(join(out, f.file)) }));
}

/** The pixels of the track's rows that differ from the ground beside it, outside the track. */
function spilled({ track: [x, y, w, h], png }) {
  const at = (i, j) => png.data.subarray((png.width * j + i) * 4, (png.width * j + i) * 4 + 3);
  const ground = at(2, Math.round((y + h / 2) * SCALE));
  let count = 0;
  for (let j = Math.ceil(y * SCALE); j < Math.floor((y + h) * SCALE); j++) {
    for (let i = 0; i < png.width; i++) {
      if (i >= (x - 1) * SCALE && i < (x + w + 1) * SCALE) continue;
      if (at(i, j).some((c, k) => Math.abs(c - ground[k]) > 2)) count++;
    }
  }
  return count;
}

/** The track's rows, over the whole width of the picture. */
function row({ track: [, y, , h], png }) {
  return Buffer.from(png.data.subarray(png.width * Math.ceil(y * SCALE) * 4, png.width * Math.floor((y + h) * SCALE) * 4));
}

for (const appearance of ["light", "dark"]) {
  for (const entry of ["Growing", "Shrinking"]) {
    const name = `${entry.toLowerCase()}.${appearance}`;
    const frames = film(name, entry, "--appearance", appearance);
    // The track springs to its new width, with no spring around it (the fixture has none).
    const widths = new Set(frames.map((f) => Math.round(f.track[2])));
    assert.ok(widths.size >= 4, `${name}: the track did not change width on the way (${[...widths].join(" ")})`);
    // The words are on their way in most frames: otherwise nothing here was looked at.
    const end = row(frames.at(-1));
    assert.ok(frames.filter((f) => !row(f).equals(end)).length >= 4, `${name}: the words did not cross-fade`);
    for (const f of frames) assert.equal(spilled(f), 0, `${name}: at ${f.t} ms something is drawn outside the track`);
    console.log(`PASS tabs-clip.${name}`);
  }
}

for (const entry of ["Growing", "Shrinking"]) {
  const name = `${entry.toLowerCase()}.reduced`;
  const frames = film(name, entry, "--reduce-motion");
  const last = frames.at(-1);
  for (const f of frames.filter((f) => f.t >= 40)) {
    assert.equal(Math.round(f.track[2]), Math.round(last.track[2]), `${name}: at ${f.t} ms the track is not at its width`);
    assert.ok(row(f).equals(row(last)), `${name}: at ${f.t} ms the words are not the new ones`);
  }
  console.log(`PASS tabs-clip.${name}`);
}
