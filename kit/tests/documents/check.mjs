// Opens files in the viewer and reads what it could do with each (run.sh).
import assert from "node:assert/strict";
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { setTimeout as sleep } from "node:timers/promises";
import { openFilesWith } from "../../packages/apps/src/index.ts";

const app = "org.example.Viewer";
const home = process.env.HOME;
const files = `${home}/documents-check/files`;
const data = `${home}/.var/app/${app}/data`;

/** Opens them, and gives the viewer's lines once it has said all of each start. */
async function open(paths, starts) {
  rmSync(`${data}/report`, { force: true });
  rmSync(`${data}/older`, { force: true });
  const results = await openFilesWith(paths, app);
  assert.deepEqual(results.map((one) => one.kind), paths.map(() => "delivered"), JSON.stringify(results));
  const lines = () => (existsSync(`${data}/report`) ? readFileSync(`${data}/report`, "utf8").trim().split("\n") : []);
  const end = Date.now() + 30_000;
  while (lines().filter((line) => line === "done").length < starts) {
    assert.ok(Date.now() < end, `no report: ${lines()}`);
    await sleep(100);
  }
  const said = lines().filter((line) => line !== "done").sort();
  console.log(said.join("\n"));
  if (existsSync(`${data}/paths`)) console.log("paths it was given:", [...new Set(readFileSync(`${data}/paths`, "utf8").trim().split("\n"))].join(" "));
  return said;
}

const put = (name) => {
  writeFileSync(`${files}/${name}`, "kept\n");
  return `${files}/${name}`;
};
const folder = (name) => {
  mkdirSync(`${files}/${name}`, { recursive: true });
  put(`${name}/inside`);
  return `${files}/${name}`;
};
const is = (path, text) => assert.equal(readFileSync(path, "utf8"), text, path);
const [step, way] = process.argv.slice(2);

if (step === "prepare") {
  mkdirSync(files, { recursive: true });
  put("older.png");
} else if (step === "saves") {
  console.log("== without the line: it saves");
  const [line] = await open([`${files}/older.png`], 1);
  assert.equal(line, "older.png read=kept write=yes");
} else {
  console.log(`== with the line, ${way}: it reads, and changes nothing`);
  const names = way === "several" ? [`new ${way}.png`, "second.png"] : [`new-${way}.png`, `more-${way}.png`];
  const paths = [...names.map(put), folder(`dir-${way}`)];
  // In one start, or a start for each.
  const said = [];
  for (const some of way === "several" ? [paths] : paths.map((path) => [path])) said.push(...(await open(some, 1)));
  said.sort();
  const expected = [...names.map((name) => `${name} read=kept write=no truncate=no replace=no remove=no`), `dir-${way} read=kept write=no make=no remove=no`].sort();
  assert.deepEqual(said, expected);
  paths.slice(0, 2).forEach((path) => is(path, "kept\n"));
  is(`${paths[2]}/inside`, "kept\n");
  assert.ok(!existsSync(`${paths[2]}/new`));
  // The file it was given to save earlier, opened again: the new document is read only, and the
  // earlier one is as it was (nothing is taken back).
  put("older.png");
  const [again] = await open([`${files}/older.png`], 1);
  assert.equal(again, "older.png read=kept write=no");
  // One path of those it has had can still be written: that of the opening to save.
  const paths_ = readFileSync(`${data}/older`, "utf8").trim().split("\n").sort();
  console.log(paths_.join("\n"));
  assert.equal(paths_.filter((line) => line.endsWith("write=yes")).length, 1);
}
console.log("PASS", step, way ?? "");
