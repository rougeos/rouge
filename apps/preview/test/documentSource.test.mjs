import assert from "node:assert/strict";
import { mkdir, mkdtemp, rename, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { loadHost } from "@rouge-kit/react/platform";
import { documentSource } from "../src/documentSource.ts";

let native = !!process.env.CI;
if (!native) {
  try {
    native = !!loadHost().openRegularFile;
  } catch {
    // Hostless development checkout.
  }
}

test("Kit opens the selected document and refuses a replacement or a directory", {
  skip: native ? false : "needs Kit openRegularFile",
}, async t => {
  const root = fileURLToPath(new URL("../../../build/", import.meta.url));
  await mkdir(root, { recursive: true });
  const dir = await mkdtemp(join(root, "selected-"));
  t.after(() => rm(dir, { recursive: true, force: true }));
  const name = join(dir, "Étude %2F #.pdf");
  await writeFile(name, "first");
  const live = new AbortController().signal;
  const source = documentSource(name);
  const page = await source(live);
  await page.close();
  assert.equal(page.fd, -1);
  await writeFile(join(dir, "new"), "other");
  await rename(join(dir, "new"), name);
  await assert.rejects(source(live), /Changed document/);
  const folder = join(dir, "Folder");
  await mkdir(folder);
  await assert.rejects(documentSource(folder)(live), /Unavailable document/);
});
