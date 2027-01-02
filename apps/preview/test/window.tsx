// The shipped windows over a picture that needs no decoder, for window.py (T3165): the base's picture
// helper is on the image alone.
import { decodedImage, fake, Fakes, render, type DecodedImage } from "@rouge-kit/react";
import { PreviewWindows } from "../src/previewWindows.tsx";
import { useDocument, type DocumentController } from "../src/useDocument.ts";

const WIDTH = 2400;
const HEIGHT = 1600;

let pixels: DecodedImage | undefined;

function picture(): DocumentController {
  if (!pixels) {
    const drawn = decodedImage({ width: WIDTH, height: HEIGHT, rgba: new Uint8Array(WIDTH * HEIGHT * 4).fill(160) });
    if (drawn.kind !== "decoded") {
      throw new Error(`Cannot draw the picture: ${drawn.kind}`);
    }
    pixels = drawn.image;
  }
  return {
    kind: "picture", image: pixels, format: "png",
    original: { width: WIDTH, height: HEIGHT, unit: "pixels" }, page: 1, pages: 1,
  };
}

render(
  <Fakes fakes={[fake(useDocument, picture)]}>
    <PreviewWindows />
  </Fakes>,
);
