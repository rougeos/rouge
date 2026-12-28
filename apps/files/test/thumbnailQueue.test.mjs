import assert from "node:assert/strict";
import { test } from "node:test";
import { setImmediate as settle } from "node:timers/promises";
import { isImageName, isPreviewName, previewMime, thumbnailKind } from "../src/fileKinds.ts";
import { byteNames } from "../src/byteNames.ts";
import { ThumbnailPool, ThumbnailQueue } from "../src/thumbnailQueue.ts";

const file = name => ({ name, kind: "file" });
const index = rows => new Map(rows.map(row => [row.name, row]));
const pixel = red => ({ width: 1, height: 1, rgba: Uint8Array.of(red, 0, 0, 255) });

// A decoder which intentionally ignores cancellation. The test chooses the order
// of completion so an old result can arrive after its replacement.
function fixture(t, pool) {
  const calls = [];
  const notify = t.mock.fn();
  const queue = new ThumbnailQueue((path, entry, signal) => {
    const work = Promise.withResolvers();
    calls.push({ path, entry, signal, ...work });
    return work.promise;
  }, notify, pool);
  t.after(() => queue.close());
  return { queue, calls, notify };
}

test("starts after the listing, only for visible picture files, and keeps their pixels stable across sorts", async t => {
  const { queue, calls, notify } = fixture(t);
  const lake = file("Lake.JPG");
  const sketch = { ...file("\0ff2e706e67"), label: "\\xFF.png" };
  const rows = index([lake, sketch, file("List.txt"), { name: "Dir.png", kind: "directory" },
    { name: "Link.png", kind: "symlink" }, { name: "Device.gif", kind: "other" }]);
  const visible = [...rows.keys(), lake.name, "gone.webp"];
  rows.set("offscreen.jpg", file("offscreen.jpg"));
  queue.update("", rows, visible);
  assert.equal(queue.picture("", lake), undefined);
  assert.equal(calls.length, 0);
  await settle();
  assert.deepEqual(calls.map(call => call.entry), [lake, sketch]);
  const picture = pixel(42);
  calls[0].resolve(picture);
  await settle();
  queue.update("", rows, visible.reverse());
  calls[1].resolve(undefined);
  await settle();
  assert.equal(queue.picture("", lake), picture);
  assert.equal(queue.picture("other", lake), undefined);
  assert.equal(queue.picture("", sketch), undefined);
  assert.equal(calls.length, 2);
  assert.equal(notify.mock.callCount(), 1);
  queue.update("", rows, []);
  assert.equal(queue.picture("", lake), undefined);
  assert.equal(notify.mock.callCount(), 2);
});

test("a replacement and a folder change retire pending and finished pictures even with identical visible keys", async t => {
  const { queue, calls, notify } = fixture(t);
  const key = "View.AVIF";
  const original = file(key);
  const replacement = file(key);
  queue.update("one", index([original]), [key]);
  await settle();
  queue.update("one", index([replacement]), [key]);
  await settle();
  assert.equal(calls[0].signal.aborted, true);
  const picture = pixel(3);
  calls[1].resolve(picture);
  calls[0].resolve(pixel(1));
  await settle();
  assert.equal(queue.picture("one", replacement), picture);
  assert.equal(queue.picture("one", original), undefined);
  assert.equal(notify.mock.callCount(), 1);

  queue.update("two", index([replacement]), [key]);
  assert.equal(queue.picture("two", replacement), undefined);
  await settle();
  queue.update("three", index([replacement]), [key]);
  await settle();
  assert.equal(calls[2].signal.aborted, true);
  assert.equal(calls[3].path, "three");
  calls[3].resolve(picture);
  calls[2].resolve(pixel(2));
  await settle();
  assert.equal(queue.picture("three", replacement), picture);
  assert.equal(queue.picture("two", replacement), undefined);
  assert.equal(notify.mock.callCount(), 3);
});

