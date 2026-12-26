import assert from "node:assert/strict";
import { mkdir, open, stat } from "node:fs/promises";

// Keep the Kit wrapper and the opened folders real, controlling just the
// native answer. This also runs on Linux without the native module.
export function folderWriter(t, cache, overrides = {}) {
  const previous = globalThis.__kitHost;
  const pins = new Set();
  const opened = [];
  const createFolder = t.mock.fn(async (fd, bytes, mode) => {
    const name = Buffer.from(bytes).toString();
    const answer = overrides[name];
    if (answer && answer.kind !== "unproven") return answer;
    const path = `/proc/self/fd/${fd}/${name}`;
    try {
      await mkdir(path, { mode });
    } catch (error) {
      if (error.code === "EEXIST") return { kind: "exists" };
      throw error;
    }
    if (answer) return answer;
    const child = await open(path, "r");
    const close = t.mock.method(child, "close");
    opened.push({ child, close });
    return child;
  });
  globalThis.__kitHost = { createFolder };
  t.after(() => {
    globalThis.__kitHost = previous;
    assert.ok([...pins].every(handle => handle.fd === -1));
    for (const { child, close } of opened) {
      assert.equal(child.fd, -1);
      assert.equal(close.mock.callCount(), 1);
    }
  });
  const proof = async path => ({ kind: "identified", identity: Buffer.from(String((await stat(path)).ino)) });
  t.mock.method(cache, "identify", async (handle, names) => {
    pins.add(handle);
    const path = `/proc/self/fd/${handle.fd}`;
    const directory = await proof(path);
    const entries = await Promise.all(names.map(name => proof(path + "/" + name)));
    return { directory, entries };
  });
  return { cache, createFolder, opened };
}
