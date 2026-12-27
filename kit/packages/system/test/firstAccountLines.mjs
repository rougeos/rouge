// Every line that the account service's socket for the setup says and is sent, from the service's own
// file (os/accounts/first-account.jsonl, T1757). Where the tree does not have that yet, from the copy of
// it here, as of 5e217e1b5, which then goes.
import { existsSync, readFileSync } from "node:fs";

const OWN = new URL("../../../../os/accounts/first-account.jsonl", import.meta.url);
const FILE = existsSync(OWN) ? OWN : new URL("first-account.jsonl", import.meta.url);

const LINES = readFileSync(FILE, "utf8").trim().split("\n").map((line) => JSON.parse(line));

/** All that the service says, by the file's names. */
export const ANSWERS_BY_NAME = Object.fromEntries(LINES.filter((line) => line.answer).map(({ name, answer }) => [name, answer]));

/** The fields of each request: all of them needed, and no other taken. */
export const ASKED = Object.fromEntries(LINES.filter((line) => line.request).map(({ request }) => [request.op, Object.keys(request)]));

export const KEY = "example1-example2-example3-example4-example5-example6-example7-example8";

const said = (name, more = {}) => JSON.stringify({ ...ANSWERS_BY_NAME[name], ...more });

/** What the service says, by the request it answers and the word of the tests' script. */
export const SAID = {
  ready: said("ready"),
  state: { new: said("state-new"), "not-new": said("state-not-new"), unavailable: said("unavailable-error") },
  create: {
    key: said("create-key", { recovery_key: KEY }),
    "not-new": said("state-not-new"),
    busy: said("create-busy"),
    ...Object.fromEntries(["request", "user", "name", "password", "space", "memory", "error"].map((reason) => [reason, said(`unavailable-${reason}`)])),
  },
  confirm: { done: said("confirm-done"), again: said("confirm-again"), unavailable: said("unavailable-error") },
  signin: {
    checking: said("signin-step-checking"), starting: said("signin-step-starting"), showing: said("signin-step-showing"),
    done: said("signin-done"), wrong: said("signin-wrong"), early: said("signin-early"), busy: said("signin-busy"),
    failed: said("signin-failed-frame"), unavailable: said("signin-unavailable-memory"),
  },
};

/** The steps before each answer to `signin`. */
export const STEPS_BEFORE = {
  done: ["checking", "starting", "showing"],
  failed: ["checking", "starting", "showing"],
  wrong: ["checking"], early: ["checking"], busy: ["checking"], unavailable: ["checking"],
};
