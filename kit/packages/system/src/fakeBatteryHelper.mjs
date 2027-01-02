#!/usr/bin/env node
// The stand-in for `kit-system power` that `startFakeBattery` (testing.ts) puts in the helper's place:
// it says what the file `KIT_FAKE_BATTERY_PLAN` holds, the history only while it is watched, and ends a
// write of the charge limit as the plan's `result` says.
import { appendFileSync, readFileSync, renameSync, writeFileSync } from "node:fs";

const plan = process.env.KIT_FAKE_BATTERY_PLAN;
const read = () => JSON.parse(readFileSync(plan, "utf8"));
const say = (line) => process.stdout.write(`${JSON.stringify(line)}\n`);
const said = new Map();
let watched = [];

if (process.argv[2] !== "power") process.exit(2);

function tell() {
  const now = read();
  for (const name of ["battery", ...["chargeLimit", "history"].filter((one) => watched.includes(`power.${one}`))]) {
    const source = `power.${name}`;
    const { kind, value } = now[name];
    const line = kind === "value" ? { source, state: "value", value } : { source, state: kind };
    const text = JSON.stringify(line);
    if (said.get(source) === text) continue;
    said.set(source, text);
    say(line);
  }
}

function take({ watch, write, id, value }) {
  if (watch !== undefined) {
    watched = watch;
    // A source that is watched again is said again.
    for (const source of [...said.keys()]) if (source !== "power.battery" && !watch.includes(source)) said.delete(source);
    return tell();
  }
  const now = read();
  const limit = now.chargeLimit;
  const canBeLimited = limit.kind === "value" && limit.value.isPresent;
  const result = canBeLimited ? now.result : "unavailable";
  appendFileSync(`${plan}.writes`, `${JSON.stringify(value)}\n`);
  if (result === "done") {
    limit.value.isOn = value.isOn;
    writeFileSync(`${plan}.helper`, JSON.stringify(now));
    renameSync(`${plan}.helper`, plan);
    tell();
  }
  say({ source: write, write: id, result, ...(result === "refused" && { detail: "Operation is not allowed" }) });
}

say({ protocol: 1, family: "power" });
tell();
setInterval(tell, 20);
let rest = "";
process.stdin.setEncoding("utf8");
process.stdin.on("data", (chunk) => {
  rest += chunk;
  let at;
  while ((at = rest.indexOf("\n")) >= 0) {
    const line = JSON.parse(rest.slice(0, at));
    rest = rest.slice(at + 1);
    take(line);
  }
});
process.stdin.on("end", () => process.exit(0));
