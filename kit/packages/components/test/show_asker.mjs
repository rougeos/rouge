// The app that asks, for test/show_in_files.py (T1041): `identify` says which folder and item are
// there now, `ask` calls showInFiles with what it is given. Names and identities are hex.
import { closeSync, openSync } from "node:fs";
import { join } from "node:path";
import { showInFiles } from "@rouge-kit/apps";
import { identifyEntries } from "@rouge-kit/fs";

const [how, folderHex, nameHex, folderWas, itemWas] = process.argv.slice(2);
const bytes = text => Buffer.from(text, "hex");
const folder = bytes(folderHex);
const name = bytes(nameHex);

if (how === "identify") {
  const directory = openSync(Buffer.concat([Buffer.from(join(process.env.HOME, "files") + "/"), folder]), "r");
  const found = await identifyEntries(directory, [name]);
  closeSync(directory);
  console.log(JSON.stringify([found.directory, found.entries[0]].map(of => Buffer.from(of.identity).toString("hex"))));
} else {
  const identified = text => ({ kind: "identified", identity: bytes(text) });
  console.log(JSON.stringify(await showInFiles({ folder, name, was: { folder: identified(folderWas), item: identified(itemWas) } })));
}
