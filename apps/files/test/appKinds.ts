// Test entry only (test/app_kinds.py, T3138): what Settings' Default Apps reads, written to a file.
import { writeFileSync } from "node:fs";
import { openableKinds } from "@rouge-kit/apps";

const out = process.env.KIT_TEST_KINDS_OUT;
if (!out || process.platform !== "linux") throw new Error("Missing the test's file");
writeFileSync(out, JSON.stringify(await openableKinds()));
