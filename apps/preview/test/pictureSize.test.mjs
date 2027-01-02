import assert from "node:assert/strict";
import { mkdir, mkdtemp, open, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath } from "node:url";
import { pictureSize } from "../src/pictureSize.ts";

const root = fileURLToPath(new URL("../../../build/", import.meta.url));
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "preview-size-"));
after(() => rm(dir, { recursive: true, force: true }));

async function sizeOf(bytes) {
  const path = join(dir, "sample");
  await writeFile(path, bytes);
  const file = await open(path, "r");
  try {
    return await pictureSize(file.fd);
  } finally {
    await file.close();
  }
}

const number = (value, bytes, isLittle = false) => {
  const out = Buffer.alloc(bytes);
  out[isLittle ? "writeUIntLE" : "writeUIntBE"](value, 0, bytes);
  return out;
};
const text = value => Buffer.from(value, "latin1");

// A camera's notes with one entry, the orientation.
const notes = (value, isLittle = false) => Buffer.concat([
  text(isLittle ? "II" : "MM"), number(42, 2, isLittle), number(8, 4, isLittle), number(1, 2, isLittle),
  number(0x0112, 2, isLittle), number(3, 2, isLittle), number(1, 4, isLittle), number(value, 2, isLittle), number(0, 2),
]);

const marker = (kind, body) => Buffer.concat([Buffer.of(0xff, kind), number(body.length + 2, 2), body]);
const frame = (width, height, kind = 0xc0) => marker(kind, Buffer.concat([Buffer.of(8), number(height, 2), number(width, 2), Buffer.of(1, 1, 17, 0)]));
const jpeg = (...parts) => Buffer.concat([Buffer.of(0xff, 0xd8), ...parts, marker(0xda, Buffer.alloc(6)), Buffer.alloc(16)]);
const chunk = (name, body) => Buffer.concat([number(body.length, 4), text(name), body, Buffer.alloc(4)]);
const png = (width, height, ...parts) => Buffer.concat([
  text("\x89PNG\r\n\x1a\n"), chunk("IHDR", Buffer.concat([number(width, 4), number(height, 4), Buffer.of(8, 2, 0, 0, 0)])),
  ...parts, chunk("IDAT", Buffer.alloc(16)),
]);

test("a PNG and a JPEG say their size before their pixels", async () => {
  assert.deepEqual(await sizeOf(png(300, 200)), { width: 300, height: 200 });
  assert.deepEqual(await sizeOf(jpeg(frame(6000, 4000))), { width: 6000, height: 4000 });
  // Progressive, after a table, padding and more notes than one read holds.
  assert.deepEqual(await sizeOf(jpeg(marker(0xe2, Buffer.alloc(65_000)), marker(0xe2, Buffer.alloc(65_000)),
    marker(0xc4, Buffer.alloc(8)), Buffer.of(0xff), frame(640, 480, 0xc2))), { width: 640, height: 480 });
});

test("a picture the camera turned is sized upright", async () => {
  for (const [value, isTurned] of [[1, false], [3, false], [4, false], [5, true], [6, true], [8, true]]) {
    const upright = isTurned ? { width: 200, height: 300 } : { width: 300, height: 200 };
    const exif = Buffer.concat([text("Exif\0\0"), notes(value, value % 2 === 0)]);
    assert.deepEqual(await sizeOf(jpeg(marker(0xe1, exif), frame(300, 200))), upright, `JPEG ${value}`);
    assert.deepEqual(await sizeOf(jpeg(frame(300, 200), marker(0xe1, exif))), upright, `JPEG, notes last, ${value}`);
    assert.deepEqual(await sizeOf(png(300, 200, chunk("eXIf", notes(value)))), upright, `PNG ${value}`);
  }
  // Notes that are cut short or say nothing known turn nothing.
  for (const bad of [notes(9), notes(6).subarray(0, 12), text("II*\0\xff\xff\xff\xff"), Buffer.alloc(0)]) {
    assert.deepEqual(await sizeOf(jpeg(marker(0xe1, Buffer.concat([text("Exif\0\0"), bad])), frame(300, 200))),
      { width: 300, height: 200 });
  }
});

test("another, a broken or an oversized file says no size", async () => {
  const whole = jpeg(frame(300, 200));
  for (const [name, bytes] of [
    ["empty", Buffer.alloc(0)],
    ["a PDF", text("%PDF-1.4\n%%EOF\n")],
    ["text", text("generated input")],
    ["a cut PNG", png(300, 200).subarray(0, 20)],
    ["a cut JPEG", whole.subarray(0, 8)],
    ["no frame", jpeg()],
    ["no width", png(0, 200)],
    ["too wide", png(32_769, 1)],
    ["too many pixels", png(20_000, 20_000)],
    ["only padding", Buffer.concat([Buffer.of(0xff, 0xd8), Buffer.alloc(4096, 0xff)])],
    ["a part of no length", Buffer.concat([Buffer.of(0xff, 0xd8, 0xff, 0xe0, 0, 0), frame(3, 2)])],
  ]) {
    assert.equal(await sizeOf(bytes), undefined, name);
  }
});
