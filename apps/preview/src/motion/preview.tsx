import { useRef, useState, type FC } from "react";
import { CommandWindow, useCommandRegistry } from "@rouge-kit/commands";
import { barMetrics, Column, Icon, TOOLBAR_INSET, Toolbar, ToolbarTitle, useMetrics, WindowContent, WindowFrame, ZoomView, type ZoomViewHandle } from "@rouge-kit/components";
import { fileLock, imageOff } from "@rouge-kit/icons";
import { t, Tr } from "@rouge-kit/intl";
import { Image, type Zoom } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { PREVIEW_KEYMAP, PREVIEW_KEYS, PREVIEW_MENUS } from "../commands.ts";
import { pdfContentSize } from "../pdfContentSize.ts";
import { PdfReader } from "../pdfReader.tsx";
import { PreviewToolbar } from "../previewToolbar.tsx";
import { MAX_SCALE, MIN_SCALE, stepZoom } from "../zoom.ts";
import { usePreview } from "./usePreview.ts";

//
// Props.
//

export interface PreviewProps {
  readonly availableSize?: readonly [number, number];
  readonly showsThumbnails?: boolean;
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
  const { availableSize, showsThumbnails, testID } = props;
  const result = usePreview();
  const { document } = result;
  const error = !result.document ? result.error : undefined;
  const isLocked = error === "locked";
  const registry = useCommandRegistry(PREVIEW_KEYMAP, PREVIEW_MENUS);
  const [hasFailed, setFailed] = useState(false);
  const viewport = useRef<ZoomViewHandle>(null);
  const current = document?.kind === "image" ? document.picture : undefined;
  const name = result.document ? result.document.name : result.name;
  const title = name ?? t`Preview`;
  const pageWidth = current?.width ?? 0;
  const pageHeight = current?.height ?? 0;

  // Only the first page sizes the frame. The canvas supplies its own chrome
  // and available room in place of the window host.
  const bar = barMetrics(useMetrics("large").height);
  const [maxWidth, maxHeight] = availableSize ?? [920, 620];
  const opening = document?.kind === "pdf" ? pdfContentSize(document.opening.original, {
    width: maxWidth - 2 * TOOLBAR_INSET,
    height: maxHeight - bar.height - TOOLBAR_INSET,
  }) : current;
  const width = Math.min(maxWidth, opening ? Math.max(500, opening.width + 2 * TOOLBAR_INSET) : 920);
  const height = Math.min(maxHeight, opening ? Math.max(320, opening.height + bar.height + TOOLBAR_INSET) : 620);
  const atSize = current && pageWidth <= width - 2 * TOOLBAR_INSET
    && pageHeight <= height - bar.height - TOOLBAR_INSET;
  const [zoom, setZoom] = useState<Zoom>(atSize ? 1 : "fit");
  const [effective, setEffective] = useState<number>();
  const scale = zoom === "fit" ? undefined : zoom;
  const canZoom = current !== undefined && !hasFailed;
  const percentage = Math.round((scale ?? 1) * 100);
  const info = !current ? undefined : t`${current.width} × ${current.height} pixels`;

  const zoomTo = (next: number | undefined) => {
    const handle = viewport.current;
    if (!handle || !canZoom) return;
    handle.zoomTo(next ?? "fit");
    setEffective(handle.target().scale);
  };

  if (document?.kind === "pdf") {
    return (
      <CommandWindow registry={registry} isActive={false}>
        <Layout keys={PREVIEW_KEYS} onKeyDown={event => registry.key(event)}>
          <PdfReader
            opening={document.opening}
            title={title}
            isAppWindow={false}
            width={width}
            height={height}
            showsThumbnails={showsThumbnails}
            testID={testID}
          />
        </Layout>
      </CommandWindow>
    );
  }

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
              page={1}
              count={1}
              scale={scale}
              canZoomOut={canZoom && (effective === undefined || Math.fround(effective) > Math.fround(MIN_SCALE))}
              canZoomIn={canZoom && (effective === undefined || Math.fround(effective) < MAX_SCALE)}
              testID={`${testID}-toolbar`}
              hasMenus
              onZoom={step => stepZoom(viewport.current, step, zoomTo)}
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
                ) : hasFailed ? (
                  <Message role="alert"><Tr>This file couldn’t be displayed.</Tr></Message>
                ) : (
                  <Viewport
                    ref={viewport}
                    contentSize={{ width: pageWidth, height: pageHeight }}
                    zoom={zoom}
                    minZoom={MIN_SCALE}
                    maxZoom={MAX_SCALE}
                    startsAt="center"
                    testID={`${testID}-scroll`}
                    onSettled={state => {
                      setZoom(state.zoom);
                      setEffective(state.scale);
                    }}
                  >
                    <Picture source={current}
                      label={String(title)} testID={`${testID}-page-1`} onError={() => setFailed(true)} />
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
