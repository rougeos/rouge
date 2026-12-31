// Pages of mixed shapes with their thumbnails, as a reader of a document is made from the library's
// parts (T2816): the column in a `ZoomView` at the fit of its width, `PageThumbnails` in a sidebar,
// and Page Up and Page Down. test/app/pages.tsx shows it in a window for test/pages.py.
import { useMemo, useRef, useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { t } from "@rouge-kit/intl";
import { Image, type ImageSource } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button } from "./button.tsx";
import { Column } from "./column.tsx";
import { pageLayout, type PageShape } from "./pageLayout.ts";
import { PageThumbnails } from "./pageThumbnails.tsx";
import { Row } from "./row.tsx";
import { Text } from "./text.tsx";
import { ZoomView, type ZoomViewHandle, type ZoomViewState } from "./zoomView.tsx";

//
// Constants.
//

/** The pages' width and the room between them, in the column's points. */
const WIDTH = 600;
const GAP = 8;

/** The first one wide, the second tall. */
const SHAPES: readonly PageShape[] = [[800, 600], [600, 900], [600, 600], [600, 800], [900, 600], [600, 900], [600, 800], [800, 600]]
  .map(([width, height]) => ({ width: width!, height: height! }));

const INKS = ["#257d80", "#3360ae", "#b55537", "#6e57ac"];

//
// Functions.
//

/** A page with its number as that many bars, as a file's bytes. */
const drawn = ({ width, height }: PageShape, page: number): ImageSource => {
  const ink = INKS[(page - 1) % INKS.length];
  const bars = Array.from({ length: page }, (_, i) => `<rect x="${60 + i * 34}" y="110" width="20" height="60" fill="${ink}"/>`);
  const lines = Array.from({ length: Math.floor((height - 300) / 44) }, (_, i) => `<rect x="60" y="${230 + i * 44}" width="${(width - 120) * (0.6 + ((i + page) % 4) / 10)}" height="14" fill="#aab6bf"/>`);
  return { bytes: new TextEncoder().encode(`<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}"><rect width="${width}" height="${height}" fill="#ffffff"/><rect x="60" y="60" width="${width - 120}" height="14" fill="${ink}"/>${bars.join("")}${lines.join("")}</svg>`) };
};

//
// Props.
//

export interface PagesSampleProps {
  /** Says the zoom and how far it is scrolled too, for test/pages.py. The view tells its first zoom only once it
   *  is drawn, so the first picture has another number than the second (T2855). */
  readonly isPlaceTold?: boolean;
}

//
// Style.
//

const Layout = tiwi(Column)`
  w-140
  h-140
  bg-surface-3
`;

const Bar = tiwi(Row)`
  shrink-0
  items-center
  gap-controls
  p-panel
  bg-surface-1
`;

const Body = tiwi(Row)`
  flex-1
  min-h-0
  items-stretch
`;

const Stage = tiwi(Column)`
  flex-1
  min-w-0
`;

const All = tiwi(Column)`
  w-full
  h-full
`;

// Where it is comes with `style`.
const Sheet = tiwi(Image)`
  w-full
  shrink-0
`;

//
// Component.
//

export const PagesSample: FC<PagesSampleProps> = props => {
  const { isPlaceTold = false } = props;
  const view = useRef<ZoomViewHandle<"fit-width">>(null);
  const [shown, setShown] = useState<ZoomViewState<"fit-width">>();
  const [isSidebarShown, setIsSidebarShown] = useState(false);
  const [page, setPage] = useState(1);
  // Where the view is, or is on its way to: what a Page key counts from while one is under way.
  const top = useRef(0);
  const shapes = useMemo(() => new Map(SHAPES.map((shape, i) => [i + 1, shape])), []);
  const pictures = useMemo(() => new Map(SHAPES.map((shape, i) => [i + 1, drawn(shape, i + 1)])), []);
  const layout = useMemo(() => pageLayout({ count: SHAPES.length, shapes, width: WIDTH, gap: GAP }), [shapes]);
  const turnTo = (next: number) => {
    top.current = layout.tops[Math.min(SHAPES.length, Math.max(1, next)) - 1]!;
    view.current?.moveTo({ y: top.current });
  };
  const zoom = (by: number) => view.current?.zoomTo(view.current.target().scale * by);
  // Named for the translator, as a message asks.
  const count = SHAPES.length;
  const percent = Math.round((shown?.scale ?? 1) * 100);
  const offset = Math.round(shown?.visible.y ?? 0);

  return (
    <Layout keys={["PageUp", "PageDown"]} onKeyDown={e => turnTo(e.key === "PageUp" ? layout.pageAt(top.current - 1) : layout.pageAt(top.current + 1) + 1)}>
      <Bar>
        <Button testID="pages-sidebar" onPress={() => setIsSidebarShown(was => !was)}>{t`Thumbnails`}</Button>
        <Button testID="pages-out" onPress={() => zoom(0.8)}>{t`Zoom Out`}</Button>
        <Button testID="pages-in" onPress={() => zoom(1.25)}>{t`Zoom In`}</Button>
        <Text testID="pages-told">{isPlaceTold ? t`Page ${page} of ${count}, ${percent}%, ${offset}` : t`Page ${page} of ${count}`}</Text>
      </Bar>
      <Body>
        {isSidebarShown ? <PageThumbnails count={SHAPES.length} shapes={shapes} thumbnails={pictures} page={page} label={t`Thumbnails`} isFocusable className="bg-surface-1" testID="pages" onChoose={turnTo} /> : undefined}
        <Stage testID="pages-stage">
          <ZoomView
            ref={view}
            contentSize={layout.size}
            parts={layout.tops}
            zoom={shown?.zoom ?? "fit-width"}
            minZoom={0.25}
            maxZoom={4}
            testID="pages-view"
            onSettled={state => {
              top.current = state.visible.y;
              setShown(state);
            }}
            onMoved={visible => setPage(layout.inView(visible.y, visible.height).page)}
          >
            <All>
              {SHAPES.map((_, i) => {
                const number = i + 1;
                return <Sheet key={number} source={pictures.get(number)!} label={t.string`Page ${number}`} style={{ h: layout.heights[i]!, mb: GAP }} testID={`pages-page-${number}`} />;
              })}
            </All>
          </ZoomView>
        </Stage>
      </Body>
    </Layout>
  );
};

// (The pages' pictures are decoded beside the drawing, so they may come a frame after the rest.)
export const ThumbnailsAndScrolling = entry("Pages: thumbnails and scrolling", () => <PagesSample />, { group: "Components/Pages", size: "content", moving: ["pages-view"] });
