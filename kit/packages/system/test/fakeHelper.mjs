#!/usr/bin/env node
// A stand-in for kit-system, for family.test.mjs: `fakeHelper.mjs FAMILY`. FAKE_HELPER_PLAN names
// a JSON file: { "FAMILY": { "lines": [...], "then": "wait" | "exit", "answer": {...} } }; "lines"
// are written as they are (strings) or as JSON (objects). Each start appends FAMILY to FAKE_HELPER_LOG, with
// the limit on its memory pools, and "ended" when the input closes. A line that says what is watched is appended as `FAMILY watch [...]`.
//
// To make the order of events the test's own: "answerWhen" names a file, and a write is answered
// only once it is there; "endWhen" names one that holds the end of a helper whose input is closed,
// and "lateLines" are written just before that end. "unwatchedLines" are written as it is told that no
// source served on demand is watched any more. With "isGoneAtWrite" it records a write and ends
// with no answer.
import { appendFileSync, existsSync, readFileSync } from "node:fs";

const family = process.argv[2];
const plan = JSON.parse(readFileSync(process.env.FAKE_HELPER_PLAN, "utf8"))[family] ?? { lines: [], then: "exit" };
appendFileSync(process.env.FAKE_HELPER_LOG, `${family} pools ${process.env.MALLOC_ARENA_MAX}\n${family} started\n`);
const say = (line) => process.stdout.write(`${typeof line === "string" ? line : JSON.stringify(line)}\n`);
for (const line of plan.lines) say(line);
/** The appearance as last said: a write of it changes the keys it names, null for the default. */
let appearance = plan.lines.findLast((line) => line.source === "appearance.settings")?.value ?? {};
if (plan.then === "exit") process.exit(3);
/** Runs `then` at once with no file to wait for, else once it is there. */
function whenThere(file, then) {
  if (file === undefined || existsSync(file)) return then();
  const timer = setInterval(() => {
    if (!existsSync(file)) return;
    clearInterval(timer);
    then();
  }, 5);
}
// A write: answered with `plan.answer` (default {"result":"done"}), then, for a done one, the value
// it asked for as the source's new value (as a helper reads it back).
let rest = "";
process.stdin.on("data", (chunk) => {
  rest += chunk;
  let at;
  while ((at = rest.indexOf("\n")) >= 0) {
    const w = JSON.parse(rest.slice(0, at));
    rest = rest.slice(at + 1);
    if (w.watch !== undefined) {
      appendFileSync(process.env.FAKE_HELPER_LOG, `${family} watch ${JSON.stringify(w.watch)}\n`);
      for (const line of w.watch.length === 0 ? plan.unwatchedLines ?? [] : []) say(line);
      continue;
    }
    appendFileSync(process.env.FAKE_HELPER_LOG, `${family} write ${JSON.stringify(w.value)}\n`);
    if (plan.isGoneAtWrite === true) process.exit(3);
    const answer = plan.answer ?? { result: "done" };
    whenThere(plan.answerWhen, () => {
      say({ source: w.write, write: w.id, ...answer });
      if (answer.result !== "done") return;
      let { value } = w;
      if (w.write === "appearance.settings") {
        appearance = Object.fromEntries(Object.entries({ ...appearance, ...value }).filter(([, set]) => set !== null));
        value = appearance;
      }
      say({ source: w.write, state: "value", value });
    });
  }
});
process.stdin.on("end", () => whenThere(plan.endWhen, () => {
  for (const line of plan.lateLines ?? []) say(line);
  appendFileSync(process.env.FAKE_HELPER_LOG, `${family} ended\n`);
  process.exit(0);
}));
