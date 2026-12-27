// Image elements that draw decoded pixels (test/decoded_pixels.py; T642, docs/images.md): a picture
// of 40 by 20, its left half red and its right half blue, in boxes of 140 by 140 that are light gray
// where nothing is drawn; and what pictures cost. Buttons: the array the picture was made of is
// written over, and its buffer given away as to a worker; the picture of one box is released, then the app renders again; a page of 2000 by
// 3000 is made, shown and taken away; 2,000 pictures of 32 by 32 are made and kept, then let go; 200
// pictures of 4 MiB are made and dropped, one a turn; the garbage is collected. Readouts: how many of those were refused, and what each box was told.
import { useRef, useState, type FC } from "react";
import { setFlagsFromString } from "node:v8";
import { runInNewContext } from "node:vm";
import { decodedImage, Image, render, type DecodedImage } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const HALVES = { width: 40, height: 20, rgba: new Uint8Array(40 * 20 * 4) };
for (let i = 0; i < 40 * 20; i++) HALVES.rgba.set(i % 40 < 20 ? [224, 48, 48, 255] : [48, 80, 224, 255], i * 4);

const made = (pixels: { readonly width: number; readonly height: number; readonly rgba: Uint8Array }): DecodedImage => {
  const result = decodedImage(pixels);
  if (result.kind !== "decoded") throw new Error(`refused: ${result.kind}`);
  return result.image;
};
const SHARED = made(HALVES);
const LET_GO = made(HALVES);

const MANY = 200;
const SMALL = 2000;

function collect() {
  setFlagsFromString("--expose-gc");
  const gc = runInNewContext("gc") as () => void;
  setFlagsFromString("--no-expose-gc");
  gc();
  gc();
}

//
// Props.
//

interface ActProps {
  readonly id: string;
  readonly onPress: () => void;
}

interface OutProps {
  readonly id: string;
  readonly value: string;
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

const PageBox = tiwi(Image)`
  w-[100px]
  h-[150px]
  bg-[#d8d8d8]
`;

const Edged = tiwi(Box)`
  border-4
  border-[#00a040]
  rounded-[20px]
`;

const Hidden = tiwi.view`
  w-0
  h-0
`;

//
// Component.
//

const Act: FC<ActProps> = props => {
  const { id, onPress } = props;
  return <Hidden role="button" aria-label={id} testID={id} onPress={onPress} />;
};

const Out: FC<OutProps> = props => {
  const { id, value } = props;
  return <Hidden role="status" aria-label={`${id}=${value}`} testID={id} />;
};

const App: FC = () => {
  const [, setTicks] = useState(0);
  const [page, setPage] = useState<DecodedImage>();
  const [many, setMany] = useState({ made: 0, refused: 0, turn: 0 });
  const small = useRef<readonly DecodedImage[]>([]);
  const told = useRef<string[]>([]);
  const tell = (text: string) => {
    told.current.push(text);
    setTicks((n) => n + 1);
  };
  const makeMany = () => {
    const seen = { made: 0, refused: 0 };
    const next = () => {
      // As a decoder's answers come: an array and a picture each, both dropped at once.
      if (decodedImage({ width: 1024, height: 1024, rgba: new Uint8Array(4 << 20).fill(seen.made + 1) }).kind === "decoded") seen.made++;
      else seen.refused++;
      if (seen.made + seen.refused < MANY) setTimeout(next, 0);
      else setMany((old) => ({ ...seen, turn: old.turn + 1 }));
    };
    next();
  };
  return (
    <Page>
      <Box testID="dp-contain" source={{ pixels: SHARED }} label="contain" onLoad={(s) => tell(`contain ${s.width} ${s.height}`)} />
      <Box testID="dp-cover" source={{ pixels: SHARED }} fit="cover" align="left" label="cover, left" />
      <Box testID="dp-none" source={{ pixels: SHARED }} fit="none" align="bottomRight" label="its own size" />
      <Box testID="dp-let-go" source={{ pixels: LET_GO }} fit="fill" label="released" onError={(e) => tell(`let-go ${e.kind}`)} />
      <Edged testID="dp-edged" source={{ pixels: SHARED }} fit="fill" label="with a border" />
      {page ? <PageBox testID="dp-page" source={{ pixels: page }} label="a page" /> : undefined}
      <Act id="do-scribble" onPress={() => {
        HALVES.rgba.fill(0);
        structuredClone(HALVES.rgba.buffer, { transfer: [HALVES.rgba.buffer] });
        setTicks((n) => n + 1);
      }} />
      <Act id="do-release" onPress={() => LET_GO.release()} />
      <Act id="do-render" onPress={() => setTicks((n) => n + 1)} />
      <Act id="do-page" onPress={() => setPage(made({ width: 2000, height: 3000, rgba: new Uint8Array(24_000_000).fill(200) }))} />
      <Act id="do-no-page" onPress={() => {
        page?.release();
        setPage(undefined);
      }} />
      <Act id="do-small" onPress={() => {
        small.current = small.current.length > 0 ? [] : Array.from({ length: SMALL }, () => made({ width: 32, height: 32, rgba: new Uint8Array(4096).fill(7) }));
      }} />
      <Act id="do-many" onPress={makeMany} />
      <Act id="do-collect" onPress={collect} />
      <Out id="out-told" value={told.current.join(",")} />
      <Out id="out-many" value={`${many.made} made, ${many.refused} refused, turn ${many.turn}`} />
    </Page>
  );
};

render(<App />);
