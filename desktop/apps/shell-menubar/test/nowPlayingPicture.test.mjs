// The song's picture in the bar (T677): made for the pixels of its place, and two alike told so.
import assert from "node:assert/strict";
import { test } from "node:test";
import { isSamePicture, pictureAt } from "../src/nowPlayingPicture.ts";

/** A square `side` wide, each pixel what `of(x, y)` says. */
const square = (side, of) => {
  const rgba = new Uint8Array(side * side * 4);
  for (let y = 0; y < side; y++) {
    for (let x = 0; x < side; x++) {
      rgba.set(of(x, y), (y * side + x) * 4);
    }
  }
  return { width: side, height: side, rgba };
};

test("a checkerboard of single pixels is averaged to its mean, never one of its colors", () => {
  const board = square(128, (x, y) => ((x + y) % 2 ? [255, 255, 255, 255] : [0, 0, 0, 255]));
  for (const side of [16, 28, 32, 36, 40, 70, 80]) {
    const small = pictureAt(board, side);
    assert.deepEqual([small.width, small.height, small.rgba.length], [side, side, side * side * 4]);
    const reds = small.rgba.filter((_, i) => i % 4 === 0);
    // A part of a pixel weighs as much as it is: the mean is near the middle everywhere.
    assert.ok(Math.min(...reds) > 90 && Math.max(...reds) < 165, `${side}: ${Math.min(...reds)} to ${Math.max(...reds)}`);
  }
});

test("a flat color stays itself, and a clear pixel gives none of its color", () => {
  const flat = pictureAt(square(128, () => [12, 130, 250, 255]), 28);
  assert.deepEqual([...new Set(flat.rgba.join(",").match(/\d+,\d+,\d+,\d+/g))], ["12,130,250,255"]);
  const half = pictureAt(square(4, x => (x % 2 ? [255, 0, 0, 0] : [0, 0, 200, 255])), 2);
  assert.deepEqual([...half.rgba.slice(0, 4)], [0, 0, 200, 128]);
});

test("a picture no larger than its place is the one that was sent", () => {
  const picture = square(128, () => [1, 2, 3, 255]);
  assert.equal(pictureAt(picture, 128), picture);
  assert.equal(pictureAt(picture, 160), picture);
});

test("the same pixels are the same picture, one changed pixel is another", () => {
  const a = square(8, (x, y) => [x, y, 0, 255]);
  assert.ok(isSamePicture(a, square(8, (x, y) => [x, y, 0, 255])));
  assert.ok(!isSamePicture(a, square(8, (x, y) => [x, y, x === 7 && y === 7 ? 1 : 0, 255])));
  assert.ok(!isSamePicture(a, square(4, (x, y) => [x, y, 0, 255])));
});
