#!/usr/bin/env node
// A stand-in for kit-system, for family.test.mjs: `fakeHelper.mjs FAMILY`. FAKE_HELPER_PLAN names
// a JSON file: { "FAMILY": { "lines": [...], "then": "wait" | "exit", "answer": {...} } }; "lines"
// are written as they are (strings) or as JSON (objects). Each start appends FAMILY to FAKE_HELPER_LOG, and "ended"
// when the input closes. A line that says what is watched is appended as `FAMILY watch [...]`.
import { appendFileSync, readFileSync } from "node:fs";

const family = process.argv[2];
const plan = JSON.parse(readFileSync(process.env.FAKE_HELPER_PLAN, "utf8"))[family] ?? { lines: [], then: "exit" };
appendFileSync(process.env.FAKE_HELPER_LOG, `${family} started\n`);
for (const line of plan.lines) process.stdout.write(`${typeof line === "string" ? line : JSON.stringify(line)}\n`);
if (plan.then === "exit") process.exit(3);
// One that the package has lost hold of is never told to end, and would keep its test from ending.
setTimeout(() => process.exit(4), 120_000).unref();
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
      continue;
    }
    appendFileSync(process.env.FAKE_HELPER_LOG, `${family} write ${JSON.stringify(w.value)}\n`);
    const answer = plan.answer ?? { result: "done" };
    process.stdout.write(`${JSON.stringify({ source: w.write, write: w.id, ...answer })}\n`);
    if (answer.result === "done") process.stdout.write(`${JSON.stringify({ source: w.write, state: "value", value: w.value })}\n`);
  }
});
process.stdin.on("end", () => {
  appendFileSync(process.env.FAKE_HELPER_LOG, `${family} ended\n`);
  process.exit(0);
});