test("rapid scrolling replaces pending rows and counts cancelled work until it finishes", async t => {
  const { queue, calls, notify } = fixture(t);
  const rows = index(Array.from({ length: 100 }, (_, i) => file(`${i}.png`)));
  const keys = [...rows.keys()];
  queue.update("", rows, keys.slice(0, 5));
  await settle();
  for (let i = 1; i <= 95; i++) {
    queue.update("", rows, keys.slice(i, i + 5));
  }
  await settle();
  assert.equal(calls.length, 2);
  assert.ok(calls.every(call => call.signal.aborted));
  calls[0].resolve(pixel(1));
  await settle();
  assert.equal(calls[2].entry.name, "95.png");
  assert.equal(calls.length, 3);
  calls[1].reject(new Error("Cancelled"));
  await settle();
  assert.equal(calls[3].entry.name, "96.png");
  queue.close();
  assert.ok(calls.every(call => call.signal.aborted));
  calls[2].resolve(pixel(2));
  calls[3].resolve(pixel(3));
  queue.update("", rows, keys);
  await settle();
  assert.equal(calls.length, 4);
  assert.equal(notify.mock.callCount(), 0);
  assert.equal(queue.picture("", calls[2].entry), undefined);
});

test("a decoder failure keeps the icon without retrying or blocking the next visible file", async t => {
  const names = ["early.png", "bad.png", "later.svg", "good.jpg"];
  const rows = index(names.map(file));
  const calls = [];
  const picture = pixel(31);
  const queue = new ThumbnailQueue((path, entry) => {
    calls.push(entry.name);
    if (entry.name === "early.png") {
      throw new Error("Missing");
    }
    return entry.name === "bad.png" ? Promise.reject(new Error("Unreadable")) : Promise.resolve(picture);
  }, t.mock.fn());
  queue.update("", rows, names);
  await settle();
  queue.update("", rows, names);
  await settle();
  assert.deepEqual(calls, names);
  assert.deepEqual([...rows.values()].map(entry => queue.picture("", entry)), [undefined, undefined, picture, picture]);
  queue.close();
  assert.equal(queue.picture("", rows.get("good.jpg")), undefined);
});

test("returning to the very same row starts fresh and a close before dispatch never calls the decoder", async t => {
  const { queue, calls, notify } = fixture(t);
  const photo = file("Photo.jpg");
  const rows = index([photo]);
  queue.update("", rows, [photo.name]);
  await settle();
  queue.update("", rows, []);
  queue.update("", rows, [photo.name]);
  await settle();
  calls[0].resolve(pixel(1));
  await settle();
  assert.equal(queue.picture("", photo), undefined);
  assert.equal(notify.mock.callCount(), 0);
  const picture = pixel(2);
  calls[1].resolve(picture);
  await settle();
  assert.equal(queue.picture("", photo), picture);
  queue.update("next", rows, [photo.name]);
  queue.close();
  await settle();
  assert.equal(calls.length, 2);
});

test("two windows and a dialog share two slots, including helpers still exiting after close", async t => {
  const first = fixture(t);
  const second = fixture(t);
  const dialog = fixture(t);
  const rows = index([file("One.jpg"), file("Two.jpg")]);
  const keys = [...rows.keys()];
  first.queue.update("first", rows, keys);
  second.queue.update("second", rows, keys);
  dialog.queue.update("dialog", rows, keys);
  const counts = () => [first, second, dialog].map(list => list.calls.length);
  await settle();
  assert.deepEqual(counts(), [1, 1, 0]);

  first.queue.close();
  second.queue.close();
  await settle();
  assert.ok(first.calls[0].signal.aborted && second.calls[0].signal.aborted);
  assert.deepEqual(counts(), [1, 1, 0]);

  first.calls[0].resolve(pixel(1));
  await settle();
  assert.deepEqual(counts(), [1, 1, 1]);
  second.calls[0].reject(new Error("Cancelled"));
  await settle();
  assert.deepEqual(counts(), [1, 1, 2]);
  assert.equal(first.notify.mock.callCount() + second.notify.mock.callCount(), 0);
  dialog.calls.forEach(call => call.resolve(pixel(2)));
  await settle();
  assert.equal(dialog.notify.mock.callCount(), 2);
});

