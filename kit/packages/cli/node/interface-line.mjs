// The interface a bundle was built for, in its first line, and the launcher's reading of it before
// any of the app's code runs (docs/interface-number.md; T427).
//
//   // kit-interface 1.4
//
// The framework serves a bundle of its own number that needs no later step than its own.
import { closeSync, openSync, readSync } from "node:fs";
import own from "../interface/version.json" with { type: "json" };

const START = "// kit-interface ";

export const interfaceLine = (version = own.version) => `${START}${version}\n`;

const NEEDED = /^(\d+)\.(\d+)$/;

/** Which interface the bundle needs whose first line is `line`, as `1.4`; undefined when it does not
 *  say. An app's package says the same in its metadata (package.mjs). */
export const needed = (line) => (line.startsWith(START) && NEEDED.test(line.slice(START.length)) ? line.slice(START.length) : undefined);

/** The first and the last step that a framework at `version` serves, both included, as the metadata
 *  of its extension says it: every step of its number up to its own. */
export const served = (version = own.version) => `${version.split(".")[0]}.0-${version}`;

/** Why this framework cannot serve the bundle whose first line is `line`, in one line that says
 *  which of the two is too old; undefined when it can. */
export function versionProblem(line, version = own.version) {
  const built = needed(line)?.match(NEEDED);
  if (!built) return `it does not say which framework interface it was built for (this is ${version}): the app is too old, build it again with kit-react build`;
  const [number, step] = built.slice(1).map(Number);
  const [ownNumber, ownStep] = version.split(".").map(Number);
  const both = `it was built for framework interface ${number}.${step}, and this is ${version}`;
  if (number < ownNumber) return `${both}: the app is too old, install its newer version`;
  if (number > ownNumber || step > ownStep) return `${both}: the framework is too old, update it`;
  return undefined;
}

/** A bundle's first line, as far as one of ours can be long. */
export function firstLine(file) {
  const fd = openSync(file, "r");
  try {
    const start = Buffer.alloc(64);
    const length = readSync(fd, start, 0, start.length, 0);
    return start.toString("latin1", 0, length).split("\n", 1)[0];
  } finally {
    closeSync(fd);
  }
}

/** `versionProblem` of a bundle's file. */
export const bundleProblem = (file, version = own.version) => versionProblem(firstLine(file), version);
