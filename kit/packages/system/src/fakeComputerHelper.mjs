#!/usr/bin/env node
// The stand-in for `kit-system computer` that `startFakeComputer` (testing.ts) puts in the helper's
// place: it speaks the helper's lines and knows nothing of a bus. KIT_FAKE_COMPUTER_PLAN names a
// JSON file with what it starts with and how each write ends; a test writes it anew to change either.
import { appendFileSync, readFileSync, watch } from "node:fs";
import { dirname } from "node:path";

const read = () => JSON.parse(readFileSync(process.env.KIT_FAKE_COMPUTER_PLAN, "utf8"));
/** Takes what a test has written since: as it is written, and before each write, which may come
 *  first. Watched before the first reading, so that no change falls between. */
const take = () => {
  const next = read();
  if (next.turn === plan.turn) return;
  plan = next;
  for (const question of plan.told) tell(question, plan[question]);
};
const watcher = watch(dirname(process.env.KIT_FAKE_COMPUTER_PLAN), () => take());
let plan = read();
const say = (line) => process.stdout.write(`${JSON.stringify(line)}\n`);
const held = {};
const tell = (question, value) => {
  held[question] = value;
  say({ source: `computer.${question}`, state: "value", value });
};
say({ protocol: 1, family: process.argv[2] });
for (const question of ["keyboard", "language", "timeZone"]) {
  tell(question, plan[question] ?? { kept: { kind: "unanswered" } });
}
let rest = "";
process.stdin.setEncoding("utf8");
process.stdin.on("data", (chunk) => {
  rest += chunk;
  let at;
  while ((at = rest.indexOf("\n")) >= 0) {
    const { write, id, value } = JSON.parse(rest.slice(0, at));
    rest = rest.slice(at + 1);
    const question = write.slice("computer.".length);
    take();
    const result = plan.result ?? "done";
    appendFileSync(`${process.env.KIT_FAKE_COMPUTER_PLAN}.writes`, `${JSON.stringify({ question, value })}\n`);
    // As the computer does: the service takes what the disk may not.
    if (result === "done") tell(question, { inForce: value, kept: { kind: "answered", value } });
    else if (result === "notKept" || result === "unknown") tell(question, { ...held[question], inForce: value });
    say({ source: write, write: id, result, ...(result === "refused" ? { detail: "not allowed here" } : {}) });
  }
});
process.stdin.on("end", () => {
  watcher.close();
  process.exit(0);
});
