import { useMemo, useRef, useState, type FC } from "react";
import { Column, pageLayout, PageThumbnails, Row, Toolbar, ToolbarTitle, WindowContent, WindowFrame, ZoomView, type PageRange, type PagesInView, type ZoomViewHandle, type ZoomViewState } from "@rouge-kit/components";
import { t, Tr, type Text } from "@rouge-kit/intl";
import { Image, type ZoomOrWidth } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { PreviewToolbar } from "./previewToolbar.tsx";
import type { OpenPDF } from "./useDocument.ts";
import { usePdfPages } from "./usePdfPages.ts";
import { MAX_SCALE, MIN_SCALE, stepZoom } from "./zoom.ts";

//
// Props.
//

interface PdfReaderProps {
  readonly opening: OpenPDF;
  readonly title: Text;
  readonly isAppWindow: boolean;
  readonly width: number;
  readonly height: number;
  readonly showsThumbnails?: boolean;
  readonly testID: string;
}

//
// Style.
//

const Body = tiwi(Row)`
  w-full
  h-full
  min-h-0
`;

const Mat = tiwi(Column)`
  flex-1
  min-h-0
  bg-fill-2
  items-center
  justify-center
  focus-visible:ring-2
  ring-inset
  ring-focus-ring
`;

const Pages = tiwi.view`
  relative
  w-full
  h-full
`;

const Sheet = tiwi(Column)`
  absolute
  w-full
  items-center
  justify-center
`;

const Picture = tiwi(Image)`
  w-full
  h-full
`;

const Message = tiwi.text`
  text-center
  text-sm
  text-secondary
`;

//
// Component.
//

export const PdfReader: FC<PdfReaderProps> = props => {
  const { opening, title, isAppWindow, width, height, showsThumbnails = false, testID } = props;
  const viewport = useRef<ZoomViewHandle<"fit-width">>(null);
  const [visible, setVisible] = useState<PagesInView>({ first: 1, last: 1, page: 1 });
  const [destination, setDestination] = useState<number>();
  const [isSidebarVisible, setSidebarVisible] = useState(showsThumbnails);
  const [range, setRange] = useState<PageRange>();
  const [zoom, setZoom] = useState<ZoomOrWidth>("fit-width");
  const [settled, setSettled] = useState<number>();
  const [target, setTarget] = useState<number>();
  const columnWidth = opening.original.width;
  const openingScale = opening.contentSize ? opening.contentSize.width / columnWidth : 1;
  const { count, shapes, pages, thumbnails, failure } = usePdfPages(opening, visible, isSidebarVisible ? range : undefined, settled ?? openingScale);
  const layout = useMemo(() => pageLayout({ count, shapes, width: columnWidth, gap: 8 }), [count, shapes, columnWidth]);
  const hasSidebar = !failure && count > 1 && isSidebarVisible;
  const page = Math.min(destination ?? visible.page, count);
  const info = t`Page ${page} of ${count}`;
  const scale = typeof zoom === "number" ? zoom : undefined;
  const percentage = Math.round((scale ?? 1) * 100);
  const effective = target ?? settled;

  const zoomTo = (next: number | undefined) => {
    viewport.current?.zoomTo(next ?? "fit-width");
    setTarget(viewport.current?.target().scale);
  };

  // A repeated shortcut starts from the last destination. Scrolling
  // and turning a page both move the same viewport at its current zoom.
  const turnTo = (number: number) => {
    setDestination(number);
    viewport.current?.moveTo({ y: layout.tops[number - 1]! });
  };

  const moved = ({ y, height }: ZoomViewState["visible"]) => {
    const next = layout.inView(y, height);
    if (next.page !== visible.page || next.first !== visible.first || next.last !== visible.last) {
      setVisible(next);
    }
  };

  // Mount only what is in view and the adjacent sheets, without changing
  // the size or position of the whole column as pictures arrive.
  const mounted: number[] = [];
  for (let number = Math.max(1, visible.first - 1); number <= Math.min(count, visible.last + 1); number++) {
    mounted.push(number);
  }

  return (
    <WindowFrame
      title={title}
      isAppWindow={isAppWindow}
      layout="unified"
      width={width}
      height={height}
      testID={testID}
      toolbar={failure ? (
        <Toolbar label={title}>
          <ToolbarTitle title={title} />
        </Toolbar>
      ) : (
        <PreviewToolbar
          title={title}
          subtitle={scale ? t`${info} · ${percentage}%` : info}
          page={page}
          count={count}
          isSidebarVisible={hasSidebar}
          scale={scale}
          canZoomOut={effective === undefined || Math.fround(effective) > Math.fround(MIN_SCALE)}
          canZoomIn={effective === undefined || Math.fround(effective) < MAX_SCALE}
          testID={`${testID}-toolbar`}
          onToggleSidebar={() => setSidebarVisible(value => !value)}
          onPage={turnTo}
          onZoom={step => stepZoom(viewport.current, step, zoomTo)}
          onScale={zoomTo}
        />
      )}
    >
      <Body role="none">
        {hasSidebar && (
          <PageThumbnails
            count={count}
            shapes={shapes}
            thumbnails={thumbnails}
            page={page}
            label={t`Page Thumbnails`}
            isFocusable
            testID={testID}
            onChoose={turnTo}
            onLook={setRange}
          />
        )}
        <WindowContent isAlone={!hasSidebar} testID={`${testID}-content`}>
          <Mat focusable autoFocus role="main" aria-label={title} testID={`${testID}-view`}>
            {failure ? (
              <Message role="alert">{failure === "changed"
                ? <Tr>The document has changed. Open it again.</Tr>
                : failure === "locked" ? <Tr>This PDF is locked</Tr>
                : <Tr>This file couldn’t be displayed.</Tr>}</Message>
            ) : (
              <ZoomView
                ref={viewport}
                contentSize={layout.size}
                parts={layout.tops}
                zoom={zoom}
                minZoom={MIN_SCALE}
                maxZoom={MAX_SCALE}
                startsAt="top"
                testID={`${testID}-scroll`}
                onMoved={moved}
                onSettled={state => {
                  moved(state.visible);
                  setDestination(undefined);
                  setTarget(undefined);
                  setZoom(state.zoom);
                  setSettled(state.scale);
                }}
              >
                <Pages role="group" aria-label={t`Pages`}>
                  {mounted.map(number => {
                    const source = pages.get(number);
                    return (
                      <Sheet key={number} role="none" style={{ abs: [0, layout.tops[number - 1]!], h: layout.heights[number - 1]! }}>
                        {source === "failed" ? (
                          <Message role="alert"><Tr>Page {number} couldn’t be displayed.</Tr></Message>
                        ) : source && (
                          <Picture source={source} fit="contain" label={t.string`${title}, page ${number} of ${count}`} testID={`${testID}-page-${number}`} />
                        )}
                      </Sheet>
                    );
                  })}
                </Pages>
              </ZoomView>
            )}
          </Mat>
        </WindowContent>
      </Body>
    </WindowFrame>
  );
};
