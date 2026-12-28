// The trial of the first account against the real service, on an image (T1817): the operation that ships,
// in the place of the setup's program, with made-up answers and no window. guest.py beside it is root's
// side, and says how both come onto the image.
//
// It logs the names of the states, and what the operation itself says. The password and the key go to one
// file, in the unit's folder in memory, for guest.py alone: the account is made up, and the machine is
// thrown away.
//
//     node program.mjs [SOCKET [ORDERS]]
import { randomUUID } from "node:crypto";
import { existsSync, writeFileSync } from "node:fs";
import { connectTo, firstAccountOver, keyMarkIn } from "../src/firstAccountOperation.ts";

const [socket = "/run/rouge/first-account", orders = "/run/first-account-trial"] = process.argv.slice(2);
const { HOME, ROUGE_SETUP_PROGRESS } = process.env;

const answers = { user: "trial", name: "Trial Person", language: "en_US.UTF-8", layout: "us", variant: "" };
const password = randomUUID();

const say = (text) => console.log(`first-account-trial: ${text}`);

const labelOf = (state) => [
  state.kind, state.step, state.before?.kind, state.before?.reason, state.isSlow && "slow", state.isKeyConfirmed && "key-confirmed",
].filter(Boolean).join(" ");

const operation = firstAccountOver(connectTo(socket), { note: (line) => say(`note ${line}`), keyMark: keyMarkIn(ROUGE_SETUP_PROGRESS) });

operation.subscribe(() => {
  const state = operation.current();
  if (state.kind === "key") {
    // Before the line that has guest.py read it.
    writeFileSync(`${HOME}/trial-secrets`, JSON.stringify({ pid: process.pid, user: answers.user, password, key: state.recoveryKey }), { mode: 0o600 });
    const look = setInterval(() => {
      if (!existsSync(`${orders}/confirm`)) return;
      clearInterval(look);
      state.confirm();
    }, 100);
  }
  say(`state ${labelOf(state)}`);
  // An earlier creation may still be being undone. Any other refusal stays, to be read.
  const reason = state.before?.reason;
  if (state.kind === "ready" && (reason === undefined || reason === "busy")) {
    setTimeout(() => state.create(answers, password), reason ? 1000 : 0);
  }
});
say(`state ${labelOf(operation.current())}`);

// As a window would: a program that ends is started again.
setInterval(() => {}, 1 << 30);
