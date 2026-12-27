// The trial of `answersService` against the real answers service, on a built system: bundled to one
// file that needs only Node (T1744). Run as root, with the name of a person who is signed in:
//
//     node answers-trial.mjs NAME
//
// It runs itself as that person, once in their session and once as a system service, which is a
// caller outside one. The person can read the file. It answers only for an app id of its own, and
// takes those answers away at the end. `--person` or `--outside`, with `--at SOCKET`, runs one half
// where there is no system, against the package's stand-in.
//
// The service ending while a save is under way is not tried here (it takes root's hand at the right
// moment): answersService.test.mjs has it, against the stand-in.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { ANSWERS_SOCKET, answersServiceAt } from "../src/answersService.ts";
import { callService } from "../src/serviceCall.ts";

const APP = "com.rougeos.Test.AnswersTrial";
const ON = [{ word: "notifications", yes: true }];
const OFF = [{ word: "notifications", yes: false }];

const args = process.argv.slice(2);
const at = args.includes("--at") ? args[args.indexOf("--at") + 1] : ANSWERS_SOCKET;
const service = answersServiceAt(at);
// `Forget` is for whoever removes apps, so Settings' half has no name for it.
const forget = () => callService(
  { service: { interface: "com.rougeos.Answers", socket: { path: at } }, method: "Forget", read: (answer) => answer },
  { app: APP },
);
let failed = 0;

async function check(name, run) {
  try {
    await run();
    console.log(`PASS ${name}`);
  } catch (error) {
    failed++;
    console.log(`FAIL ${name}: ${error.message.replace(/\s+/g, " ")}`);
  }
}

async function read() {
  const result = await service.read(APP);
  assert.equal(result.kind, "read", JSON.stringify(result));
  return result;
}

const said = (state, mayAsk) => [{ id: APP, words: [{ word: "notifications", state, mayAsk }] }];

async function inSession() {
  assert.equal((await forget()).kind, "done", "Forget at the start");
  let first;
  await check("read: an app nobody answered for, and every app", async () => {
    first = await read();
    assert.deepEqual(first.apps, said("unanswered", true));
    const all = await service.read();
    assert.equal(all.kind, "read", JSON.stringify(all));
    assert.ok(!all.apps.some((app) => app.id === APP));
  });
  await check("a save is kept, and read back", async () => {
    const saved = await service.save(APP, ON, { revision: first.revision });
    assert.equal(saved.kind, "kept", JSON.stringify(saved));
    assert.deepEqual([saved.app], said("yes", false));
    assert.ok(saved.revision > first.revision, "the revision is not higher");
    assert.deepEqual(await read(), { kind: "read", apps: said("yes", false), revision: saved.revision });
  });
  await check("a save for answers that changed meanwhile is refused, and keeps nothing", async () => {
    assert.deepEqual(await service.save(APP, OFF, { revision: first.revision }), { kind: "refused", reason: "changed" });
    assert.deepEqual((await read()).apps, said("yes", false));
  });
  await check("a save after the app was forgotten is refused, and keeps nothing", async () => {
    const before = await read();
    assert.equal((await forget()).kind, "done");
    assert.deepEqual(await service.save(APP, OFF, { revision: before.revision }), { kind: "refused", reason: "changed" });
    assert.deepEqual((await read()).apps, said("unanswered", true));
  });
}

async function outside() {
  await check("a caller outside a session reads nothing", async () => {
    assert.deepEqual(await service.read(APP), { kind: "notRead", reason: "NotAllowed" });
  });
  await check("a caller outside a session keeps nothing", async () => {
    assert.deepEqual(await service.save(APP, ON, { revision: 0 }), { kind: "refused", reason: "notAllowed" });
  });
}

/** One half, as `name`, started by `how` (systemd-run's own words). */
function half(how, mode) {
  const run = spawnSync("systemd-run", [...how, "--collect", "--wait", "--quiet", "--pipe", process.execPath, fileURLToPath(import.meta.url), mode], {
    encoding: "utf8", timeout: 120_000,
  });
  process.stdout.write(`${run.stdout ?? ""}${run.stderr ?? ""}`);
  // Its own last line, or it did not run to its end.
  if (run.status !== 0 || !/^PASS: 0 failed$/m.test(run.stdout)) {
    failed++;
    console.log(`FAIL the half ${mode}: ended with ${run.status ?? run.error?.message}`);
  }
}

if (args.includes("--person")) {
  try {
    await inSession();
  } catch (error) {
    failed++;
    console.log(`FAIL the trial broke off: ${error.message}`);
  } finally {
    const gone = await forget();
    if (gone.kind !== "done") {
      failed++;
      console.log(`FAIL the answers of ${APP} were not taken away: ${JSON.stringify(gone)}`);
    }
  }
} else if (args.includes("--outside")) {
  await outside();
} else if (args.length === 1) {
  const [name] = args;
  half(["-M", `${name}@`, "--user"], "--person");
  half(["-p", `User=${name}`], "--outside");
} else {
  console.log("usage: node answers-trial.mjs NAME (as root; NAME is signed in)");
  process.exit(2);
}
console.log(failed === 0 ? "PASS: 0 failed" : `FAIL: ${failed} failed`);
process.exitCode = failed === 0 ? 0 : 1;
