import { useMemo, useRef, useState, type FC } from "react";
import { CommandWindow, useCommandRegistry } from "@rouge-kit/commands";
import { barMetrics, Column, Icon, TOOLBAR_INSET, Toolbar, ToolbarTitle, useMetrics, WindowContent, WindowFrame, ZoomView, type ZoomViewHandle } from "@rouge-kit/components";
import { fileLock, imageOff } from "@rouge-kit/icons";
import { t, Tr } from "@rouge-kit/intl";
import { Image, useDisplayScale, useViewSize, Window, type HostNode, type Zoom } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { PREVIEW_KEYMAP, PREVIEW_KEYS, PREVIEW_MENUS } from "./commands.ts";
import { PreviewToolbar } from "./previewToolbar.tsx";
import { documentSource } from "./documentSource.ts";
import { useDocument } from "./useDocument.ts";

//
// Constants.
//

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
  const { path, contentSize: initialBox, displayScale: drawnScale, testID, onClose } = props;
  const isAppWindow = onClose !== undefined;
  const mat = useRef<HostNode>(null);
  const measured = useViewSize(mat, { when: "settled" });
  const density = useDisplayScale();
  const [firstScale] = useState(density);
  const contentSize = isAppWindow && measured ? measured : initialBox;
  const displayScale = isAppWindow ? density : drawnScale ?? 1;
  const open = useMemo(() => documentSource(path), [path]);
  const viewport = useRef<ZoomViewHandle>(null);
  const [view, setView] = useState<{
    open: typeof open;
    page: number;
    attempt: number;
    zoom: Zoom;
    settled?: number;
    commandScale?: number;
  }>();
  const active = view?.open === open ? view : undefined;
  const page = active?.page ?? 1;
  const attempt = active?.attempt ?? 0;
  const resolution = isAppWindow ? firstScale : displayScale;
  const pixels = { width: initialBox.width * resolution, height: initialBox.height * resolution };
  // The measured opening box can arrive before the first picture. Once
  // mounted, ZoomView supplies the actual scale, including Fit on resize.
  const detail = active?.settled === undefined ? undefined : active.settled * displayScale;
  const fit = measured && detail === undefined ? { width: measured.width * density, height: measured.height * density } : undefined;
  const result = useDocument(open, page, pixels, undefined, attempt, isAppWindow ? { fit } : undefined, detail);
  const isWaitingForSize = isAppWindow && !result.contentSize && result.kind === "loading";
  const current = result.kind === "picture" ? result : undefined;
  const isLocked = result.kind === "locked";
  const registry = useCommandRegistry(PREVIEW_KEYMAP, PREVIEW_MENUS);
  const count = current?.pages ?? result.recovery?.pages ?? 0;
  const title = open.displayName ?? t`Preview`;
  const isPDF = current ? current.format === "pdf" : result.recovery?.isPDF === true;
  const pageWidth = current?.original.width ?? 0;
  const pageHeight = current?.original.height ?? 0;

  // These dimensions only size a drawn frame. The host sizes real windows.
  const bar = barMetrics(useMetrics("large").height);
  const width = contentSize.width + 2 * TOOLBAR_INSET;
  const height = contentSize.height + bar.height + TOOLBAR_INSET;
  const atSize = !isPDF && pageWidth <= contentSize.width && pageHeight <= contentSize.height;
  const zoom = active?.zoom ?? (atSize ? 1 : "fit");
  const scale = zoom === "fit" ? undefined : zoom;
  const commandScale = active?.commandScale ?? active?.settled ?? scale;
  const percentage = Math.round((scale ?? 1) * 100);
  const info = isPDF ? t`Page ${page} of ${count}` : current ? t`${pageWidth} × ${pageHeight} pixels` : undefined;
  const pictureID = `${testID}-page-${page}`;
  const label = isPDF ? t.string`${title}, page ${page} of ${count}` : String(title);

  const zoomTo = (next: number | undefined) => {
    if (!current) {
      // Only an explicit Fit may retry the same box after a failure.
      if (result.recovery && next === undefined) {
        setView({ open, page, attempt: attempt + 1, zoom: "fit" });
      }
      return;
    }
    const handle = viewport.current;
    if (!handle) {
      return;
    }
    handle.zoomTo(next ?? "fit");
    // Leave a limit immediately so the opposite key can interrupt this
    // command. Keep the last settled density until Kit finishes moving.
    setView({ open, page, attempt, zoom, settled: active?.settled, commandScale: handle.target().scale });
  };

  const stepZoom = (step: -1 | 1) => {
    const handle = viewport.current;
    if (!handle) {
      return;
    }
    // Compare at the precision Kit returns for fractional steps.
    const from = Math.fround(handle.target().scale);
    const next = step < 0 ? STEPS.findLast(value => Math.fround(value) < from) : STEPS.find(value => Math.fround(value) > from);
    if (next !== undefined) {
      zoomTo(next);
    }
  };

  // Preview is mounted per open. A different source also goes through
  // loading, so only a refinement keeps this page's ZoomView mounted.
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
              canZoomOut={!!current && (commandScale === undefined || Math.fround(commandScale) > Math.fround(MIN_SCALE))}
              canZoomIn={!!current && (commandScale === undefined || Math.fround(commandScale) < MAX_SCALE)}
              testID={`${testID}-toolbar`}
              onPage={number => setView({ open, page: number, attempt, zoom: viewport.current?.target().zoom ?? zoom })}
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
                ) : (
                  <Viewport
                    key={`${page}-${attempt}`}
                    ref={viewport}
                    contentSize={{ width: pageWidth, height: pageHeight }}
                    zoom={zoom}
                    minZoom={MIN_SCALE}
                    maxZoom={MAX_SCALE}
                    insets={isPDF ? 20 : 0}
                    startsAt={isPDF ? "top" : "center"}
                    testID={`${testID}-scroll`}
                    onSettled={state => {
                      setView(previous => {
                        if (previous?.open === open && (previous.page !== page || previous.attempt !== attempt)) {
                          return previous;
                        }
                        if (previous?.open === open && previous.commandScale === undefined
                          && previous.zoom === state.zoom && previous.settled === state.scale) {
                          return previous;
                        }
                        return { open, page, attempt, zoom: state.zoom, settled: state.scale };
                      });
                    }}
                  >
                    <Picture source={{ pixels: current.image }} label={label} testID={pictureID} />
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
