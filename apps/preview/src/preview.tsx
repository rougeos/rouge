import { useLayoutEffect, useMemo, useRef, useState, type FC } from "react";
import { CommandWindow, useCommandRegistry } from "@rouge-kit/commands";
import { barMetrics, Column, Icon, TOOLBAR_INSET, Toolbar, ToolbarTitle, useMetrics, WindowContent, WindowFrame } from "@rouge-kit/components";
import { fileLock, imageOff } from "@rouge-kit/icons";
import { t, Tr } from "@rouge-kit/intl";
import { Image, native, notifyOnNextCommit, useDisplayScale, useViewSize, Window, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { PREVIEW_KEYMAP, PREVIEW_KEYS } from "./commands.ts";
import { PreviewToolbar } from "./previewToolbar.tsx";
import { documentSource } from "./documentSource.ts";
import { useDocument } from "./useDocument.ts";

//
// Constants.
//

// Only a PDF page has a mat. The two p-5 edges stay in place while zooming.
const PAGE_GUTTERS = 40;
const MIN_SCALE = 0.1;
const MAX_SCALE = 3;
const STEPS = [MIN_SCALE, 0.25, 0.33, 0.5, 0.67, 0.75, 1, 1.25, 1.5, 2, MAX_SCALE];

//
// Props.
//

// Mount one viewer per document, including a fresh open of the same path.
export interface PreviewProps {
  readonly path: string | Uint8Array;
  /** The drawn content area, or the first decode target until the window has a layout. */
  readonly contentSize: { readonly width: number; readonly height: number };
  readonly displayScale?: number;
  readonly testID: string;
  readonly onClose?: () => void;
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

const Fitted = tiwi(Column)`
  w-full
  h-full
  ${{
    paper: "p-5",
  }}
`;

const Viewport = tiwi.scroll`
  w-full
  h-full
  scroll-bar-inset-[4.5px]
`;

const Sheet = tiwi(Column)`
  min-w-full
  min-h-full
  items-center
  justify-center
  shrink-0
  ${{
    paper: "p-5",
  }}
`;

const Picture = tiwi(Image)`
  shrink-0

  ${{
    fit: `
      w-full
      h-full
    `,
  }}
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
  const { path, contentSize: initialBox, displayScale: drawnScale, testID, onClose } = props;
  const isAppWindow = onClose !== undefined;
  const mat = useRef<HostNode>(null);
  const measured = useViewSize(mat, { when: "settled" });
  const density = useDisplayScale();
  const [firstScale] = useState(density);
  const contentSize = isAppWindow && measured ? measured : initialBox;
  const displayScale = isAppWindow ? density : drawnScale ?? 1;
  const open = useMemo(() => documentSource(path), [path]);
  const [view, setView] = useState<{
    open: typeof open;
    page: number;
    attempt: number;
    zoom?: { scale: number | undefined; size?: { width: number; height: number } };
  }>();
  const active = view?.open === open ? view : undefined;
  const page = active?.page ?? 1;
  const attempt = active?.attempt ?? 0;
  const zoom = active?.zoom;
  const size = zoom?.size ?? initialBox;
  const resolution = isAppWindow && !zoom?.size ? firstScale : displayScale;
  const pixels = { width: size.width * resolution, height: size.height * resolution };
  const fit = measured && !zoom?.size ? { width: measured.width * density, height: measured.height * density } : undefined;
  const result = useDocument(open, page, pixels, undefined, attempt, isAppWindow ? { fit } : undefined);
  const isWaitingForSize = isAppWindow && !result.contentSize && result.kind === "loading";
  const current = result.kind === "picture" ? result : undefined;
  const isLocked = result.kind === "locked";
  const registry = useCommandRegistry(PREVIEW_KEYMAP);
  const scroll = useRef<HostNode>(null);
  const offset = useRef({ x: 0, y: 0 });
  const anchor = useRef<{ x: number; y: number } | undefined>(undefined);
  useLayoutEffect(() => {
    anchor.current = undefined;
    offset.current = { x: 0, y: 0 };
  }, [open]);
  const count = current?.pages ?? result.recovery?.pages ?? 0;
  const title = open.displayName ?? t`Preview`;
  const isPDF = current ? current.format === "pdf" : result.recovery?.isPDF === true;
  const pageWidth = current?.original.width ?? 0;
  const pageHeight = current?.original.height ?? 0;
  const gutters = isPDF ? PAGE_GUTTERS : 0;

  // These dimensions only size a drawn frame. The host sizes real windows.
  const bar = barMetrics(useMetrics("large").height);
  const width = contentSize.width + 2 * TOOLBAR_INSET;
  const height = contentSize.height + bar.height + TOOLBAR_INSET;
  const atSize = !isPDF && pageWidth <= contentSize.width && pageHeight <= contentSize.height;
  const scale = zoom ? zoom.scale : atSize ? 1 : undefined;
  const percentage = Math.round((scale ?? 1) * 100);
  const info = isPDF ? t`Page ${page} of ${count}` : current ? t`${pageWidth} × ${pageHeight} pixels` : undefined;
  const pictureID = `${testID}-page-${page}`;
  const label = isPDF ? t.string`${title}, page ${page} of ${count}` : String(title);

  // Keep the point the reader has panned to under the center of the window.
  // A new page starts at the top and stays there until the reader scrolls down.
  const zoomTo = (next: number | undefined) => {
    if (!current) {
      // Fit can request the same box that failed. Only an explicit command
      // starts one more read, still pinned to this document.
      if (result.recovery && next === undefined) {
        anchor.current = undefined;
        setView({ open, page, attempt: attempt + 1, zoom: { scale: undefined } });
      }
      return;
    }
    const bounds = mat.current && native.rect(mat.current);
    const center = (distance: number, viewport: number, length: number) =>
      length <= viewport ? 0.5 : (distance + viewport / 2) / length;
    anchor.current = bounds && scale && next ? {
      x: center(offset.current.x, bounds[2] - gutters, pageWidth * scale),
      y: isPDF && offset.current.y <= 0 ? 0 : center(offset.current.y, bounds[3] - gutters, pageHeight * scale),
    } : undefined;
    // Raster images already decoded at their own size need no new read.
    // For a PDF or a vector image, decode again at the requested density.
    const isFullImage = !isPDF && current.format !== "svg"
      && current.image.width >= pageWidth && current.image.height >= pageHeight;
    const size = isFullImage ? zoom?.size : next ? { width: pageWidth * next, height: pageHeight * next } : undefined;
    setView({ open, page, attempt, zoom: { scale: next, size } });
  };

  // Scroll only after the new sheet has been laid out. An earlier request is clamped
  // to the old sheet's bounds.
  useLayoutEffect(() => {
    const node = scroll.current;
    if (!node || !current || !scale) {
      return;
    }
    let isCurrent = true;
    void notifyOnNextCommit().then(() => {
      const bounds = mat.current && native.rect(mat.current);
      if (isCurrent && bounds) {
        const point = anchor.current ?? { x: 0.5, y: isPDF ? 0 : 0.5 };
        const x = Math.max(0, pageWidth * scale * point.x - (bounds[2] - gutters) / 2);
        const y = Math.max(0, pageHeight * scale * point.y - (bounds[3] - gutters) / 2);
        native.scrollTo(node, x, y);
      }
    });
    return () => { isCurrent = false; };
  }, [current, scale, isPDF, gutters, pageWidth, pageHeight]);

  const stepZoom = (step: -1 | 1) => {
    if (!current) {
      return;
    }
    const from = scale ?? Math.min((contentSize.width - gutters) / pageWidth, (contentSize.height - gutters) / pageHeight);
    zoomTo(step < 0 ? STEPS.findLast(value => value < from) ?? MIN_SCALE : STEPS.find(value => value > from) ?? MAX_SCALE);
  };

  const viewer = (
    <CommandWindow registry={registry} isActive={isAppWindow === true}>
      <Layout keys={PREVIEW_KEYS} onKeyDown={event => registry.key(event)}>
        <WindowFrame
          title={title}
          isAppWindow={isAppWindow}
          layout="unified"
          width={width}
          height={height}
          testID={testID}
          toolbar={current || result.recovery ? (
            <PreviewToolbar
              title={title}
              subtitle={current && scale && info ? t`${info} · ${percentage}%` : info}
              page={page}
              count={count}
              scale={scale}
              canZoomOut={!!current && scale !== MIN_SCALE}
              canZoomIn={!!current && scale !== MAX_SCALE}
              testID={`${testID}-toolbar`}
              onPage={number => {
                anchor.current = undefined;
                setView({ open, page: number, attempt, zoom });
              }}
              onZoom={stepZoom}
              onScale={zoomTo}
            />
          ) : (
            <Toolbar label={title}>
              <ToolbarTitle title={title} />
            </Toolbar>
          )}
        >
          <Body role="none">
            <WindowContent isAlone testID={`${testID}-content`}>
              <Mat key={isWaitingForSize ? "opening" : "document"} ref={isWaitingForSize ? undefined : mat} measure focusable autoFocus
                role="main" aria-label={title} testID={isWaitingForSize ? undefined : `${testID}-view`}>
                {!current && result.kind !== "loading" ? (
                  <Notice role="alert">
                    <SymbolIcon icon={isLocked ? fileLock : imageOff} size={44} stroke={1.4} />
                    <Heading>{isLocked ? <Tr>This PDF is locked</Tr> : <Tr>Can’t open this document</Tr>}</Heading>
                    <Message>{isLocked
                      ? <Tr>Open it in a PDF reader that accepts a password.</Tr>
                      : result.kind === "missing" ? <Tr>The document is no longer available.</Tr>
                      : result.kind === "damaged" ? <Tr>The file is damaged or incomplete. Try another copy.</Tr>
                      : result.kind === "unsupported" ? <Tr>This document format isn’t supported.</Tr>
                      : result.kind === "noRoom" ? <Tr>There isn’t enough memory to display this document.</Tr>
                      : <Tr>This file couldn’t be displayed.</Tr>}</Message>
                  </Notice>
                ) : !current ? (
                  <Message><Tr>Opening…</Tr></Message>
                ) : scale === undefined ? (
                  <Fitted $paper={isPDF}>
                    <Picture key={page} $fit source={{ pixels: current.image }} label={label} testID={pictureID} />
                  </Fitted>
                ) : (
                  <Viewport ref={scroll} horizontal vertical panning="free" testID={`${testID}-scroll`} onScroll={value => { offset.current = value; }}>
                    <Sheet $paper={isPDF}>
                      <Picture key={page} source={{ pixels: current.image }} style={{ w: pageWidth * scale, h: pageHeight * scale }}
                        label={label} testID={pictureID} />
                    </Sheet>
                  </Viewport>
                )}
              </Mat>
            </WindowContent>
          </Body>
        </WindowFrame>
      </Layout>
    </CommandWindow>
  );
  return onClose ? (
    <Window
      title={title}
      isRestorable={false}
      isLoading={result.kind === "loading"}
      initialContentSize={result.contentSize}
      onClose={onClose}
    >
      {viewer}
    </Window>
  ) : viewer;
};
