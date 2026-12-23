// A window that makes its picture at the size it is shown, as a viewer of documents does (test/
// first_size.py, T865). The window says it is loading until the picture is there. The check reads
// which of the two each drawn frame holds (the scroll recorder's keys, KIT_SCROLL_RECORD, which
// names only areas that scroll: both do), and here what the app was told and what it made.
//
// FIRST_SIZE_DOCUMENT: the document's own size (`864x540`), given to the window
//   (`initialContentSize`, smaller in proportion where the screen has no room). None: the window
//   opens at the app's first size.
// FIRST_SIZE_KEPT: the size the person left the window at (`800x500`), given back as `initialSize`.
// FIRST_SIZE_KNOWN_MS: the document's size is known only that long after the first render, as when it
//   is read from the file (default 0). The box is there from then on.
// FIRST_SIZE_MAKE_MS: how long a picture takes to make (default 20).
// FIRST_SIZE_OUT: a JSON line for each render and each picture.
import { appendFileSync } from "node:fs";
import { useEffect, useRef, useState, type FC } from "react";
import { Row, WindowContent, WindowFrame } from "@rouge-kit/components";
import { type ContentSize, type HostNode, render, useDisplayScale, useViewSize, type ViewSize, Window } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const [WIDTH, HEIGHT] = (process.env.FIRST_SIZE_DOCUMENT ?? "").split("x").map(Number);
const DOCUMENT: ContentSize | undefined = WIDTH && HEIGHT ? { width: WIDTH, height: HEIGHT, isProportional: true } : undefined;
const [KEPT_WIDTH, KEPT_HEIGHT] = (process.env.FIRST_SIZE_KEPT ?? "").split("x").map(Number);
const KEPT = KEPT_WIDTH && KEPT_HEIGHT ? { width: KEPT_WIDTH, height: KEPT_HEIGHT } : undefined;
const KNOWN_MS = Number(process.env.FIRST_SIZE_KNOWN_MS ?? 0);
const MAKE_MS = Number(process.env.FIRST_SIZE_MAKE_MS ?? 20);
const OUT = process.env.FIRST_SIZE_OUT ?? "";

const note = (what: string, size: ViewSize | undefined, scale: number) => {
  if (OUT) appendFileSync(OUT, JSON.stringify({ what, size: size ? [size.width, size.height] : null, scale, at: Date.now() }) + "\n");
};

//
// Style.
//

const Box = tiwi.view`
  w-full
  h-full
`;

const Loading = tiwi.scroll`
  w-full
  h-full
`;

const Picture = tiwi.scroll`
  bg-accent
`;

const Tall = tiwi.view`
  w-full
  h-[3000px]
`;

//
// Component.
//

const Viewer: FC = () => {
  const box = useRef<HostNode>(null);
  const size = useViewSize(box, { when: "settled" });
  const scale = useDisplayScale();
  const [isKnown, setIsKnown] = useState(KNOWN_MS === 0);
  const [picture, setPicture] = useState<ViewSize>();
  note("render", size, scale);

  useEffect(() => {
    if (isKnown) return;
    const reading = setTimeout(() => setIsKnown(true), KNOWN_MS);
    return () => clearTimeout(reading);
  }, [isKnown]);

  useEffect(() => {
    if (!size) return;
    const making = setTimeout(() => {
      note("picture", size, scale);
      setPicture(size);
    }, MAKE_MS);
    return () => clearTimeout(making);
  }, [size, scale]);

  return (
    <Window initialSize={KEPT} initialContentSize={isKnown ? DOCUMENT : undefined} isLoading={!picture} onClose={() => process.exit(0)}>
      <WindowFrame title="Document" isAppWindow layout="unified" toolbar={<Row />}>
        <WindowContent isAlone>
          {isKnown && (
            <Box ref={box} testID="fs-box">
              {picture ? (
                <Picture testID="fs-picture" style={{ w: picture.width, h: picture.height }}>
                  <Tall />
                </Picture>
              ) : (
                <Loading testID="fs-loading">
                  <Tall />
                </Loading>
              )}
            </Box>
          )}
        </WindowContent>
      </WindowFrame>
    </Window>
  );
};

render(<Viewer />);
