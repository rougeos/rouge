import { useRef, useState, type FC } from "react";
import { CommandWindow, item, separator, useCommandRegistry, type MenuBarMenu } from "@rouge-kit/commands";
import { barMetrics, Column, Icon, TOOLBAR_INSET, Toolbar, ToolbarTitle, useMetrics, WindowContent, WindowFrame, ZoomView, type ZoomViewHandle } from "@rouge-kit/components";
import { fileLock, imageOff } from "@rouge-kit/icons";
import { t, Tr } from "@rouge-kit/intl";
import { Image, type Zoom } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { ActualSize, PREVIEW_KEYMAP, PREVIEW_KEYS, ZoomIn, ZoomOut, ZoomToFit } from "../commands.ts";
import { PreviewToolbar } from "./previewToolbar.tsx";
import { usePreview } from "./usePreview.ts";

//
// Constants.
//

const MIN_SCALE = 0.1;
const MAX_SCALE = 3;
const STEPS = [MIN_SCALE, 0.25, 0.33, 0.5, 0.67, 0.75, 1, 1.25, 1.5, 2, MAX_SCALE];
const PREVIEW_MENUS: readonly MenuBarMenu[] = [
  { title: t`View`, items: [item(ZoomIn), item(ZoomOut), separator, item(ActualSize), item(ZoomToFit)] },
];

//
// Props.
//

export interface PreviewProps {
  readonly availableSize?: readonly [number, number];
  readonly testID: string;
}

//
// Style.
//

const Layout = tiwi(Column)`
  grow
  min-h-0
`;

const Body = tiwi(Column)`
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

const Viewport = tiwi(ZoomView)`
  w-full
  h-full
`;

const Picture = tiwi(Image)`
  w-full
  h-full
`;

const Notice = tiwi(Column)`
  items-center
  gap-1
  px-6
`;

const SymbolIcon = tiwi(Icon)`
  text-secondary
  mb-3
`;

const Heading = tiwi.text`
  font-semibold
  text-lg
  text-primary
  text-center
`;

const Message = tiwi.text`
  text-center
  text-sm
  text-secondary