test("one slot rotates between listings despite repeated scrolls and a late arrival", async t => {
  const pool = new ThumbnailPool(1);
  const busy = fixture(t, pool);
  const other = fixture(t, pool);
  const dialog = fixture(t, pool);
  const rows = index(Array.from({ length: 50 }, (_, i) => file(`${i}.jpg`)));
  const keys = [...rows.keys()];
  busy.queue.update("busy", rows, keys);
  await settle();
  assert.equal(busy.calls.length, 1);
  other.queue.update("other", rows, keys);
  dialog.queue.update("dialog", rows, keys);
  for (let i = 1; i <= 40; i++) {
    busy.queue.update("busy", rows, keys.slice(i));
  }
  busy.calls[0].resolve(pixel(1));
  await settle();
  assert.equal(busy.calls[1].entry.name, "40.jpg");
  busy.calls[1].resolve(pixel(2));
  await settle();
  assert.equal(busy.calls.length, 2);
  assert.equal(other.calls.length, 1);
  assert.equal(dialog.calls.length, 0);
  other.calls[0].resolve(pixel(3));
  await settle();
  assert.equal(dialog.calls.length, 1);
  dialog.calls[0].resolve(pixel(4));
  await settle();
  assert.equal(busy.calls[2].entry.name, "41.jpg");
  for (const list of [busy, other, dialog]) {
    list.queue.close();
  }
  busy.calls[2].resolve(undefined);
  await settle();
  assert.equal(other.calls.length + dialog.calls.length, 2);
});

test("thumbnail hints use the real suffix, preserving image icons outside the trial", async t => {
  const { queue, calls } = fixture(t);
  const names = byteNames([
    { name: Buffer.concat([Buffer.of(255), Buffer.from(".JpEg")]) },
    { name: Buffer.from("\\xFF.JpEg") },
  ]);
  assert.ok(names[0].label.endsWith("⟩"));
  const byteFile = { kind: "file", ...names[0] };
  assert.equal(thumbnailKind(byteFile.name), "jpeg");
  for (const [name, kind] of [["A.JpG", "jpeg"], ["B.jpeg", "jpeg"], ["C.PNG", "png"], ["D.avif", "avif"], ["E.SvG", "svg"]]) {
    assert.equal(thumbnailKind(name), kind);
    assert.ok(isImageName(name));
  }
  assert.equal(previewMime(byteFile.name), "image/jpeg");
  assert.equal(previewMime("D.avif"), "image/avif");
  assert.equal(previewMime("E.SvG"), "image/svg+xml");
  assert.equal(previewMime("a.pdf"), "application/pdf");
  assert.ok(isPreviewName("a.pdf"));
  assert.equal(isPreviewName("note.txt"), false);
  const icons = ["F.WebP", "G.gif"];
  assert.ok(icons.every(isImageName));
  const others = ["a.pdf", "photo.png.txt", "b.heic", "jpeg", "P.unknown"];
  assert.ok(others.every(name => !isImageName(name)));
  const rows = index([byteFile, ...icons.map(file), ...others.map(file)]);
  queue.update("", rows, [...rows.keys()]);
  await settle();
  assert.deepEqual(calls.map(call => call.entry), [byteFile]);
  calls[0].resolve(pixel(6));
  await settle();
});

test("a replacement can change format or become unsupported without keeping the old pixels", async t => {
  const { queue, calls } = fixture(t);
  const original = file("Cover.jpg");
  const redraw = file("Cover.SVG");
  const mislabeled = file("Cover.SVG");
  const update = entry => queue.update("", index([entry]), [entry.name]);
  update(original);
  await settle();
  update(redraw);
  await settle();
  assert.ok(calls[0].signal.aborted);
  const picture = pixel(2);
  calls[1].resolve(picture);
  calls[0].resolve(pixel(1));
  await settle();
  assert.equal(queue.picture("", original), undefined);
  assert.equal(queue.picture("", redraw), picture);

  // A PDF with the same name would be refused by the helper.
  update(mislabeled);
  assert.equal(queue.picture("", mislabeled), undefined);
  assert.equal(queue.picture("", redraw), undefined);
  await settle();
  calls[2].resolve(undefined);
  await settle();
  assert.equal(queue.picture("", mislabeled), undefined);
  update(file("Cover.pdf"));
  await settle();
  assert.equal(calls.length, 3);
});

const stale = { kind: "staleListing" };
const listing = (photo, note = "Note") => ({ entries: [photo, file(note + ".txt")] });
const show = (queue, snapshot) => queue.update("", index(snapshot.entries), [snapshot.entries[0].name], snapshot);

