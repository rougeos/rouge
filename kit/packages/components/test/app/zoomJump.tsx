// The view that test/zoom_jump.py pinches, scrolls and commands: a picture in a zoom view that
// fills the window. Keys: f and 1 2 5 3 ask for a zoom, r makes the view smaller and back,
// p gives the content another shape and back, o opens another view in the place of this one.
import { useRef, useState, type FC } from "react";
import { render, type Zoom } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row, ZoomView, type ZoomViewHandle } from "../../src/index.ts";

//
// Style.
//

const Page = tiwi(Row)`
  w-full
  h-full
  bg-surface-1
`;

const Side = tiwi(Column)`
  flex-1
  h-full
`;

const RightGap = tiwi.view`
  w-50
`;

const BottomGap = tiwi.view`
  h-25
`;

const Content = tiwi.view`
  w-full
  h-full
  bg-[#b8d4f0]
`;

//
// Component.
//

const ZOOMS: Record<string, Zoom> = { f: "fit", "1": 1, "2": 2, "5": 0.5, "3": 3 };
const WIDE = { width: 1440, height: 960 };
const TALL = { width: 900, height: 1200 };

const App: FC = () => {
  const view = useRef<ZoomViewHandle>(null);
  const [zoom, setZoom] = useState<Zoom>("fit");
  const [isSmall, setIsSmall] = useState(false);
  const [isTall, setIsTall] = useState(false);
  const [opened, setOpened] = useState(0);

  return (
    <Page
      focusable
      autoFocus
      keys={[...Object.keys(ZOOMS), "r", "p", "o"]}
      onKeyDown={e => {
        if (e.key === "r") setIsSmall(was => !was);
        else if (e.key === "p") setIsTall(was => !was);
        else if (e.key === "o") setOpened(was => was + 1);
        else view.current?.zoomTo(ZOOMS[e.key]!);
      }}
    >
      <Side>
        <ZoomView key={opened} ref={view} contentSize={isTall ? TALL : WIDE} zoom={zoom} minZoom={0.1} maxZoom={3} testID="zoom" onSettled={s => setZoom(s.zoom)}>
          <Content />
        </ZoomView>
        {isSmall && <BottomGap />}
      </Side>
      {isSmall && <RightGap />}
    </Page>
  );
};
render(<App />);
