#!/usr/bin/env node
// A stand-in for kit-system, for family.test.mjs: `fakeHelper.mjs FAMILY`. FAKE_HELPER_PLAN names
// a JSON file: { "FAMILY": { "lines": [...], "then": "wait" | "exit" } }; "lines" are written as they
// are (strings) or as JSON (objects). Each start appends FAMILY to FAKE_HELPER_LOG, and "ended"
// when the input closes.
import { appendFileSync, readFileSync } from "node:fs";

const family = process.argv[2];
const plan = JSON.parse(readFileSync(process.env.FAKE_HELPER_PLAN, "utf8"))[family] ?? { lines: [], then: "exit" };
appendFileSync(process.env.FAKE_HELPER_LOG, `${family} started\n`);
for (const line of plan.lines) process.stdout.write(`${typeof line === "string" ? line : JSON.stringify(line)}\n`);
if (plan.then === "exit") process.exit(3);
process.stdin.resume();
process.stdin.on("end", () => {
  appendFileSync(process.env.FAKE_HELPER_LOG, `${family} ended\n`);
  process.exit(0);
});
