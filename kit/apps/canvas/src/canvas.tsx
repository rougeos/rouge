// The canvas window: the list of entries on the left (with a filter and the stage settings
// under it), the selected entry on the stage to the right.
import { useCallback, useEffect, useMemo, useRef, useState, type FC } from "react";
import { addKeyListener, native, request, type HostNode, type ZoomEvent } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { CanvasSidebar } from "./canvasSidebar.tsx";
import { CanvasToolbar } from "./canvasToolbar.tsx";
import { useControl } from "./control.ts";
import { filterItems, type EntryFile } from "./entries.ts";
import { ErrorView } from "./errorView.tsx";
import { Frame } from "./frame.tsx";
import { frameSize } from "./frame-size.ts";
import { noteSwitch } from "./recorder.ts";
import { loadSettings, saveSettings, type Settings } from "./state.ts";
import { LineScaleContext } from "@rouge-kit/components";
import { useEntries } from "./use-entries.ts";
import { useStageZoom } from "./use-stage-zoom.ts";

//
// Constants.
//

/** One zoom key press multiplies or divides by this. */
const KEY_STEP = 1.25;
/** The stage's padding around a sized frame (`p-8`). */
const STAGE_PAD = 32;

//
// Props.
//

interface CanvasProps {
  readonly files: EntryFile[];
}

//
// Style.
//

const Shell = tiwi.view`
  flex
  flex-row
  w-full
  h-full
  bg-surface-1
`;

const SidebarLine = tiwi.view`
  w-[0.5px]
  h-full
  bg-line-1
`;

const Main = tiwi.view`
  flex
  flex-col
  grow
  min-w-0
  h-full
`;

const ToolbarLine = tiwi.view`
  h-[0.5px]
  bg-line-1
`;

const StageBox = tiwi.view`
  flex
  flex-col
  grow
  min-h-0
`;

const StageScroll = tiwi.scroll`
  grow
  min-h-0
  bg-surface-3
  scroll-bar-inset-b-[10.5px]
`;

const StageContent = tiwi.view`
  flex

  ${{
    layout: {
      padded: `
        flex-row
        p-8
      `,
      centred: `
        flex-col
        items-center
        min-w-full
      `,
      plain: "flex-row",
    },
  }}
`;

const PlainStage = tiwi.view`
  flex
  flex-col
  grow
  min-h-0
`;

const Empty = tiwi.view`
  flex
  flex-col
  grow
  items-center
  justify-center
  gap-2
`;

const EmptyText = tiwi.text`
  text-sm
  text-secondary
`;

//
// Component.
//

