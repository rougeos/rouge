// Image elements (test/images.py; docs/images.md): pictures of known colors in boxes of known size
// in an ordinary window, each with a testID. The card (tests/data/pictures/card.png) is 400 by 200:
// its left half red, its right half blue, a yellow square of 80 in its middle. Every box is 140 by
// 140 and light gray (#d8d8d8) where no picture is drawn. A failure is printed on standard error
// as "image-error: ID KIND DETAIL", a load as "image-load: ID W H", one line each in the file
// IMAGES_EVENTS (not on standard error, where a write of the backend's could split one). `im-grow` (a button of no size)
// widens `im-resize` by 4 points a press, for the check that a box resized many times is decoded
// for again once, after it stops. `im-swap` (the same) puts the tall picture, gray in its middle, in
// the card's place in the row of `im-swap-*`: as the same element's new source, and as a new element
// with the same testID. That row is apart, so that the swap moves none of its boxes: a box that moves
// is told again, and the faults this is for (T672) do not show. `im-mount`
// mounts `im-late`, which shows what `im-cover` already does.
import { appendFileSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { useState, type FC } from "react";
import { Image, render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const PICTURES = process.env.IMAGES_DIR ?? "";
const CARD = { path: join(PICTURES, "card.png") };
const CARD_BYTES = { bytes: new Uint8Array(readFileSync(join(PICTURES, "card.png"))) };
const TALL = { path: join(PICTURES, "tall.png") };
const TALL_BYTES = { bytes: new Uint8Array(readFileSync(join(PICTURES, "tall.png"))) };
const NOT_A_PICTURE = { bytes: new Uint8Array([1, 2, 3, 4]) };
const HUGE = { bytes: pngHeader(9000, 9000) };

/** The start of a PNG whose header says `w` by `h`: over the limits before any pixel is read. */
function pngHeader(w: number, h: number): Uint8Array {
  const ihdr = new Uint8Array(17);
  const v = new DataView(ihdr.buffer);
  ihdr.set([73, 72, 68, 82]);
  v.setUint32(4, w);
  v.setUint32(8, h);
  ihdr.set([8, 6, 0, 0, 0], 12);
  const out = new Uint8Array(8 + 4 + 17 + 4);
  const o = new DataView(out.buffer);
  out.set([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);
  o.setUint32(8, 13);
  out.set(ihdr, 12);
  o.setUint32(29, crc32(ihdr));
  return out;
}

function crc32(b: Uint8Array): number {
  let c = ~0;
  for (const x of b) {
    c ^= x;
    for (let k = 0; k < 8; k++) c = (c >>> 1) ^ (0xedb88320 & -(c & 1));
  }
  return ~c >>> 0;
}

//
// Style.
//

const Page = tiwi.view`
  w-full
  h-full
  p-[10px]
  gap-[10px]
  flex
  flex-col
  bg-white
`;

const Rows = tiwi.view`
  gap-[10px]
  flex
  flex-row
  flex-wrap
  items-start
`;

const Grow = tiwi.view`
  w-0
  h-0
`;

const Box = tiwi(Image)`
  w-[140px]
  h-[140px]
  bg-[#d8d8d8]
`;

const Small = tiwi(Box)`
  w-[100px]
  h-[100px]
`;

const Swaps = tiwi.view`
  gap-[10px]
  flex
  flex-row
  items-start
`;

//
// Component.
//

const EVENTS = process.env.IMAGES_EVENTS ?? "/dev/stderr";
const loaded = (id: string, s: { readonly width: number; readonly height: number }) => appendFileSync(EVENTS, `image-load: ${id} ${s.width} ${s.height}\n`);
const failed = (id: string, e: { readonly kind: string; readonly detail: string }) => appendFileSync(EVENTS, `image-error: ${id} ${e.kind} ${e.detail}\n`);

const App: FC = () => {
  const [steps, setSteps] = useState(0);
  const [isSwapped, setIsSwapped] = useState(false);
  const [hasLate, setHasLate] = useState(false);
  const file = isSwapped ? TALL : CARD;
  const bytes = isSwapped ? TALL_BYTES : CARD_BYTES;
  const mount = isSwapped ? "second" : "first";
  return (
    <Page>
      <Rows>
        <Box testID="im-cover" source={CARD} fit="cover" label="cover" onLoad={s => loaded("im-cover", s)} onError={e => failed("im-cover", e)} />
        <Box testID="im-contain" source={CARD} fit="contain" label="contain" onLoad={s => loaded("im-contain", s)} onError={e => failed("im-contain", e)} />
        <Box testID="im-cover-left" source={CARD} fit="cover" align="left" label="cover, left" onLoad={s => loaded("im-cover-left", s)} onError={e => failed("im-cover-left", e)} />
        <Box testID="im-missing" source={{ path: join(PICTURES, "missing.png") }} label="missing" onLoad={s => loaded("im-missing", s)} onError={e => failed("im-missing", e)} />
        <Box testID="im-bytes" source={CARD_BYTES} fit="cover" label="bytes" onLoad={s => loaded("im-bytes", s)} onError={e => failed("im-bytes", e)} />
        <Box testID="im-same" source={CARD} fit="cover" label="the same as cover" onLoad={s => loaded("im-same", s)} onError={e => failed("im-same", e)} />
        <Box testID="im-corrupt" source={{ path: join(PICTURES, "corrupt.png") }} label="corrupt" onLoad={s => loaded("im-corrupt", s)} onError={e => failed("im-corrupt", e)} />
        <Box testID="im-not-a-picture" source={NOT_A_PICTURE} label="not a picture" onLoad={s => loaded("im-not-a-picture", s)} onError={e => failed("im-not-a-picture", e)} />
        <Box testID="im-folder" source={{ path: PICTURES }} label="a folder" onLoad={s => loaded("im-folder", s)} onError={e => failed("im-folder", e)} />
        <Box testID="im-huge" source={HUGE} label="huge" onLoad={s => loaded("im-huge", s)} onError={e => failed("im-huge", e)} />
        <Box testID="im-resize" source={CARD} fit="cover" label="resized" style={{ w: 60 + steps * 4, h: 60 }} onLoad={s => loaded("im-resize", s)} onError={e => failed("im-resize", e)} />
        <Grow role="button" aria-label="Grow" testID="im-grow" onPress={() => setSteps(n => n + 1)} />
        <Grow role="button" aria-label="Swap" testID="im-swap" onPress={() => setIsSwapped(true)} />
        <Grow role="button" aria-label="Mount" testID="im-mount" onPress={() => setHasLate(true)} />
      </Rows>
      <Swaps>
        <Small testID="im-swap-file" source={file} fit="cover" label="another file" />
        <Small testID="im-swap-bytes" source={bytes} fit="cover" label="other bytes" />
        <Small key={`file-${mount}`} testID="im-swap-new-file" source={file} fit="cover" label="a new element, from a file" />
        <Small key={`bytes-${mount}`} testID="im-swap-new-bytes" source={bytes} fit="cover" label="a new element, from bytes" />
        <Small key={`size-${mount}`} testID="im-swap-new-size" source={file} fit="cover" label="a new, larger element" style={isSwapped ? {} : { w: 50, h: 50 }} />
        {hasLate ? <Box testID="im-late" source={CARD} fit="cover" label="shown elsewhere already" onLoad={s => loaded("im-late", s)} /> : undefined}
      </Swaps>
    </Page>
  );
};

render(<App />);
