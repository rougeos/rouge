// A window that asks to open at the size of its document (test/content_size.py, T668;
// `<Window initialContentSize>`, docs/proposals/window-content-size.md). The document is a box of
// its own size in the middle of the window's content, or as much of it as fits.
//
// CONTENT_SIZES: the document of each window the app opens, one after another, with commas:
//   `864x540`, or `none` for a window whose app gives no size. After each but the last, the app
//   removes its window and, a moment later, renders another (an app that runs without a window).
// CONTENT_PROPORTIONAL: "1" asks for a size made smaller in proportion.
// CONTENT_LAYOUT: `card` (the default: the app's own frame, with a `WindowContent`), `sidebar` (the
//   same, with a sidebar beside it), `frame` (the frame alone) or `bare` (no frame at all).
// CONTENT_AFTER_MS: the size is known only that long after the first render; the window says it is
//   loading until then.
// CONTENT_AGAIN: a second size, given half a second after the first.
// CONTENT_OPEN_AFTER_MS: the first window is rendered that long after the start.
import { useEffect, useState, type FC } from "react";
import { Column, Row, WindowContent, WindowFrame } from "@rouge-kit/components";
import { render, Window, type ContentSize } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const parse = (text: string): ContentSize | undefined => {
  const [width, height] = text.split("x").map(Number);
  return width && height ? { width, height, isProportional: process.env.CONTENT_PROPORTIONAL === "1" } : undefined;
};

const SIZES = (process.env.CONTENT_SIZES ?? "864x540").split(",").map(parse);
const AGAIN = parse(process.env.CONTENT_AGAIN ?? "");
const LAYOUT = process.env.CONTENT_LAYOUT ?? "card";
const AFTER_MS = Number(process.env.CONTENT_AFTER_MS ?? 0);
const OPEN_AFTER_MS = Number(process.env.CONTENT_OPEN_AFTER_MS ?? 0);
const AGAIN_MS = 500;
const EACH_MS = 1200;
const BETWEEN_MS = 400;

//
// Style.
//

const Area = tiwi(Column)`
  w-full
  h-full
  items-center
  justify-center
`;

const Document = tiwi.view`
  max-w-full
  max-h-full
  bg-accent
`;

const Side = tiwi.view`
  w-[200px]
  shrink-0
`;

const Beside = tiwi(Row)`
  w-full
  h-full
`;

//
// Component.
//

const App: FC = () => {
  const [index, setIndex] = useState(0);
  const [isOpen, setOpen] = useState(OPEN_AFTER_MS === 0);
  const [isKnown, setKnown] = useState(AFTER_MS === 0);
  const [isAgain, setAgain] = useState(false);

  useEffect(() => {
    const timers = [
      setTimeout(() => setOpen(true), OPEN_AFTER_MS),
      setTimeout(() => setKnown(true), AFTER_MS),
      ...(AGAIN ? [setTimeout(() => setAgain(true), AGAIN_MS)] : []),
      ...SIZES.slice(1).flatMap((_, i) => [
        setTimeout(() => setOpen(false), (i + 1) * EACH_MS),
        setTimeout(() => {
          setIndex(i + 1);
          setOpen(true);
        }, (i + 1) * EACH_MS + BETWEEN_MS),
      ]),
    ];
    return () => timers.forEach(clearTimeout);
  }, []);

  const size = isAgain ? AGAIN : isKnown ? SIZES[index] : undefined;
  const area = (
    <Area role="none" testID="cs-area">
      <Document role="none" style={size && { w: size.width, h: size.height }} testID="cs-document" />
    </Area>
  );
  const content = <WindowContent isAlone={LAYOUT !== "sidebar"} testID="cs-content">{area}</WindowContent>;
  const framed = (
    <WindowFrame title="Document" isAppWindow layout="unified" toolbar={<Row />}>
      {LAYOUT === "frame" ? area : LAYOUT === "sidebar" ? <Beside><Side role="none" />{content}</Beside> : content}
    </WindowFrame>
  );

  if (!isOpen) return null;
  return (
    <Window key={index} initialContentSize={size} isLoading={!isKnown} onClose={() => setOpen(false)}>
      {LAYOUT === "bare" ? area : framed}
    </Window>
  );
};

render(<App />);
