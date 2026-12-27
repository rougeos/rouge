// The program of the first account's trial (trial/program.mjs; T1817), against a service of the test's own:
// from a folder with nothing beside it, as on the image. Root's side, trial/guest.py, needs the machine.
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { cpSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createInterface } from "node:readline";
import { KEY, SAID, STEPS_BEFORE } from "./firstAccountLines.mjs";

const PACKAGE = join(import.meta.dirname, "..");

/** What the service answers each request with, in order. Only its form is judged elsewhere. */
const WORDS = { state: ["new"], create: ["busy", "key", "key"], confirm: ["done"], signin: ["done"] };

function answerOn(socket, count) {
  socket.on("error", () => {});
  socket.write(`${SAID.ready}\n`);
  socket.on("data", (data) => {
    const { op } = JSON.parse(data.subarray(0, data.indexOf("\n")).toString());
    const word = WORDS[op][Math.min(count[op]++, WORDS[op].length - 1)];
    const lines = op === "signin" ? [...STEPS_BEFORE[word], word] : [word];
    socket.write(lines.map((line) => `${SAID[op][line]}\n`).join(""));
    // Its last word: nothing is open any more that would keep the program.
    if (op === "signin") socket.end();
  });
}

/** A moment in which what is not meant to come would. */
const settled = () => new Promise((resolve) => setTimeout(resolve, 300));

test("the trial's program: a start again at the key, and on to the end", { timeout: 60_000 }, async (t) => {
  const folder = mkdtempSync(join(tmpdir(), "kit-"));
  const at = (name) => join(folder, name);
  for (const file of ["trial/program.mjs", "src/firstAccountOperation.ts"]) cpSync(join(PACKAGE, file), at(file));
  for (const name of ["home", "progress", "orders"]) mkdirSync(at(name));

  const count = { state: 0, create: 0, confirm: 0, signin: 0 };
  const server = createServer((socket) => answerOn(socket, count)).listen(at("socket"));
  await once(server, "listening");
  const programs = [];
  t.after(async () => {
    for (const program of programs) program.kill("SIGKILL");
    await new Promise((resolve) => server.close(resolve));
    rmSync(folder, { recursive: true, force: true });
  });

  const said = [];
  const start = () => {
    const program = spawn(process.execPath, [at("trial/program.mjs"), at("socket"), at("orders")], {
      env: { HOME: at("home"), ROUGE_SETUP_PROGRESS: at("progress") }, stdio: ["ignore", "pipe", "inherit"],
    });
    programs.push(program);
    const lines = createInterface({ input: program.stdout })[Symbol.asyncIterator]();
    /** The states up to and with `last`. */
    const upTo = async (last) => {
      const states = [];
      while (states.at(-1) !== last) {
        const { value, done } = await lines.next();
        assert.ok(!done, `it ended after ${states}`);
        said.push(value);
        const state = /^first-account-trial: state (.*)$/.exec(value)?.[1];
        if (state) states.push(state);
      }
      return states;
    };
    return { program, upTo };
  };
  const secrets = () => JSON.parse(readFileSync(at("home/trial-secrets"), "utf8"));

  const first = start();
  assert.deepEqual(await first.upTo("key"), ["asking", "ready", "making", "ready refused busy", "making", "key"]);
  const before = secrets();
  assert.equal(before.pid, first.program.pid);
  assert.equal(before.key, KEY);
  assert.equal(statSync(at("home/trial-secrets")).mode & 0o777, 0o600);
  first.program.kill("SIGKILL");
  await once(first.program, "exit");

  const second = start();
  assert.deepEqual(await second.upTo("key"), ["asking", "ready undone", "making", "key"]);
  await settled();
  assert.equal(count.confirm, 0, "nothing is confirmed without the order");
  writeFileSync(at("orders/confirm"), "");
  assert.deepEqual(await second.upTo("over"), ["confirming", "signingIn checking", ...STEPS_BEFORE.done.map((step) => `signingIn ${step}`), "over"]);
  await settled();
  assert.equal(second.program.exitCode, null, "it stays, as a window would");

  assert.deepEqual(readdirSync(at("progress")), ["key-shown"]);
  const log = said.join("\n");
  for (const secret of [KEY, before.password, secrets().password]) assert.ok(!log.includes(secret), "a secret is in the log");
});