`;

//
// Component.
//

export const Preview: FC<PreviewProps> = props => {
  const { availableSize, testID } = props;
  const result = usePreview();
  const { document } = result;
  const error = !result.document ? result.error : undefined;
  const isLocked = error === "locked";
  const registry = useCommandRegistry(PREVIEW_KEYMAP, PREVIEW_MENUS);
  const [page, setPage] = useState(1);
  const [failedPage, setFailedPage] = useState<number>();
  const viewport = useRef<ZoomViewHandle>(null);
  const current = document?.pages[page - 1];
  const count = document?.pages.length ?? 0;
  const name = result.document ? result.document.name : result.name;
  const title = name ?? t`Preview`;
  const isPDF = document?.kind === "pdf";
  const pageWidth = current?.width ?? 0;
  const pageHeight = current?.height ?? 0;

  // In the canvas the frame draws its own chrome. A real window's size is
  // supplied by the host. Match Preview's minimum and default in package.json.
  const bar = barMetrics(useMetrics("large").height);
  const [maxWidth, maxHeight] = availableSize ?? [920, 620];
  const width = Math.min(maxWidth, current && !isPDF ? Math.max(500, pageWidth + 2 * TOOLBAR_INSET) : 920);
  const height = Math.min(maxHeight, current && !isPDF ? Math.max(320, pageHeight + bar.height + TOOLBAR_INSET) : 620);
  const atSize = current && !isPDF && pageWidth <= width - 2 * TOOLBAR_INSET
    && pageHeight <= height - bar.height - TOOLBAR_INSET;
  const [zoom, setZoom] = useState<Zoom>(atSize ? 1 : "fit");
  const [effective, setEffective] = useState<number>();
  const scale = zoom === "fit" ? undefined : zoom;
  const canZoom = current !== undefined && failedPage !== page;
  const percentage = Math.round((scale ?? 1) * 100);
  const info = !current ? undefined : isPDF ? t`Page ${page} of ${count}` : t`${current.width} × ${current.height} pixels`;
  const pictureID = `${testID}-page-${page}`;
  const label = isPDF ? t.string`${title}, page ${page} of ${count}` : String(title);

  const zoomTo = (next: number | undefined) => {
    const handle = viewport.current;
    if (!handle || !canZoom) return;
    handle.zoomTo(next ?? "fit");
    setEffective(handle.target().scale);
  };

  // The handle resolves Fit and includes the target of a pending command.
  const stepZoom = (step: -1 | 1) => {
    const view = viewport.current;
    if (!view || !canZoom) return;
    // Compare at the precision Kit returns for fractional steps.
    const from = Math.fround(view.target().scale);
    const next = step < 0 ? STEPS.findLast(value => Math.fround(value) < from) : STEPS.find(value => Math.fround(value) > from);
    if (next !== undefined) zoomTo(next);
  };

  return (
    <CommandWindow registry={registry} isActive={false}>
      <Layout keys={PREVIEW_KEYS} onKeyDown={event => registry.key(event)}>
        <WindowFrame
          title={title}
          layout="unified"
          width={width}
          height={height}
          testID={testID}
          toolbar={info ? (
            <PreviewToolbar
              title={title}
              subtitle={canZoom && scale ? t`${info} · ${percentage}%` : info}
              page={page}
              count={count}
              scale={scale}
              canZoomOut={canZoom && (effective === undefined || Math.fround(effective) > Math.fround(MIN_SCALE))}
              canZoomIn={canZoom && (effective === undefined || Math.fround(effective) < MAX_SCALE)}
              testID={`${testID}-toolbar`}
              onPage={number => {
                setPage(number);
                setZoom(viewport.current?.target().zoom ?? zoom);
                setEffective(undefined);
              }}
              onZoom={stepZoom}
              onScale={zoomTo}
            />
          ) : name ? (
            <Toolbar label={title}>
              <ToolbarTitle title={title} />
            </Toolbar>
          ) : undefined}
        >
          <Body role="none">
            <WindowContent isAlone testID={`${testID}-content`}>
              <Mat focusable autoFocus role="main" aria-label={title} testID={`${testID}-view`}>
                {error ? (
                  <Notice role="alert">
                    <SymbolIcon icon={isLocked ? fileLock : imageOff} size={44} stroke={1.4} />
                    <Heading>{isLocked ? <Tr>This PDF is locked</Tr> : <Tr>Can’t open this image</Tr>}</Heading>
                    <Message>{isLocked
                      ? <Tr>Open it in a PDF reader that accepts a password.</Tr>
                      : <Tr>The file is damaged or incomplete. Try another copy.</Tr>}</Message>
                  </Notice>
                ) : !current ? (
                  <Message>{name ? <Tr>Opening…</Tr> : <Tr>No Document Open</Tr>}</Message>
                ) : failedPage === page ? (
                  <Message role="alert"><Tr>This file couldn’t be displayed.</Tr></Message>
                ) : (
                  <Viewport
                    key={page}
                    ref={viewport}
                    contentSize={{ width: pageWidth, height: pageHeight }}
                    zoom={zoom}
                    minZoom={MIN_SCALE}
                    maxZoom={MAX_SCALE}
                    insets={isPDF ? 20 : 0}
                    startsAt={isPDF ? "top" : "center"}
                    testID={`${testID}-scroll`}
                    onSettled={state => {
                      setZoom(state.zoom);
                      setEffective(state.scale);
                    }}
                  >
                    <Picture source={current}
                      label={label} testID={pictureID} onError={() => setFailedPage(page)} />
                  </Viewport>
                )}
              </Mat>
            </WindowContent>
          </Body>
        </WindowFrame>
      </Layout>
    </CommandWindow>
  );
};
