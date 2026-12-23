// The folders the checks of the rename and the move work in: fresh ones under the system's temporary
// folder, removed at the end; never a person's files.
import { after } from "node:test";
import { constants, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { open } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { identifyEntries } from "../src/index.ts";

const made = [];
after(() => made.forEach((path) => rmSync(path, { recursive: true, force: true })));

/** A new folder in `parent`, opened as the Files app opens one, and removed after the checks. */
export async function folder(t, parent = tmpdir()) {
  const path = mkdtempSync(join(parent, "kit-fs-test-"));
  made.push(path);
  const handle = await open(path, constants.O_DIRECTORY | constants.O_NOFOLLOW | constants.O_RDONLY);
  t.after(() => handle.close());
  const bytes = (name) => Buffer.concat([Buffer.from(path + "/"), Buffer.from(name)]);
  return {
    path, handle,
    write: (name, text) => writeFileSync(bytes(name), text, { flag: "wx" }),
    read: (name) => readFileSync(bytes(name), "utf8"),
    // Hexadecimal: a name need not be text.
    names: () => readdirSync(path, { encoding: "buffer" }).map((n) => n.toString("hex")).sort(),
  };
}

/** Where a new folder's items have an identity: the temporary folder, or in a container, whose own
 *  file system gives none, the memory file system. */
export async function provingPlace() {
  for (const path of [tmpdir(), "/dev/shm"]) {
    const handle = await open(path).catch(() => undefined);
    const own = handle && (await identifyEntries(handle, [])).directory;
    await handle?.close();
    if (own?.kind === "identified") {
      return path;
    }
  }
  return undefined;
}

export const hex = (...names) => names.map((n) => Buffer.from(n).toString("hex")).sort();
