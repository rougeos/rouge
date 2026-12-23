// The public calls, as an app makes them, from inside a Flatpak: which helper is found, what it
// answers, and how long each takes. Bundled by trial.sh with the package's own index.ts.
import { open } from "node:fs/promises";
import { spawn } from "node:child_process";
import { PICTURE_FORMATS, readPicture, readPixels } from "../../packages/pictures/src/index.ts";

globalThis.__kitHost = { putPixels: (width, height, rgba) => ({ id: 1, release() {}, size: [width, height, rgba.length] }) };
const [mode, ...paths] = process.argv.slice(2);
const median = (values) => values.toSorted((a, b) => a - b)[Math.floor(values.length / 2)];
const round = (ms) => Math.round(ms * 10) / 10;
const spread = (values) => `${round(median(values))} (${round(Math.min(...values))} to ${round(Math.max(...values))})`;
const request = (file, more) => ({ file, size: { width: 1040, height: 650 }, fit: "contain", formats: PICTURE_FORMATS, isBackground: false, signal: new AbortController().signal, ...more });

if (mode === "kinds") {
  for (const path of paths) {
    const file = await open(path, "r");
    const { kind, format, original } = await readPicture(request(file));
    const pixels = await readPixels(request(file));
    console.log(`kinds: ${path.replace(/.*\./, ".")} ${JSON.stringify({ kind, format, original, pixels: pixels.kind })}`);
    await file.close();
  }
}

if (mode === "times") {
  const RUNS = 15;
  const started = (args) => new Promise((done) => {
    const from = performance.now();
    spawn("/usr/bin/flatpak-spawn", args, { stdio: "ignore" }).on("close", (status) => done([performance.now() - from, status]));
  });
  for (const [what, args] of [["flatpak-spawn alone, no call", ["--help"]], ["a sandbox that runs `true`", ["--sandbox", "--no-network", "--watch-bus", "--directory=/", "/usr/bin/true"]]]) {
    const all = [];
    for (let i = 0; i < RUNS; i++) all.push((await started(args))[0]);
    console.log(`times: ${what}: ${spread(all)} ms`);
  }
  for (const path of paths) {
    const file = await open(path, "r");
    const [alone, beside, facts] = [[], [], []];
    for (let i = 0; i < RUNS; i++) {
      let from = performance.now();
      const first = await readPixels(request(file));
      alone.push(performance.now() - from);
      from = performance.now();
      const second = await readPixels(request(file, { onFacts: () => facts.push(performance.now() - from) }));
      beside.push(performance.now() - from);
      if (first.kind !== "pixels" || second.kind !== "pixels") throw new Error(`${path}: ${first.kind}, ${second.kind}`);
    }
    console.log(`times: ${path.replace(/.*\//, "")}: picture alone ${spread(alone)}, with facts ${spread(beside)}, facts at ${spread(facts)} ms`);
    await file.close();
  }
}

if (mode === "cancel") {
  // Ended at every moment of a start; the script outside looks at what still runs, and when.
  const file = await open(paths[0], "r");
  for (let i = 0; i < 60; i++) {
    const showing = new AbortController();
    const answer = readPixels(request(file, { size: { width: 4000, height: 4000 }, signal: showing.signal }));
    await new Promise((done) => setTimeout(done, i));
    const from = performance.now();
    showing.abort();
    const { kind } = await answer;
    console.log(`cancel: after ${i} ms, ${kind} in ${round(performance.now() - from)} ms, at ${Date.now()}`);
    await new Promise((done) => setTimeout(done, 100));
  }
}

if (mode === "bus") {
  // `flatpak-spawn` killed at every moment of a start, the output left open: what --watch-bus ends.
  const HELPER = "/app/lib/kit/libexec/rouge/picture-helper";
  const took = [];
  for (let i = 0; i < 200; i++) {
    const file = await open(paths[0], "r");
    const child = spawn("/usr/bin/flatpak-spawn", ["--sandbox", "--no-network", "--watch-bus", "--directory=/", HELPER, "--in-flatpak", "--fit", "4000x4000"], { stdio: [file.fd, "pipe", "ignore"] });
    child.stdout.resume();
    const gone = new Promise((done) => child.on("close", () => done(true)));
    await new Promise((done) => setTimeout(done, 20 + (i % 40)));
    const from = performance.now();
    child.kill("SIGKILL");
    const isGone = await Promise.race([gone, new Promise((done) => setTimeout(done, 3000, false))]);
    took.push(isGone ? Math.round(performance.now() - from) : `after ${20 + (i % 40)} ms: never`);
    child.stdout.destroy();
    await file.close();
  }
  console.log(`bus: ms until the output closed: ${took.join(" ")}`);
}
