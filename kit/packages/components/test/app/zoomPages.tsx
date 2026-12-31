// The column of pages that test/zoom_pages.py moves about in a zoom view at the fit of its width: a
// wide page, then a tall one, then two more, each of its own color. Keys: 1 to 4 bring a page to the
// top, m the middle of the second one, e the column's end, s opens a sidebar beside the view, g gives the first page another height,
// z zooms to 150%. The first line says what the view told at rest, the second while it moved.
import { useRef, useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row, ZoomView, type ZoomViewHandle, type ZoomViewState } from "../../src/index.ts";

//
// Style.
//

const Page = tiwi(Column)`
  w-full
  h-full
  bg-surface-1
`;

const Told = tiwi.text`
  h-5
  text-xs
  text-primary
`;

const Beside = tiwi(Row)`
  flex-1
  min-h-0
  w-full
`;

const Sidebar = tiwi.view`
  w-30
  shrink-0
`;

const Rest = tiwi(Column)`
  flex-1
  h-full
  min-w-0
`;

const All = tiwi(Column)`
  w-full
  h-full
  gap-2
`;

const Sheet = tiwi.view`
  w-full
  shrink-0

  ${{
    ink: {
      red: "bg-[#c03030]",
      blue: "bg-[#3050c0]",
      green: "bg-[#30a040]",
      yellow: "bg-[#c0a030]",
    },
  }}
`;

//
// Component.
//

const WIDTH = 600;
const GAP = 8;
const INKS = ["red", "blue", "green", "yellow"] as const;
// A wide page, a tall one, a square one and another tall one, at the column's width.
const HEIGHTS = [450, 900, 600, 800];

const whole = (values: readonly number[]) => values.map(v => Math.round(v)).join(" ");

const App: FC = () => {
  const view = useRef<ZoomViewHandle<"fit-width">>(null);
  const [isOpen, setIsOpen] = useState(false);
  const [isGrown, setIsGrown] = useState(false);
  const [shown, setShown] = useState<ZoomViewState<"fit-width">>();
  const [moved, setMoved] = useState("");
  const heights = isGrown ? [750, ...HEIGHTS.slice(1)] : HEIGHTS;
  const tops = heights.reduce((all, height) => [...all, all[all.length - 1]! + height + GAP], [0]);

  return (
    <Page
      focusable
      autoFocus
      keys={["1", "2", "3", "4", "m", "e", "s", "g", "z"]}
      onKeyDown={e => {
        if (e.key === "s") setIsOpen(was => !was);
        else if (e.key === "g") setIsGrown(was => !was);
        else if (e.key === "z") view.current?.zoomTo(1.5);
        else view.current?.moveTo({ y: e.key === "e" ? 100000 : e.key === "m" ? tops[1]! + 300 : tops[Number(e.key) - 1]! });
      }}
    >
      <Told testID="rest">{shown ? `${shown.zoom} ${shown.scale.toFixed(3)} ${whole([shown.visible.x, shown.visible.y, shown.visible.width])}` : ""}</Told>
      <Told testID="moved">{moved}</Told>
      <Beside>
        {isOpen ? <Sidebar /> : undefined}
        <Rest testID="place">
          <ZoomView
            ref={view}
            contentSize={{ width: WIDTH, height: tops[tops.length - 1]! - GAP }}
            parts={tops}
            zoom={shown?.zoom ?? "fit-width"}
            minZoom={0.25}
            maxZoom={3}
            testID="zoom"
            onSettled={setShown}
            onMoved={v => setMoved(was => `${Number(was.split(" ")[0] || 0) + 1} ${whole([v.x, v.y])}`)}
          >
            <All>
              {heights.map((height, i) => <Sheet key={i} $ink={INKS[i]} style={{ h: height }} />)}
            </All>
          </ZoomView>
        </Rest>
      </Beside>
    </Page>
  );
};
render(<App />);
