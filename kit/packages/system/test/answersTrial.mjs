// The trial of `answersService` against the real answers service, on a built system: bundled to one
// file that needs only Node (T1744). Run as root, with the name of a person who is signed in:
//
//     node answers-trial.mjs NAME
//
// It runs itself as that person, once in their session and once as a system service, which is a
// caller outside one. The person can read the file. It answers only for an app id of its own, and
// takes those answers away at the end. The half in the session follows `answers.list`; where it says
// `RESTART` or `STOP`, the root half does that to the service and answers with a line. `--person` or
// `--outside`, with `--at SOCKET` and `--folder FOLDER`, runs one half where there is no system,
// against the package's stand-in.
//
// The service ending while a save is under way is not tried here (it takes root's hand at the right
// moment): answersService.test.mjs has it, against the stand-in.
import assert from "node:assert/strict";
import { spawn, spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import { createInterface } from "node:readline";
import { fileURLToPath } from "node:url";
import { ANSWERS_FOLDER, ANSWERS_SOCKET, answersAt } from "../src/answersService.ts";
import { current, watch } from "../src/family.ts";
import { callService } from "../src/serviceCall.ts";

const APP = "com.rougeos.Test.AnswersTrial";
const ON = [{ word: "notifications", yes: true }];
const OFF = [{ word: "notifications", yes: false }];

const args = process.argv.slice(2);
const after = (flag, otherwise) => (args.includes(flag) ? args[args.indexOf(flag) + 1] : otherwise);
const at = after("--at", ANSWERS_SOCKET);
const folder = after("--folder", ANSWERS_FOLDER);
// Another connection than the one that follows, as another window or the desktop has.
const { service } = answersAt(at, folder);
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

/** An app's answer about notifications, which is what this trial changes: the service says more words. */
const notices = (app) => ({ ...app, words: app.words.filter((word) => word.word === "notifications") });

async function read() {
  const result = await service.read(APP);
  assert.equal(result.kind, "read", JSON.stringify(result));
  return { ...result, apps: result.apps.map(notices) };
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
    assert.deepEqual([notices(saved.app)], said("yes", false));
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

/** What the list shows once `isSo` holds of it, within 15 seconds. */
function shown(list, isSo, what) {
  return new Promise((resolve, reject) => {
    const giveUp = setTimeout(() => done(() => reject(new Error(`not shown: ${what}; the list is ${JSON.stringify(current(list))}`))), 15_000);
    let stop = () => {};
    const done = (end) => {
      clearTimeout(giveUp);
      stop();
      end();
    };
    const look = () => {
      const now = current(list);
      if (now.kind === "value" && isSo(now.value)) done(() => resolve(now.value));
    };
    stop = watch(list, look);
    look();
  });
}

const ours = (value) => value.apps.find((app) => app.id === APP);

async function following() {
  const followed = answersAt(at, folder);
  const file = `${folder}/${process.getuid()}.json`;
  const lines = createInterface({ input: process.stdin })[Symbol.asyncIterator]();
  const ask = async (word) => {
    console.log(word);
    assert.equal((await lines.next()).value, "done", `no answer to ${word}`);
  };
  const ends = [];
  const stop = watch(followed.list, () => ends.push(current(followed.list).kind));
  try {
    await check("follows: a save by another connection, and then a removal", async () => {
      const first = await shown(followed.list, () => true, "the first reading");
      const saved = await service.save(APP, ON, { revision: first.revision });
      assert.equal(saved.kind, "kept", JSON.stringify(saved));
      await shown(followed.list, (value) => value.revision === saved.revision && ours(value)?.words[0].state === "yes", "the saved answer");
      assert.equal((await forget()).kind, "done");
      await shown(followed.list, (value) => ours(value) === undefined, "the removal");
    });
    await check("follows: the service started again, the file back by this list's own reading", async () => {
      // Long enough for the file to have been looked at: one that goes before that never was.
      await new Promise((resolve) => setTimeout(resolve, 1000));
      await ask("RESTART");
      const giveUp = performance.now() + 15_000;
      while (!existsSync(file)) {
        assert.ok(performance.now() < giveUp, "nobody read again: the file is still gone");
        await new Promise((resolve) => setTimeout(resolve, 20));
      }
      const saved = await service.save(APP, OFF, { revision: (await read()).revision });
      assert.equal(saved.kind, "kept", JSON.stringify(saved));
      await shown(followed.list, (value) => ours(value)?.words[0].state === "no", "a change after it");
    });
    await check("a call to a service that is not up is held until it is", async () => {
      await ask("STOP");
      // Its socket stays: this one call starts it, and waits for it.
      await read();
      await followed.refresh();
      assert.equal(current(followed.list).kind, "value", JSON.stringify(current(followed.list)));
    });
    await check("the list was never unknown", async () => {
      assert.ok(ends.length > 0 && ends.every((kind) => kind === "value"), ends.join(" "));
    });
  } finally {
    stop();
    process.stdin.destroy();
  }
}

async function outside() {
  await check("a caller outside a session reads nothing", async () => {
    assert.deepEqual(await service.read(APP), { kind: "notRead", reason: "NotAllowed" });
  });
  await check("a caller outside a session keeps nothing", async () => {
    assert.deepEqual(await service.save(APP, ON, { revision: 0 }), { kind: "refused", reason: "notAllowed" });
  });
}

/** What the half in the session asks of the service's unit, by the word it says. */
const UNIT = { RESTART: "restart", STOP: "stop" };

/** One half, as `name`, started by `how` (systemd-run's own words). */
async function half(how, mode) {
  const run = spawn("systemd-run", [...how, "--collect", "--wait", "--quiet", "--pipe", process.execPath, fileURLToPath(import.meta.url), mode], {
    timeout: 120_000,
  });
  run.stderr.pipe(process.stderr);
  run.stdin.on("error", () => {});
  let isWhole = false;
  const status = new Promise((resolve) => {
    run.on("error", (error) => resolve(error.message));
    run.on("close", resolve);
  });
  for await (const line of createInterface({ input: run.stdout })) {
    console.log(line);
    isWhole ||= line === "PASS: 0 failed";
    if (line in UNIT) {
      const done = spawnSync("systemctl", [UNIT[line], "rouge-answers.service"], { encoding: "utf8", timeout: 60_000 });
      run.stdin.write(done.status === 0 ? "done\n" : "failed\n");
    }
  }
  // Its own last line, or it did not run to its end.
  const code = await status;
  if (code !== 0 || !isWhole) {
    failed++;
    console.log(`FAIL the half ${mode}: ended with ${code}`);
  }
}

if (args.includes("--person")) {
  try {
    await inSession();
    await following();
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
  await half(["-M", `${name}@`, "--user"], "--person");
  await half(["-p", `User=${name}`], "--outside");
} else {
  console.log("usage: node answers-trial.mjs NAME (as root; NAME is signed in)");
  process.exit(2);
}
console.log(failed === 0 ? "PASS: 0 failed" : `FAIL: ${failed} failed`);
process.exitCode = failed === 0 ? 0 : 1;
