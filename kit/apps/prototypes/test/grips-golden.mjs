// The resize areas entry's port (resize-areas/grips.ts; T448) against the compositor's own code,
// point by point: the compositor's `grip` (desktop/compositor/src/grips.rs, all of it above its
// tests) and the curve it measures from (corners.rs, `sd_continuous`) are copied as they are into
// one Rust file, with stand-ins for the three Smithay types they name, compiled with rustc alone,
// and asked the same points as the port; every answer must be the same. Where rustc is (the
// build machine's container; not part of `npm test`):
//
//   node apps/prototypes/test/grips-golden.mjs [scratch folder]
//
// Prints one PASS or FAIL line with the count; exits 1 on a difference.
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { DEFAULT_GRIPS, grip } from "../resize-areas/grips.ts";

const root = new URL("../../../../desktop/compositor/src/", import.meta.url);
const dir = process.argv[2] ?? join(new URL("../../../../build/t448-golden/", import.meta.url).pathname);
mkdirSync(dir, { recursive: true });

// The compositor's code, as it is.
// (Its inner doc comments, which must open a file, left out.)
const grips = readFileSync(new URL("grips.rs", root), "utf8").split("#[cfg(test)]")[0].split("\n").filter((l) => !l.startsWith("//!")).join("\n");
const corners = readFileSync(new URL("corners.rs", root), "utf8");
const at = corners.indexOf("pub fn sd_continuous(");
const sd = corners.slice(at, corners.indexOf("\n}\n", at) + 3);
if (at < 0 || !grips.includes("use smithay::utils::{Logical, Point, Rectangle};") || !grips.includes("use crate::decorations::Part;")) {
  console.log("FAIL grips-golden: the compositor's sources are not shaped as this script reads them");
  process.exit(1);
}
const STANDINS = `
#[derive(Clone, Copy, Debug, PartialEq)] pub struct Logical;
#[derive(Clone, Copy, Debug, PartialEq)] pub struct Point<T, K> { pub x: T, pub y: T, k: std::marker::PhantomData<K> }
impl<K> From<(f64, f64)> for Point<f64, K> { fn from((x, y): (f64, f64)) -> Self { Point { x, y, k: std::marker::PhantomData } } }
#[derive(Clone, Copy, Debug, PartialEq)] pub struct Size<T> { pub w: T, pub h: T }
#[derive(Clone, Copy, Debug, PartialEq)] pub struct Rectangle<T, K> { pub loc: Point<T, K>, pub size: Size<T> }
fn rect(x: i32, y: i32, w: i32, h: i32) -> Rectangle<i32, Logical> { Rectangle { loc: Point { x, y, k: std::marker::PhantomData }, size: Size { w, h } } }
#[derive(Clone, Copy, Debug, PartialEq)] pub enum Part { Edges(u32), Bar }
`;
const MAIN = `
fn main() {
    use std::io::{BufRead, Write};
    let out = std::io::stdout();
    let mut out = std::io::BufWriter::new(out.lock());
    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap();
        let v: Vec<f64> = line.split(' ').map(|s| s.parse().unwrap()).collect();
        let g = Grips { out: v[0], inside: v[1], corner_inside: v[2], corner_reach: if v[3] < 0.0 { None } else { Some(v[3]) }, corner_min: v[4] };
        let r = rect(v[5] as i32, v[6] as i32, v[7] as i32, v[8] as i32);
        let bar = if v[10] > 0.0 { Some(rect(v[5] as i32, v[6] as i32, v[7] as i32, v[10] as i32)) } else { None };
        let part = grip(&g, r, v[9], bar, v[11] > 0.0, (v[12], v[13]).into());
        let answer = match part { None => "-".to_string(), Some(Part::Bar) => "bar".to_string(), Some(Part::Edges(e)) => e.to_string() };
        writeln!(out, "{answer}").unwrap();
    }
}
`;
const program = [
  "#![allow(dead_code)]",
  STANDINS,
  grips.replace("use smithay::utils::{Logical, Point, Rectangle};", "").replace("use crate::decorations::Part;", "").replaceAll("crate::corners::sd_continuous", "sd_continuous"),
  sd,
  MAIN,
].join("\n");
writeFileSync(join(dir, "grips_golden.rs"), program);
execFileSync("rustc", ["-O", "--edition", "2024", "-o", join(dir, "grips_golden"), join(dir, "grips_golden.rs")], { stdio: "inherit" });

// The points: every set of values, radius, size and kind of window, over a grid round the window
// that is finer than a pixel at 2 and offset from whole points.
const SETS = [
  DEFAULT_GRIPS,
  { out: 8, inside: 5, corner_inside: 14, corner_reach: 30, corner_min: 12 },
  { out: 0, inside: 0, corner_inside: 0, corner_reach: undefined, corner_min: 0 },
  { out: 16, inside: 12, corner_inside: 24, corner_reach: 64, corner_min: 64 },
  { out: 2.5, inside: 1.5, corner_inside: 3, corner_reach: undefined, corner_min: 30 },
  { out: 4, inside: 8, corner_inside: 2, corner_reach: 0, corner_min: 12 },
];
const SIZES = [[300, 200], [120, 72], [40, 40], [16, 16], [5, 40], [1, 1]];
const cases = [];
for (const g of SETS) {
  for (const radius of [18, 0, 32]) {
    for (const [w, h] of SIZES) {
      // Shaped and framed; and maximized (no grips), for the defaults only.
      for (const [bar, resizable] of g === DEFAULT_GRIPS ? [[0, 1], [28, 1], [28, 0]] : [[0, 1], [28, 1]]) {
        const step = w > 100 ? 1.37 : 0.61;
        for (let y = -g.out - 3; y < h + g.out + 3; y += step) {
          for (let x = -g.out - 3; x < w + g.out + 3; x += step) {
            // Round the edges only: past 30 points in, every window's middle is the same again.
            if (x > 30 && x < w - 30 && y > 30 && y < h - 30) {
              continue;
            }
            cases.push([g.out, g.inside, g.corner_inside, g.corner_reach ?? -1, g.corner_min, 50, 60, w, h, radius, Math.min(bar, h), resizable, 50 + x, 60 + y]);
          }
        }
      }
    }
  }
}
const rust = execFileSync(join(dir, "grips_golden"), { input: cases.map((c) => c.join(" ")).join("\n") + "\n", maxBuffer: 1 << 30 }).toString().trim().split("\n");
let differ = 0;
const examples = [];
cases.forEach((c, i) => {
  const [out, inside, corner_inside, reach, corner_min, x0, y0, w, h, radius, bar, resizable, px, py] = c;
  const g = { out, inside, corner_inside, corner_reach: reach < 0 ? undefined : reach, corner_min };
  const part = grip(g, { x: x0, y: y0, w, h }, radius, bar > 0 ? { x: x0, y: y0, w, h: bar } : undefined, resizable > 0, { x: px, y: py });
  const ours = part === undefined ? "-" : part.kind === "bar" ? "bar" : String(part.edges);
  if (ours !== rust[i]) {
    differ++;
    if (examples.length < 10) {
      examples.push(`${c.join(" ")}: compositor ${rust[i]}, port ${ours}`);
    }
  }
});
console.log(`${differ === 0 && rust.length === cases.length ? "PASS" : "FAIL"} grips-golden: ${cases.length} points, ${differ} answered otherwise by the port than by the compositor's grip${examples.length ? "\n  " + examples.join("\n  ") : ""}`);
process.exit(differ === 0 && rust.length === cases.length ? 0 : 1);
