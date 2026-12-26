// The worst case for the C library's memory pools (tests/bench/pools.py, T522): a long list to scroll
// while pictures come beside it, eight a second, each by both ways an app has. One is a file the
// renderer decodes on its own threads; the other is pixels made in the app's thread and copied for the
// drawing (`decodedImage`), as a picture reader's are.
import { useEffect, useRef, useState, type FC } from "react";
import { decodedImage, Image, render, TemplateList, type DecodedImage } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

interface Item {
  readonly id: number;
  readonly label: string;
}

const ITEMS: readonly Item[] = Array.from({ length: 5000 }, (_, id) => ({ id, label: `Row ${id}, with a line of text as long as a file's name` }));
const PICTURES = (process.env.POOLS_PICTURES ?? "").split(":").filter(Boolean);
const SIZE = { width: 1040, height: 650 };
const EVERY_MS = 125;

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-row
  w-full
  h-full
  bg-white
`;

const Rows = tiwi(TemplateList<Item>)`
  grow
  min-h-0
  h-full
`;

const Row = tiwi.view`
  h-7
  px-3
  justify-center
`;

const Label = tiwi.text`
  text-xs
`;

const Side = tiwi.view`
  flex
  flex-col
  w-[260px]
  h-full
`;

const Picture = tiwi(Image)`
  w-[260px]
  h-[200px]
`;

//
// Component.
//

const Pictures: FC = () => {
  const [turn, setTurn] = useState(0);
  const [made, setMade] = useState<DecodedImage>();
  const last = useRef<DecodedImage>(undefined);
  useEffect(() => {
    const timer = setInterval(() => {
      const answer = decodedImage({ ...SIZE, rgba: new Uint8Array(SIZE.width * SIZE.height * 4).fill(200) });
      if (answer.kind === "decoded") {
        last.current?.release();
        last.current = answer.image;
        setMade(answer.image);
      }
      setTurn(n => n + 1);
    }, EVERY_MS);
    return () => clearInterval(timer);
  }, []);
  const path = PICTURES[turn % PICTURES.length];
  return (
    <Side>
      {path ? <Picture source={{ path }} label="A file" testID="pools-file" /> : undefined}
      {made ? <Picture source={{ pixels: made }} label="Pixels" testID="pools-pixels" /> : undefined}
    </Side>
  );
};

const App: FC = () => (
  <Page>
    <Rows testID="pools-list" items={ITEMS} keyField="id" rowHeight={28} row={item => <Row><Label>{item.label}</Label></Row>} />
    <Pictures />
  </Page>
);

render(<App />);