export const Canvas: FC<CanvasProps> = props => {
  const { files } = props;
  const { loaded, version } = useEntries(files);
  // Read when the Canvas mounts: at launch, and again when a hot update remounts it (state.ts).
  const [settings, setSettings] = useState<Settings>(loadSettings);
  // The entry shown, for the switch recorder (recorder.ts): told in the handler that changes it.
  const shownRef = useRef<string | null>(null);
  const set = useCallback((p: Partial<Settings>) => {
    if (p.selected) noteSwitch(shownRef.current, p.selected);
    setSettings((s) => ({ ...s, ...p }));
  }, []);
  useEffect(() => saveSettings(settings), [settings]);
  useEffect(() => { request({ op: "appearance", dark: settings.dark }); }, [settings.dark]);
  // The line scale, like the appearance: the core draws all text under it, and the controls that
  // compute from their line take it from LineScaleContext (T212).
  useEffect(() => { request({ op: "lines", scale: settings.lines }); }, [settings.lines]);

  const items = loaded.items;
  const shown = useMemo(() => filterItems(items, settings.filter, settings.showHidden), [items, settings.filter, settings.showHidden]);
  const current = items.find((i) => i.id === settings.selected) ?? shown[0] ?? items[0];
  shownRef.current = current?.id ?? null;

  // Keyboard: arrows move through the shown entries; D switches light and dark.
  useEffect(() => addKeyListener((k) => {
    if (k.key === "ArrowDown" || k.key === "ArrowUp") {
      if (!shown.length) return;
      const at = Math.max(0, shown.findIndex((i) => i.id === current?.id));
      const next = shown[Math.min(shown.length - 1, Math.max(0, at + (k.key === "ArrowDown" ? 1 : -1)))];
      set({ selected: next.id });
    } else if (k.key.toLowerCase() === "d" && !k.alt) {
      setSettings((s) => ({ ...s, dark: !s.dark }));
    }
  }), [shown, current?.id]);

  const sized = current ? frameSize(current, settings) : null;
  // A free entry fills the stage; zoomed, it gets the stage's size and is magnified like a
  // sized one, so the stage scrolls over it.
  const [freeSize, setFreeSize] = useState<[number, number] | null>(null);
  const freeZoom = !!current && !sized && settings.scale !== 1 && !!freeSize;
  const size = sized ?? (freeZoom ? freeSize : null);
  const fit = !!current && (settings.size === "preferred" ? current.entry.size : settings.size) === "content";
  const pad = sized ? STAGE_PAD : 0;
  const zoom = useStageZoom(settings.scale, set, pad);
  const stageBox = useRef<HostNode>(null);
  const stageCentre = useCallback((): [number, number] => {
    const r = stageBox.current ? native.rect(stageBox.current) : null;
    if (r && !sized) setFreeSize([Math.round(r[2]), Math.round(r[3])]);
    return r ? [r[2] / 2, r[3] / 2] : [400, 300];
  }, [sized]);
  // A free entry shown zoomed (a kept setting) needs the stage's size once it is drawn.
  useEffect(() => {
    if (current && !sized && settings.scale !== 1 && !freeSize) {
      const t = setTimeout(stageCentre, 50);
      return () => clearTimeout(t);
    }
  }, [current?.id, sized, settings.scale, freeSize, stageCentre]);
  // Before a free entry is zoomed the first time, take the stage's size.
  const onZoom = useCallback((e: ZoomEvent) => { stageCentre(); zoom.onZoom(e); }, [stageCentre, zoom.onZoom]);
  const onScale = useCallback((s: number) => { const [x, y] = stageCentre(); zoom.zoomTo(s, x, y); }, [stageCentre, zoom.zoomTo]);
  useEffect(() => addKeyListener((k) => {
    const key = k.key;
    if (k.alt) return;
    if (key === "=" || key === "+") { const [x, y] = stageCentre(); zoom.zoomBy(KEY_STEP, x, y, true); }
    else if (key === "-" || key === "_") { const [x, y] = stageCentre(); zoom.zoomBy(1 / KEY_STEP, x, y, true); }
    else if (key === "0") { const [x, y] = stageCentre(); zoom.zoomTo(1, x, y); }
  }), [stageCentre, zoom.zoomBy, zoom.zoomTo]);
  // The control API (kit-canvas … --live) reads and changes the stage through this.
  useControl({ loaded, version, settings, current, frameSize: size, set, zoomTo: onScale });
  return (
    <LineScaleContext.Provider value={settings.lines}>
    <Shell>
      <CanvasSidebar items={items} shown={shown} loaded={loaded} isLoading={version === 0} settings={settings} set={set} />
      <SidebarLine />
      <Main>
        <CanvasToolbar current={current} version={version} sized={sized} settings={settings} set={set} onScale={onScale} />
        <ToolbarLine />
        {current ? (
          // The stage clips: whatever an entry draws (a transform, a box wider than the window)
          // stays inside it, off the sidebar and the toolbar.
          <StageBox ref={stageBox} measure style={{ clip: true }} onZoom={onZoom}>
            {size || fit ? (
              // One scroll both ways, panned freely: a trackpad moves the frame in any direction,
              // as a design tool's canvas does. Its vertical bar ends clear of the window's rounded
              // bottom corner (16 points: kit/docs/scrolling.md). An entry sized to its content
              // is in it too, kept centred across the stage while it is narrower: one larger
              // than the stage (a code example page) would otherwise be cut by it (T159).
              <StageScroll ref={zoom.stage} testID="canvas-stage" horizontal vertical panning="free" onScroll={zoom.onScroll}>
                <StageContent $layout={sized ? "padded" : fit && !freeZoom ? "centred" : "plain"}>
                  <Frame item={current} settings={settings} version={version} size={freeZoom ? freeSize : null} />
                </StageContent>
              </StageScroll>
            ) : (
              <PlainStage testID="canvas-stage">
                <Frame item={current} settings={settings} version={version} />
              </PlainStage>
            )}
          </StageBox>
        ) : (
          <Empty>
            {loaded.errors.length ? <ErrorView error={loaded.errors[0]} title={`${loaded.errors[0].rel} failed to load`} /> : null}
            {/* Until the first entry list has arrived, nothing is known: no empty-state message. */}
            <EmptyText>{version === 0 ? "Loading entries…" : loaded.errors.length ? "" : "No entries found. Add a file named *.canvas.tsx."}</EmptyText>
          </Empty>
        )}
      </Main>
    </Shell>
    </LineScaleContext.Provider>
  );
};
