// Image elements (test/images.py; docs/images.md): pictures of known colors in boxes of known size
// in an ordinary window, each with a testID. The card (tests/data/pictures/card.png) is 400 by 200:
// its left half red, its right half blue, a yellow square of 80 in its middle. Every box is 140 by
// 140 and light gray (#d8d8d8) where no picture is drawn. A failure is printed on standard error
// as "image-error: ID REASON", a load as "image-load: ID W H".
import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { FC } from "react";
import { Image, render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const PICTURES = process.env.IMAGES_DIR ?? "";
const CARD = { path: join(PICTURES, "card.png") };
const CARD_BYTES = { bytes: new Uint8Array(readFileSync(join(PICTURES, "card.png"))) };

//
// Style.
//

const Page = tiwi.view`
  w-full
  h-full
  p-[10px]
  gap-[10px]
  flex
  flex-row
  flex-wrap
  items-start
  bg-white
`;

const Box = tiwi(Image)`
  w-[140px]
  h-[140px]
  bg-[#d8d8d8]
`;

//
// Component.
//

const loaded = (id: string, s: { readonly width: number; readonly height: number }) => console.error(`image-load: ${id} ${s.width} ${s.height}`);
const failed = (id: string, e: { readonly reason: string }) => console.error(`image-error: ${id} ${e.reason}`);

const App: FC = () => (
  <Page>
    <Box testID="im-cover" source={CARD} fit="cover" label="cover" onLoad={s => loaded("im-cover", s)} onError={e => failed("im-cover", e)} />
    <Box testID="im-contain" source={CARD} fit="contain" label="contain" onLoad={s => loaded("im-contain", s)} onError={e => failed("im-contain", e)} />
    <Box testID="im-cover-left" source={CARD} fit="cover" align="left" label="cover, left" onLoad={s => loaded("im-cover-left", s)} onError={e => failed("im-cover-left", e)} />
    <Box testID="im-missing" source={{ path: join(PICTURES, "missing.png") }} label="missing" onLoad={s => loaded("im-missing", s)} onError={e => failed("im-missing", e)} />
    <Box testID="im-bytes" source={CARD_BYTES} fit="cover" label="bytes" onLoad={s => loaded("im-bytes", s)} onError={e => failed("im-bytes", e)} />
    <Box testID="im-same" source={CARD} fit="cover" label="the same as cover" onLoad={s => loaded("im-same", s)} onError={e => failed("im-same", e)} />
  </Page>
);

render(<App />);