for (const listingFirst of [true, false]) {
  test(`unrelated rename retries once with the fresh listing ${listingFirst ? "before" : "after"} the stale result`, async t => {
    const { queue, calls } = fixture(t);
    const photo = file("Lake.jpg");
    const first = listing(photo);
    const next = listing(photo, "Renamed");
    show(queue, first);
    await settle();
    if (listingFirst) {
      show(queue, next);
    }
    calls[0].resolve(stale);
    await settle();
    if (!listingFirst) {
      show(queue, first);
      queue.update("", index(first.entries.toReversed()), [photo.name], first);
      await settle();
      assert.equal(calls.length, 1);
      show(queue, next);
      await settle();
    }
    assert.equal(calls.length, 2);
    assert.equal(calls[1].entry, photo);
    const result = pixel(5);
    calls[1].resolve(result);
    await settle();
    assert.equal(queue.picture("", photo), result);
  });
}

test("a same-snapshot refresh releases its slot and shares one retry with repeated new listings", async t => {
  const pool = new ThumbnailPool(1);
  const { queue, calls } = fixture(t, pool);
  const other = fixture(t, pool);
  const photo = file("Lake.jpg");
  const pending = Promise.withResolvers();
  show(queue, listing(photo));
  await settle();
  show(other.queue, listing(file("Other.jpg")));
  calls[0].resolve({ ...stale, sameListing: pending.promise });
  await settle();
  assert.equal(other.calls.length, 1);
  pending.resolve(true);
  await settle();
  assert.equal(calls.length, 1);
  other.calls[0].resolve(pixel(4));
  await settle();
  assert.equal(calls.length, 2);
  for (let index = 0; index < 20; index++) {
    show(queue, listing(photo, String(index)));
  }
  calls[1].resolve({ ...stale, sameListing: Promise.resolve(true) });
  await settle();
  show(queue, listing(photo));
  await settle();
  assert.equal(calls.length, 2);
});

test("a retry after a rename goes behind another waiting listing and cannot repeat", async t => {
  const pool = new ThumbnailPool(1);
  const { queue, calls } = fixture(t, pool);
  const other = fixture(t, pool);
  const photo = file("Photo.jpg");
  show(queue, listing(photo));
  await settle();
  show(other.queue, listing(file("Other.jpg")));
  show(queue, listing(photo, "New"));
  calls[0].resolve(stale);
  await settle();
  assert.equal(other.calls.length, 1);
  assert.equal(calls.length, 1);
  other.calls[0].resolve(pixel(5));
  await settle();
  assert.equal(calls.length, 2);
  calls[1].resolve(stale);
  await settle();
  show(queue, listing(photo));
  await settle();
  assert.equal(calls.length, 2);
});

test("a pending same-snapshot signal cannot revive a retired row or an already used retry", async t => {
  for (const action of ["close", "leave", "replace", "rename", "declined"]) {
    const { queue, calls } = fixture(t);
    const photo = file("Photo.jpg");
    const pending = Promise.withResolvers();
    show(queue, listing(photo));
    await settle();
    calls[0].resolve({ ...stale, sameListing: pending.promise });
    await settle();
    const replacement = file(photo.name);
    if (action === "close") queue.close();
    if (action === "leave") queue.update("", index([photo]), []);
    if (action === "replace") show(queue, listing(replacement));
    if (action === "rename") show(queue, listing(photo, "Renamed"));
    await settle();
    assert.equal(calls[0].signal.aborted, action !== "declined", action);
    pending.resolve(action !== "declined");
    await settle();
    const newRequest = action === "replace" || action === "rename";
    assert.equal(calls.length, newRequest ? 2 : 1, action);
    if (newRequest) {
      assert.equal(calls[1].entry, action === "replace" ? replacement : photo);
      calls[1].resolve(pixel(3));
      await settle();
    }
    queue.close();
  }
});

test("unreadable or invalid files stay on the icon across unrelated completed listings", async t => {
  for (const failure of ["unreadable", "invalid"]) {
    const { queue, calls } = fixture(t);
    const photo = file("Photo.jpg");
    show(queue, listing(photo));
    await settle();
    show(queue, listing(photo, "Changed"));
    if (failure === "unreadable") calls[0].reject(new Error("denied"));
    else calls[0].resolve(undefined);
    await settle();
    show(queue, listing(photo, "Again"));
    await settle();
    assert.equal(calls.length, 1);
    assert.equal(queue.picture("", photo), undefined);
  }
});
