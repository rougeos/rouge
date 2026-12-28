// Which pictures of apps are drawn by their shape in the bar, and with what ink.
import assert from "node:assert/strict";
import { test } from "node:test";
import { pictureOnBlack } from "../src/pictureOnBlack.ts";

const of = (...pixels) => ({ width: pixels.length, height: 1, rgba: new Uint8Array(pixels.flat()) });

test("a dark picture is drawn by its shape, in the bar's ink", () => {
  const drawn = pictureOnBlack(of([20, 20, 20, 255], [0, 0, 0, 100], [255, 255, 255, 0]));
  assert.deepEqual([...drawn.rgba], [255, 255, 255, 230, 255, 255, 255, 90, 255, 255, 255, 0]);
  assert.deepEqual([drawn.width, drawn.height], [3, 1]);
});

test("one that is seen on black is the one that was sent", () => {
  for (const seen of [of([255, 255, 255, 255]), of([200, 40, 40, 255]), of([0, 0, 0, 255], [240, 240, 240, 255])]) {
    assert.equal(pictureOnBlack(seen), seen);
  }
});

test("a light speck does not make a dark picture seen", () => {
  const dark = Array.from({ length: 15 }, () => [10, 10, 10, 255]);
  assert.equal(pictureOnBlack(of(...dark, [255, 255, 255, 255])).rgba[0], 255);
});
