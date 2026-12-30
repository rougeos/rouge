import {readFileSync} from "node:fs";
// Check the JSON lines from yarn install --immutable --json. Keep every diagnostic in CI.
import {createInterface} from "node:readline";

for await (const line of createInterface({input: process.stdin})) {
  const {type, displayName, data} = JSON.parse(line);
  console.log(displayName, data);
  if (type === "warning" || type === "error") {
    process.exitCode = 1;
  }
}

const manifest = JSON.parse(readFileSync("package.json", "utf8"));
for (const group of [
  "dependencies",
  "devDependencies",
  "optionalDependencies",
  "peerDependencies",
]) {
  for (const [name, version] of Object.entries(manifest[group] ?? {})) {
    if (!/^\d+\.\d+\.\d+(?:-[\w.-]+)?(?:\+[\w.-]+)?$/.test(version)) {
      throw new Error(`${name} needs an exact version, found ${version}`);
    }
  }
}
