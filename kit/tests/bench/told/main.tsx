// The app of tests/bench/told_check.mjs (T1568): one window that shows the step named in STEP_FILE, so
// that the check makes one change at a time and looks at the screen after it.
import { readFileSync, writeSync } from "node:fs";
import { useEffect, useState, type FC } from "react";
import { decodedImage, Image, notifyOnNextCommit, quit, render, TemplateList, Window, type DecodedImage } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Types.
//

type RowData = { id: number; name: string };

/** What the window shows: each step of the check changes some of it, and keeps the rest. */
interface Shown {
  readonly patch?: number;
  readonly isPatchDark?: boolean;
  readonly isSideClosed?: boolean;
  readonly text?: string;
  readonly picture?: number;
  readonly isRaised?: boolean;
  readonly isDark?: boolean;
  readonly isOver?: boolean;
  readonly isHidden?: boolean;
}

//
// Constants.
//

const STEP_FILE = process.env.STEP_FILE!;
const ROWS: RowData[] = Array.from({ length: 500 }, (_, i) => ({ id: i, name: `Row ${i} of a long list` }));
const LINES = Array.from({ length: 8 }, (_, i) => `Line ${i + 1} of what a window shows`);
const PICTURE = { width: 160, height: 90 };
/** A list moves its rows by a place of its own, and a window with one is told whole. Without it the
 *  other steps reach the comparing. */
const HAS_LIST = !process.env.TOLD_NO_LIST;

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

const DarkPage = tiwi(Page)`
  bg-gray-800
`;

const Side = tiwi.view`
  flex
  flex-col
  gap-1
  p-2
  overflow-hidden
  bg-gray-200
  transition
  duration-300
`;

const Main = tiwi.view`
  flex
  flex-col
  gap-2
  p-3
  grow
`;

const Label = tiwi.text`
  text-sm
`;

const Hover = tiwi.view`
  h-8
  w-40
  rounded
  bg-blue-300
  hover:bg-blue-500
`;

const Field = tiwi.input`
  h-7
  w-full
  px-2
  rounded
  border
`;

const Card = tiwi.view`
  size-16
  rounded
  bg-gray-200
  shadow-sm
  transition
  duration-300
`;

const RaisedCard = tiwi(Card)`
  shadow-2xl
`;

const Patch = tiwi.view`
  absolute
  w-24
  h-12
  bg-blue-500
`;

const DarkPatch = tiwi(Patch)`
  bg-red-500
`;

const Over = tiwi.view`
  absolute
  left-20
  top-20
  w-60
  h-40
  p-2
  rounded
  border
  bg-gray-200
  shadow-lg
`;

const Row = tiwi.view`
  h-7
  px-2
  justify-center
  hover:bg-blue-300
`;

const Template = tiwi(TemplateList<RowData>)`
  grow
`;

//
// Component.
//

const App: FC = () => {
  const [shown, setShown] = useState<Shown>({});
  const [picture, setPicture] = useState<DecodedImage>();

  useEffect(() => {
    let last = "";
    let made = -1;
    let held: DecodedImage | undefined;
    setInterval(() => {
      const text = readFileSync(STEP_FILE, "utf8");
      if (text === last || !text.endsWith("}")) return;
      last = text;
      const { n, ...next } = JSON.parse(text) as Shown & { n: number };
      if ((next.picture ?? 0) !== made) {
        made = next.picture ?? 0;
        const rgba = new Uint8Array(PICTURE.width * PICTURE.height * 4).fill(0x40 + made * 0x60);
        // Given back before the next is made, which may then take its place in the renderer.
        held?.release();
        const image = decodedImage({ ...PICTURE, rgba });
        if (image.kind === "decoded") setPicture((held = image.image));
      }
      setShown(next);
      void notifyOnNextCommit().then(() => writeSync(2, `TOLD ${n}\n`));
    }, 30);
  }, []);

  const Ground = shown.isDark ? DarkPage : Page;
  const Raised = shown.isRaised ? RaisedCard : Card;
  const Mark = shown.isPatchDark ? DarkPatch : Patch;

  return (
    <Window id="told" title="Told" initialSize={{ width: 560, height: 360 }} isShown={!shown.isHidden} onClose={quit}>
      <Ground>
        <Side style={{ w: shown.isSideClosed ? 0 : 140 }}>
          {LINES.map(line => <Label key={line}>{line}</Label>)}
        </Side>
        <Main>
          <Field autoFocus value={shown.text ?? ""} onChangeText={() => {}} />
          <Hover />
          <Raised />
          {picture ? <Image source={{ pixels: picture }} style={{ w: 160, h: 90 }} label="Picture" /> : null}
          {HAS_LIST ? <Template items={ROWS} keyField="id" rowHeight={28} row={r => <Row><Label>{r.name}</Label></Row>} /> : null}
        </Main>
      </Ground>
      {shown.patch === undefined ? null : <Mark style={{ abs: [450, 20 + shown.patch * 90] }} />}
      {shown.isOver ? <Over><Label>Over the window</Label></Over> : null}
    </Window>
  );
};

render(<App />);
