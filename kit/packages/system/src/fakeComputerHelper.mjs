#!/usr/bin/env node
// The stand-in for `kit-system computer` that `startFakeComputer` (testing.ts) puts in the helper's
// place: it speaks the helper's lines and knows nothing of a bus. KIT_FAKE_COMPUTER_PLAN names a
// JSON file with what it starts with and how each write ends; a test writes it anew to change either.
import { appendFileSync, readFileSync } from "node:fs";
import { checkComputerName } from "./computerName.ts";

const read = () => JSON.parse(readFileSync(process.env.KIT_FAKE_COMPUTER_PLAN, "utf8"));
/** Takes what a test has written since: before each write, and every few milliseconds for what comes
 *  with no write. It looks at the file and does not wait to be told: on a busy Mac a watch of its
 *  folder can miss for good what changes in its first milliseconds (T2482). */
const take = () => {
  const next = read();
  if (next.turn === plan.turn) return;
  plan = next;
  for (const question of plan.told) {
    if (question !== "timeZones") tell(question, plan[question]);
    else if (isZonesWatched) tellZones();
  }
};
// Served only while watched, as the helper does.
let isZonesWatched = false;
const tellZones = () => {
  const { kind } = plan.timeZones;
  const source = "computer.timeZones";
  say(kind === "unknown" || kind === "noService" ? { source, state: kind } : { source, state: "value", value: plan.timeZones });
};
let plan = read();
setInterval(take, 20);
const say = (line) => process.stdout.write(`${JSON.stringify(line)}\n`);
const held = {};
const tell = (question, value) => {
  held[question] = value;
  say({ source: `computer.${question}`, state: "value", value });
};
say({ protocol: 1, family: process.argv[2] });
for (const question of ["keyboard", "language", "timeZone", "name"]) {
  tell(question, plan[question] ?? { kept: { kind: "unanswered" } });
}
let rest = "";
process.stdin.setEncoding("utf8");
process.stdin.on("data", (chunk) => {
  rest += chunk;
  let at;
  while ((at = rest.indexOf("\n")) >= 0) {
    const { watch, write, id, value } = JSON.parse(rest.slice(0, at));
    rest = rest.slice(at + 1);
    if (watch !== undefined) {
      const isNew = watch.includes("computer.timeZones") && !isZonesWatched;
      isZonesWatched = watch.includes("computer.timeZones");
      take();
      if (isNew) tellZones();
      continue;
    }
    const question = write.slice("computer.".length);
    take();
    // As the helper does: what cannot be a name is not sent.
    if (question === "name" && !checkComputerName(value).isUsable) {
      say({ source: write, write: id, result: "invalid" });
      continue;
    }
    const result = plan.result ?? "done";
    appendFileSync(`${process.env.KIT_FAKE_COMPUTER_PLAN}.writes`, `${JSON.stringify({ question, value })}\n`);
    // As the computer does: the service takes what the disk may not.
    if (result === "done") tell(question, { ...held[question], inForce: value, kept: { kind: "answered", value } });
    else if (result === "notKept" || result === "unknown") tell(question, { ...held[question], inForce: value });
    say({ source: write, write: id, result, ...(result === "refused" ? { detail: "not allowed here" } : {}) });
  }
});
process.stdin.on("end", () => process.exit(0));
