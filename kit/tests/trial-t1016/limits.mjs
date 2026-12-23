// What the package's own file does at its limits, inside a Flatpak (trial.sh).
import { spawn, spawnSync } from "node:child_process";
import { setTimeout as sleep } from "node:timers/promises";
import { closeSync, openSync } from "node:fs";
import { open } from "node:fs/promises";
import { askHelper, helperInFlatpak } from "../src/helper.ts";

const [mode, path, program] = process.argv.slice(2);
const HELPER = "/app/lib/kit/libexec/rouge/picture-helper";
const request = (file, more) => ({ file, size: { width: 30, height: 30 }, fit: "contain", formats: ["png"], isBackground: false, signal: new AbortController().signal, ...more });

if (mode === "environment") {
  // Two invented variables, one set by the app and one it was started with. Only whether each is there.
  const env = { ...process.env, TRIAL_APP: "1" };
  for (const name of ["TRIAL_APP", "TRIAL_RUN"]) console.log(`environment: ${name} in the app itself: ${spawnSync("/usr/bin/printenv", [name], { env, encoding: "utf8" }).stdout.trim() === "1"}`);
  for (const more of [[], ["--clear-env"]]) for (const name of ["TRIAL_APP", "TRIAL_RUN"]) {
    const { stdout, status } = spawnSync("/usr/bin/flatpak-spawn", ["--sandbox", "--no-network", "--directory=/", ...more, "/usr/bin/printenv", name], { env, encoding: "utf8" });
    console.log(`environment: ${name} ${more.join(" ")}: ${stdout.trim() === "1" ? "arrives" : `is not there (status ${status})`}`);
  }
}

if (mode === "hung") {
  const file = await open(path, "r");
  for (const isCanceled of [true, false]) {
    const showing = new AbortController();
    const from = performance.now();
    const why = [];
    const answer = askHelper(helperInFlatpak(program), request(file, { signal: showing.signal }), (reason) => why.push(reason), 4000);
    if (isCanceled) setTimeout(() => showing.abort(), 500);
    const { kind } = await answer;
    console.log(`hung: ${program.replace(/.*\//, "")}, ${isCanceled ? "canceled at 500 ms" : "left alone"}: ${kind} after ${Math.round(performance.now() - from)} ms of 4000 ${why.join()}`);
  }
}

if (mode === "signals") {
  // Which signal, sent to flatpak-spawn, ends what the portal started: a program that would go on.
  for (const more of [[], ["--watch-bus"]]) for (const signal of ["SIGTERM", "SIGINT", "SIGHUP", "SIGQUIT", "SIGKILL"]) {
    const child = spawn("/usr/bin/flatpak-spawn", ["--sandbox", "--no-network", "--directory=/", ...more, ...program.split(" ")], { stdio: ["ignore", "pipe", "pipe"] });
    let closed;
    child.on("close", (status, by) => { closed ??= `its pipes closed after ${Math.round(performance.now() - from)} ms (status ${status}, ${by})`; });
    child.stdout.resume(); child.stderr.resume();
    await sleep(1000);
    const from = performance.now();
    child.kill(signal);
    await sleep(2500);
    console.log(`signals: ${signal} ${more.join()} ${program.replace(/.*\//, "")}: ${closed ?? "still running after 2500 ms"}`);
  }
  process.exit(); // what is left holds its pipes
}

if (mode === "descriptors") {
  const file = await open(path, "r");
  const kinds = [];
  for (let left = 0; left <= 12; left++) {
    const taken = [];
    try { for (;;) taken.push(openSync("/dev/null", "r")); } catch {}
    for (const fd of taken.splice(0, left)) closeSync(fd);
    const { kind } = await askHelper(helperInFlatpak(HELPER), request(file, left % 2 ? { onFacts: () => {} } : {}), () => {});
    for (const fd of taken) closeSync(fd);
    kinds.push(kind);
  }
  console.log(`descriptors: from none to twelve left: ${kinds.join()}`);
}
