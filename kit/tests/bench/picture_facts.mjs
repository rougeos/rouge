#!/usr/bin/env node
// How soon a program knows a picture's own size (T912): from the start of the picture helper's
// process to its line, for the facts alone, and what asking for them beside the picture costs it.
//
//   node tests/bench/picture_facts.mjs PHOTO [PHOTO ...]        HELPER= another program than the system's
//
// It needs Node and the helper alone, on the base's image. Three ways for each photo, in turn, ROUNDS
// times: the facts alone; the picture alone, at Quick Look's size on a display at scale 2; and both
// started together. A minute at most for four photos.
import { spawn } from "node:child_process";
import { closeSync, openSync, statSync } from "node:fs";
import { basename } from "node:path";

const HELPER = process.env.HELPER ?? "/usr/libexec/rouge/picture-helper";
const ROUNDS = 12;
const PICTURE = ["--fit", "1040x650"];

/** One run: when its line had come, when it had gone, and how long the start held this thread. */
function run(photo, args) {
  return new Promise((resolve, reject) => {
    const file = openSync(photo, "r");
    const from = performance.now();
    const child = spawn(HELPER, [...args, "--page", "1"], { stdio: [file, "pipe", "inherit"] });
    const held = performance.now() - from;
    let line;
    let text = "";
    child.on("error", reject);
    child.stdout.on("data", (piece) => {
      if (line !== undefined) return;
      const end = piece.indexOf(10);
      text += piece.toString("utf8", 0, end < 0 ? piece.length : end);
      if (end >= 0) line = performance.now() - from;
    });
    child.on("close", (status) => {
      closeSync(file);
      if (status !== 0) reject(new Error(`${basename(photo)}, ${args.join(" ")}: status ${status}: ${text}`));
      else resolve({ line, gone: performance.now() - from, held, original: JSON.parse(text).original });
    });
  });
}

const of = (values) => {
  const sorted = values.toSorted((a, b) => a - b);
  return `${sorted[Math.floor(sorted.length / 2)].toFixed(1).padStart(6)} (${sorted[0].toFixed(1)} to ${sorted.at(-1).toFixed(1)})`.padEnd(26);
};

const photos = process.argv.slice(2);
if (photos.length === 0) {
  console.error("usage: picture_facts.mjs PHOTO [PHOTO ...]");
  process.exit(2);
}
console.log(`ms, the middle of ${ROUNDS} (least to most); the first of each apart`);
for (const photo of photos) {
  const rounds = [];
  for (let i = 0; i <= ROUNDS; i++) {
    const facts = await run(photo, ["--facts"]);
    const picture = await run(photo, PICTURE);
    const [besideFacts, besidePicture] = await Promise.all([run(photo, ["--facts"]), run(photo, PICTURE)]);
    rounds.push({ facts, picture, besideFacts, besidePicture });
  }
  const [first, ...rest] = rounds;
  const { width, height, unit } = first.facts.original;
  console.log(`\n${basename(photo)}: ${width} x ${height} ${unit}, ${(statSync(photo).size / 1e6).toFixed(1)} MB`);
  console.log(`  facts alone, to their line      ${of(rest.map((r) => r.facts.line))} first ${first.facts.line.toFixed(1)}`);
  console.log(`  picture alone, to its end       ${of(rest.map((r) => r.picture.gone))} first ${first.picture.gone.toFixed(1)}`);
  console.log(`  together: facts, to their line  ${of(rest.map((r) => r.besideFacts.line))}`);
  console.log(`  together: picture, to its end   ${of(rest.map((r) => r.besidePicture.gone))}`);
  console.log(`  this thread held by one start   ${of(rest.map((r) => r.facts.held))}`);
}
