// The view that test/zoom_pixels.py pinches and reads back by its pixels: a picture whose every cell
// has a color of its own, in a zoom view that starts at a part of a pixel. Keys: f and 1 2 ask for a
// zoom.
import { useRef, useState, type FC } from "react";
import { Image, render, type Zoom } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row, ZoomView, type ZoomViewHandle } from "../../src/index.ts";

//
// Style.
//

const Page = tiwi(Column)`
  w-full
  h-full
  bg-surface-1
`;

const Beside = tiwi(Row)`
  flex-1
  w-full
`;

const Above = tiwi.view`
  h-[20.3px]
`;

const Before = tiwi.view`
  w-[30.3px]
`;

const Rest = tiwi(Column)`
  flex-1
  h-full
`;

const Picture = tiwi(Image)`
  w-full
  h-full
`;

//
// Component.
//

const ZOOMS: Record<string, Zoom> = { f: "fit", "1": 1, "2": 2 };
const SIZE = { width: 1440, height: 900 };
const CELL = 45;
// Red tells the column, green the row, and blue changes from each cell to the next.
const CELLS = Array.from({ length: 32 * 20 }, (_, i) => {
  const [column, row] = [i % 32, Math.floor(i / 32)];
  const color = `rgb(${20 + 6 * column},${20 + 9 * row},${(column + row) % 2 ? 210 : 40})`;
  return `<rect x="${column * CELL}" y="${row * CELL}" width="${CELL}" height="${CELL}" shape-rendering="crispEdges" fill="${color}"/>`;
}).join("");
const PICTURE = { bytes: new TextEncoder().encode(`<svg xmlns="http://www.w3.org/2000/svg" width="${SIZE.width}" height="${SIZE.height}">${CELLS}</svg>`) };

const App: FC = () => {
  const view = useRef<ZoomViewHandle>(null);
  const [zoom, setZoom] = useState<Zoom>("fit");

  return (
    <Page focusable autoFocus keys={Object.keys(ZOOMS)} onKeyDown={e => view.current?.zoomTo(ZOOMS[e.key]!)}>
      <Above />
      <Beside>
        <Before />
        <Rest>
          <ZoomView ref={view} contentSize={SIZE} zoom={zoom} minZoom={0.1} maxZoom={3} testID="zoom" onSettled={s => setZoom(s.zoom)}>
            <Picture source={PICTURE} label="Cells" testID="cells" />
          </ZoomView>
        </Rest>
      </Beside>
    </Page>
  );
};
render(<App />);
