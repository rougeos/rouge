import assert from "node:assert/strict";
import { test } from "node:test";
import { byteNames } from "../src/byteNames.ts";
import { dragOffer } from "../src/dragOffer.ts";

const row = (name, kind = "file") => ({ name, kind });

test("a file and a folder are dragged out as their absolute paths, and nothing else is", () => {
  const offer = dragOffer("/srv/account/files", "Trips/été 2026");
  assert.deepEqual(offer(row("a b.txt")), { files: ["/srv/account/files/Trips/été 2026/a b.txt"] });
  assert.deepEqual(offer(row("Maps", "directory")), { files: ["/srv/account/files/Trips/été 2026/Maps"] });
  // As Copy: a link on its own is not given, whatever it points at.
  assert.equal(offer(row("alias.txt", "symlink")), undefined);
  assert.equal(offer(row("pipe", "other")), undefined);
});

test("the top of Files is the account's own folder, with no doubled slash", () => {
  assert.deepEqual(dragOffer("/srv/account/files", "")(row("a.txt")), { files: ["/srv/account/files/a.txt"] });
  assert.deepEqual(dragOffer("/srv/account/files/", "")(row("a.txt")), { files: ["/srv/account/files/a.txt"] });
});

test("a name that is not text is not given, nor anything in a folder whose name is not", () => {
  const [{ name }] = byteNames([{ name: Buffer.from([0x62, 0xff]) }]);
  const offer = dragOffer("/srv/account/files", "Documents");
  assert.equal(offer(row(name)), undefined);
  assert.equal(offer(row(name, "directory")), undefined);
  for (const path of [name, `Documents/${name}`, `${name}/Documents`]) {
    const inside = dragOffer("/srv/account/files", path);
    assert.equal(inside(row("a.txt")), undefined, JSON.stringify(path));
    assert.equal(inside(row("Maps", "directory")), undefined, JSON.stringify(path));
  }
});
