import assert from "node:assert/strict";
import { chmod, mkdir, mkdtemp, readFile, rename, rm, symlink, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { openRegularFile } from "@rouge-kit/fs";
import { addonPath } from "@rouge-kit/react/addon";
import { FolderCache } from "../src/folderCache.ts";

let skip = process.platform !== "linux" || process.getuid() === 0;
if (!skip && !process.env.CI) {
  try {
    addonPath();
  } catch {
    skip = "needs the Kit native module";
  }
}

test("Open marks only held readable files, rechecks chmod and drops late answers", { skip, timeout: 5000 }, async t => {
  const root = process.env.FILES_TEST_ROOT ?? fileURLToPath(new URL("../../../build/", import.meta.url));
  await mkdir(root, { recursive: true });
  const home = await mkdtemp(join(root, "files-access-"));
  const literal = "\\xFF";
  const raw = Buffer.concat([Buffer.from(home + "/"), Buffer.of(255)]);
  const held = [];
  const flags = [];
  let peak = 0;
  let beforeReturn;
  const cache = new FolderCache(home, undefined, async (parent, name) => {
    const opened = await openRegularFile(parent, name);
    if (opened.kind === "opened") {
      held.push(opened.file);
      peak = Math.max(peak, held.filter(file => file.fd >= 0).length);
      const info = await readFile("/proc/self/fdinfo/" + opened.file.fd, "utf8");
      flags.push(parseInt(info.match(/^flags:\s+([0-7]+)/m)[1], 8) & 3);
      await beforeReturn?.();
    }
    return opened;
  });
  t.after(async () => {
    cache.close();
    await rm(home, { recursive: true, force: true });
  });
  await writeFile(raw, "", { mode: 0o600 });
  await writeFile(join(home, literal), "", { mode: 0o400 });
  await writeFile(join(home, "unreadable"), "", { mode: 0 });
  await symlink(literal, join(home, "link"));
  const names = Array.from({ length: 16 }, (_, index) => "file" + index);
  await Promise.all(names.map(name => writeFile(join(home, name), "")));
  const leave = cache.subscribe("", () => {});
  await cache.prepareForOpen("");
  const shown = cache.get("");
  const read = (keys, signal = new AbortController().signal) => cache.readOpenAccess("", shown, keys, signal);
  const status = await read(["\0ff", literal, "link", "unreadable", ...names]);
  assert.equal(status.get("\0ff"), "save");
  assert.equal(status.get(literal), "read");
  assert.equal(status.has("link"), false);
  assert.equal(status.has("unreadable"), false);
  assert.ok(names.every(name => status.get(name) === "save"));
  assert.ok(peak > 0 && peak <= 4);
  assert.ok(held.every(file => file.fd === -1));

  const changed = Promise.withResolvers();
  const invalidate = t.mock.fn(changed.resolve);
  const release = cache.watchOpenAccess("", shown, invalidate);
  await chmod(join(home, literal), 0o600);
  await changed.promise;
  assert.equal(cache.get(""), shown);
  assert.equal((await read([literal])).get(literal), "save");
  release();
  const calls = invalidate.mock.callCount();

  const cancel = new AbortController();
  beforeReturn = () => cancel.abort();
  assert.equal(await read(names, cancel.signal), undefined);
  assert.ok(held.every(file => file.fd === -1));
  beforeReturn = () => rename(raw, join(home, literal));
  assert.equal(await read([literal]), undefined);
  await cache.prepareForOpen("");
  assert.equal(invalidate.mock.callCount(), calls);
  assert.ok(held.every(file => file.fd === -1));
  assert.ok(flags.every(mode => mode === 0));
  leave();
});
