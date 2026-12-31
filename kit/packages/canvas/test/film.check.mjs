// `kit-canvas film` on a movement known to the pixel (film/glide.canvas.tsx): the positions at their
// times, two runs the same pictures, and nothing left running after a success, an error, a kill or
// the death of the program that started it. Needs the native module, and on Linux sway.
//
//   node kit/packages/canvas/test/film.check.mjs
import assert from "node:assert/strict";
import { execFileSync, spawn, spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const cli = join(here, "../node/cli.mjs");
const root = mkdtempSync(join(tmpdir(), "film-check-"));
const temp = join(root, "tmp");
mkdirSync(temp);
const env = { ...process.env, TMPDIR: temp };

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const args = (only, out, ...more) => [cli, "film", join(here, "film"), "--only", only, "--out", join(root, out), ...more];
const run = (...a) => spawnSync(process.execPath, args(...a), { env, encoding: "utf8", timeout: 180_000 });
/** The processes that name this check's own folder: what a run started. */
const left = () => execFileSync("ps", ["-axww", "-o", "pid=,command="], { encoding: "utf8" }).split("\n").filter((l) => l.includes(temp));

async function gone(what) {
  for (let i = 0; i < 100 && left().length; i++) await sleep(100);
  assert.deepEqual(left(), [], `processes left after ${what}`);
  console.log(`PASS film.no-process.${what}`);
}

/** The square's x in each frame, from where it starts. */
function positions(out) {
  const { frames } = JSON.parse(readFileSync(join(root, out, "film.json"), "utf8"));
  const x = frames.map((f) => f.rects.square.bounds[0]);
  return x.map((v) => v - x[0]);
}

const PACE = ["--every", "50ms", "--for", "500ms", "--measure", "square"];
const EXPECTED = Array.from({ length: 11 }, (_, i) => Math.min(200, i * 25));

function assertGlides(out) {
  const seen = positions(out);
  assert.equal(seen.length, EXPECTED.length);
  for (const [i, x] of seen.entries()) assert.ok(Math.abs(x - EXPECTED[i]) <= 1, `${out}: at ${i * 50} ms the square is at ${x}, not ${EXPECTED[i]} (${seen.join(" ")})`);
}

try {
  for (const [name, only, ...trigger] of [["pressed", "Film/Pressed", "--press", "track"], ["appearing", "Film/Appearing"]]) {
    const first = run(only, `${name}-1`, ...PACE, ...trigger);
    assert.equal(first.status, 0, first.stderr);
    process.stdout.write(first.stderr.split("\n").filter((l) => l.includes("frames to")).join("\n") + "\n");
    assertGlides(`${name}-1`);
    console.log(`PASS film.times.${name}`);
    await gone(`success-${name}`);
    assert.equal(run(only, `${name}-2`, ...PACE, ...trigger).status, 0);
    for (let i = 0; i < EXPECTED.length; i++) {
      const file = `frame-${String(i).padStart(3, "0")}.png`;
      assert.ok(readFileSync(join(root, `${name}-1`, file)).equals(readFileSync(join(root, `${name}-2`, file))), `${name}: two runs differ in ${file}`);
    }
    console.log(`PASS film.same-twice.${name}`);
    assert.ok(existsSync(join(root, `${name}-1`, "strip.png")));
  }

  const failed = run("Film/Nothing", "failed", ...PACE);
  assert.equal(failed.status, 1, failed.stderr);
  await gone("error");

  const long = ["--every", "16ms", "--for", "8000ms"];
  const started = async (out) => {
    for (let i = 0; i < 1200 && !existsSync(join(root, out, "frame-001.png")); i++) await sleep(50);
    assert.ok(existsSync(join(root, out, "frame-001.png")), `${out}: no frame came`);
  };
  const killed = spawn(process.execPath, args("Film/Pressed", "killed", ...long, "--press", "track"), { env, stdio: "ignore" });
  await started("killed");
  assert.ok(left().length > 0, "the check does not see the run's processes");
  killed.kill("SIGKILL");
  await gone("kill");

  // Its parent dies: the film ends by itself.
  const parent = spawn("sh", ["-c", `"$0" "$@" & wait`, process.execPath, ...args("Film/Pressed", "orphan", ...long, "--press", "track")], { env, stdio: "ignore" });
  await started("orphan");
  parent.kill("SIGKILL");
  await gone("parent-gone");
} finally {
  for (const line of left()) try { process.kill(Number(line.trim().split(/\s+/)[0]), "SIGKILL"); } catch {}
  if (process.env.FILM_CHECK_KEEP) console.log(`kept ${root}`);
  else rmSync(root, { recursive: true, force: true });
}
