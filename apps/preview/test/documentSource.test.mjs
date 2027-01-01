import assert from "node:assert/strict";
import { mkdir, mkdtemp, rename, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { loadHost } from "@rouge-kit/react/platform";
import { documentSource, sameDocument } from "../src/documentSource.ts";

let native = !!process.env.CI;
if (!native) {
  try {
    native = !!loadHost().openRegularFile;
  } catch {
    // Hostless development checkout.
  }
}

test("one file is the same document whether its inode number is read signed or not", () => {
  const facts = { dev: 185n, ino: 16675754222660605905n, size: 1366n, mtimeNs: 1n, ctimeNs: 2n };
  assert.equal(sameDocument(facts, { ...facts, ino: BigInt.asIntN(64, facts.ino) }), true);
  assert.equal(sameDocument(facts, { ...facts, ino: facts.ino - 1n }), false);
});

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

test("an exact byte path keeps a non-text parent and file distinct from their text lookalikes", {
  skip: !native || process.platform !== "linux" ? "needs Linux byte names and Kit openRegularFile" : false,
}, async t => {
  const root = fileURLToPath(new URL("../../../build/", import.meta.url));
  await mkdir(root, { recursive: true });
  const dir = await mkdtemp(join(root, "byte-path-"));
  t.after(() => rm(dir, { recursive: true, force: true }));
  const prefix = Buffer.from(dir + "/");
  const parent = Buffer.concat([prefix, Buffer.of(255)]);
  const exact = Buffer.concat([parent, Buffer.of(47, 254)]);
  await mkdir(parent);
  await writeFile(exact, "a");
  await writeFile(Buffer.concat([parent, Buffer.from("/�")]), "bb");
  await mkdir(join(dir, "�"));
  await writeFile(join(dir, "�", "�"), "ccc");
  const source = documentSource(exact);
  exact.fill(0);
  for (const [open, size] of [[source, 1n], [documentSource(join(dir, "�", "�")), 3n], [source, 1n]]) {
    const file = await open(new AbortController().signal);
    try {
      assert.equal(file.facts.size, size);
    } finally {
      await file.close();
    }
  }
});
