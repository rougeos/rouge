// Pictures too large to go up with a frame (test/large_images.py; T1146), each file of one color.
// Every box is light gray (#d8d8d8) where no picture is drawn.
//
// - `li-next` gives `li-pair` the next file (the first after the last), as the same element's new source. `li-mark`, black at
//   first, takes the file's color at its onLoad: what an app draws once it is told.
// - `li-grow` grows the box of `li-box`, whose picture is then decoded again for it.
// - `li-toggle` mounts and unmounts `li-gone`.
// - `li-spin` starts something that moves, for a count of the frames.
//
// A load is printed as "image-load: ID N", one line each in the file IMAGES_EVENTS.
import { appendFileSync } from "node:fs";
import { join } from "node:path";
import { useState, type FC } from "react";
import { Image, render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const FOLDER = process.env.IMAGES_DIR ?? "";
const EVENTS = process.env.IMAGES_EVENTS ?? "/dev/stderr";
const COLORS = (process.env.IMAGES_COLORS ?? "").split(",");
const file = (n: number) => ({ path: join(FOLDER, `large-${n}.png`) });
const SMALL = { path: join(FOLDER, "small.png") };

const loaded = (id: string, n: number) => appendFileSync(EVENTS, `image-load: ${id} ${n}\n`);

//
// Style.
//

const Page = tiwi.view`
  w-full
  h-full
  bg-white
`;

const Mark = tiwi.view`
  absolute
  left-0
  top-0
  w-[40px]
  h-[40px]
`;

const Pair = tiwi(Image)`
  absolute
  left-[50px]
  top-0
  w-[300px]
  h-[200px]
  bg-[#d8d8d8]
`;

const Gone = tiwi(Image)`
  absolute
  left-[400px]
  top-0
  w-[300px]
  h-[200px]
  bg-[#d8d8d8]
`;

const Box = tiwi(Image)`
  absolute
  left-0
  top-[220px]
  bg-[#d8d8d8]
`;

const Small = tiwi(Image)`
  absolute
  left-[720px]
  top-[60px]
  w-[40px]
  h-[40px]
  bg-[#d8d8d8]
`;

const Spinner = tiwi.view`
  absolute
  left-[720px]
  top-0
  w-[40px]
  h-[40px]
  bg-[#306030]
  animate-spin
`;

const Button = tiwi.view`
  absolute
  w-0
  h-0
`;

//
// Component.
//

const App: FC = () => {
  const [at, setAt] = useState(-1);
  const [told, setTold] = useState(-1);
  const [isGrown, setIsGrown] = useState(false);
  const [hasGone, setHasGone] = useState(false);
  const [isSpinning, setIsSpinning] = useState(false);
  const tell = (n: number) => {
    loaded("li-pair", n);
    setTold(n);
  };
  return (
    <Page>
      <Mark testID="li-mark" style={{ fill: COLORS[told] ?? "#000000" }} />
      {at < 0 ? undefined : <Pair testID="li-pair" source={file(at)} fit="none" label="at its own size" onLoad={() => tell(at)} />}
      <Box testID="li-box" source={file(0)} fit="cover" label="in a box that grows" style={isGrown ? { w: 640, h: 400 } : { w: 120, h: 80 }} onLoad={() => loaded("li-box", 0)} />
      {hasGone ? <Gone testID="li-gone" source={file(1)} fit="none" label="taken away" onLoad={() => loaded("li-gone", 1)} /> : undefined}
      <Small testID="li-small" source={SMALL} fit="cover" label="small" onLoad={() => loaded("li-small", 0)} />
      {isSpinning ? <Spinner /> : undefined}
      <Button role="button" aria-label="Next" testID="li-next" onPress={() => setAt(n => (n + 1) % COLORS.length)} />
      <Button role="button" aria-label="Grow" testID="li-grow" onPress={() => setIsGrown(true)} />
      <Button role="button" aria-label="Toggle" testID="li-toggle" onPress={() => setHasGone(is => !is)} />
      <Button role="button" aria-label="Spin" testID="li-spin" onPress={() => setIsSpinning(is => !is)} />
    </Page>
  );
};

render(<App />);
