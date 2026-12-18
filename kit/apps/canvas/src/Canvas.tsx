// The canvas window: the list of entries on the left (with a filter and the stage settings
// under it), the selected entry on the stage to the right.
import { memo, useCallback, useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { addKeyListener, instantly, native, request, type HostNode, type ZoomEvent } from "@rouge-kit/react";
import { filterItems, listedItems, loadEntries, type EntryFile, type Loaded, type Item } from "./entries.ts";
import { loadSettings, saveSettings, type Settings, type SizeChoice, type BackgroundChoice } from "./state.ts";
import { ErrorView, Frame, frameSize } from "./Stage.tsx";
import { useControl } from "./control.ts";
import { noteSwitch } from "./recorder.ts";
import { TextInput, Select, SegmentedControl, IconButton, Tooltip, Checkbox } from "@rouge-kit/components";
import { search, sun, moon, zoomIn, zoomOut } from "@rouge-kit/icons";

// ------------------------------------------------------------------ stage settings

const SIZES: { value: SizeChoice; label: string }[] = [
  { value: "preferred", label: "Entry's Size" }, { value: "free", label: "Free" }, { value: "content", label: "Content" },
  { value: "popup", label: "Popup" }, { value: "phone", label: "Phone" }, { value: "800x600", label: "800×600" },
  { value: "1280x800", label: "1280×800" }, { value: "1920x1080", label: "1920×1080" },
];
const BACKGROUNDS: { value: BackgroundChoice; label: string }[] = [
  { value: "preferred", label: "Entry's Background" }, { value: "window", label: "Window" }, { value: "sunken", label: "Sunken" },
  { value: "checker", label: "Checker" }, { value: "image", label: "Image" },
];
const SCALES = [0.5, 1, 1.5, 2, 4];

// ------------------------------------------------------------------ zoom

const MIN_ZOOM = 0.25;
const MAX_ZOOM = 8;
/** One zoom key press multiplies or divides by this. */
const KEY_STEP = 1.25;
/** The stage's padding around a sized frame (`p-8`). */
const STAGE_PAD = 32;
const clampZoom = (s: number) => Math.min(MAX_ZOOM, Math.max(MIN_ZOOM, s));
const percent = (s: number) => `${Math.round(s * 100)}%`;

/**
 * The stage's zoom: pinches and Control with the wheel (`onZoom` on the stage), the zoom keys
 * and the Scale control. A zoom keeps the point under the pointer (or the stage's centre, for
 * keys) where it is, by scrolling the stage. Wheel steps and keys glide to their target over a
 * few frames; a pinch follows the fingers directly.
 */
function useStageZoom(scale: number, set: (p: Partial<Settings>) => void, pad: number) {
  const stage = useRef<HostNode>(null); // the stage's scroll, both ways
  const offset = useRef({ x: 0, y: 0 });
  const shown = useRef(scale);
  shown.current = scale;
  const target = useRef(scale);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const at = useRef<[number, number]>([0, 0]);
  // While a zoom's scroll is being applied, the stage's own scroll reports (clamped to the old
  // size) are stale: the offset we asked for is the truth.
  const anchoring = useRef(0);

  // Show scale `s`, keeping the frame point under (px, py) in place.
  const apply = useCallback((s: number, px: number, py: number) => {
    const s0 = shown.current;
    if (s === s0) return;
    const fx = (offset.current.x + px - pad) / s0;
    const fy = (offset.current.y + py - pad) / s0;
    const p = { x: Math.max(0, fx * s + pad - px), y: Math.max(0, fy * s + pad - py) };
    offset.current = p;
    shown.current = s;
    // Each step of a zoom lands at once: the glide below and a pinch move the zoom frame by
    // frame themselves, and the entry's own transitions must not chase the magnification.
    instantly(() => set({ scale: s }));
    // A scroll asked for before the frame is laid out at its new size is clamped to the old
    // one, so ask again on the next frames until it holds.
    let tries = 0;
    const mine = ++anchoring.current;
    const scroll = () => {
      if (shown.current !== s || anchoring.current !== mine) return;
      const n = stage.current;
      if (n) native.scrollTo(n, p.x, p.y);
      const at = n ? native.scroll(n) : null;
      const held = !at || (Math.abs(at[0] - p.x) < 1 && Math.abs(at[1] - p.y) < 1);
      if (!held && ++tries < 60) setTimeout(scroll, 16);
      else setTimeout(() => { if (anchoring.current === mine) anchoring.current = 0; }, 50);
    };
    setTimeout(scroll, 0);
  }, [set, pad]);

  const glide = useCallback(() => {
    if (timer.current) return;
    const step = () => {
      const s = shown.current, t = target.current;
      const next = Math.abs(t - s) < 0.002 * t ? t : s + (t - s) * 0.4;
      apply(next, at.current[0], at.current[1]);
      timer.current = next === t ? null : setTimeout(step, 16);
    };
    step();
  }, [apply]);

  /** Zoom by `factor` about (px, py) in the stage's points; `smooth` glides there. */
  const zoomBy = useCallback((factor: number, px: number, py: number, smooth: boolean) => {
    const base = timer.current ? target.current : shown.current;
    target.current = clampZoom(base * factor);
    at.current = [px, py];
    if (smooth) glide();
    else apply(target.current, px, py);
  }, [apply, glide]);

  const zoomTo = useCallback((s: number, px: number, py: number) => {
    target.current = clampZoom(s);
    at.current = [px, py];
    glide();
  }, [glide]);

  const onZoom = useCallback((e: ZoomEvent) => zoomBy(e.scale, e.x, e.y, e.wheel), [zoomBy]);
  const onScroll = useCallback((p: { x: number; y: number }) => { if (!anchoring.current) offset.current = { x: p.x, y: p.y }; }, []);
  useEffect(() => () => { if (timer.current) clearTimeout(timer.current); }, []);
  return { stage, onZoom, onScroll, zoomBy, zoomTo };
}

// ------------------------------------------------------------------ the sidebar

const EntryRow = memo(function EntryRow({ item, selected, onSelect }: { item: Item; selected: boolean; onSelect: (id: string) => void }) {
  return (
    <view testID={`entry:${item.id}`} role="option" aria-label={`${item.group}/${item.title}`} aria-selected={selected} onPress={() => onSelect(item.id)}
      className="flex flex-row items-center h-7 ps-5 pe-2 rounded-lg corner-continuous selected:bg-fill-3">
      <text className="truncate text-primary">{item.title}</text>
    </view>
  );
});

function Sidebar({ items, shown, loaded, loading, settings, set }: {
  items: Item[]; shown: Item[]; loaded: Loaded; loading: boolean; settings: Settings; set: (p: Partial<Settings>) => void;
}) {
  // One handler for every row, so a selection re-renders only the two rows whose state changed.
  const onSelect = useCallback((id: string) => set({ selected: id }), [set]);
  const listed = listedItems(items, settings.showHidden).length;
  const hidden = items.length - listedItems(items, false).length;
  const rows: ReactNode[] = [];
  let group: string | null = null;
  for (const it of shown) {
    if (it.group !== group) {
      group = it.group;
      rows.push(
        <view key={`g:${group}`} className="flex flex-row items-center h-7 ps-2 pe-2 mt-1">
          <text className="text-xs font-medium text-tertiary truncate">{group}</text>
        </view>,
      );
    }
    rows.push(<EntryRow key={it.id} item={it} selected={it.id === settings.selected} onSelect={onSelect} />);
  }
  return (
    <view className="flex flex-col w-64 h-full bg-surface-2">
      <view className="flex flex-col p-2">
        <TextInput testID="canvas-filter" label="Filter entries" placeholder="Filter" leading={search} isClearable value={settings.filter}
          onChange={(t) => set({ filter: t })} />
      </view>
      <scroll testID="canvas-list" role="listbox" aria-label="Entries" className="grow min-h-0 ps-2 pe-2">
        {rows}
        {loaded.errors.map((e) => (
          <view key={`e:${e.rel}`} testID={`file-error:${e.rel}`} role="alert" aria-label={e.message} className="flex flex-col gap-0.5 p-2 my-1 rounded-lg corner-continuous bg-fill-1">
            <text className="text-xs text-danger truncate">{e.rel}</text>
            <text className="text-xs text-secondary">{e.message}</text>
          </view>
        ))}
        <view className="h-2" />
      </scroll>
      <view className="flex flex-row items-center justify-between gap-2 h-8 ps-3 pe-3 border-t-hairline border-line-1">
        <text testID="canvas-count" className="text-xs text-tertiary truncate">{loading ? "Loading entries…" : `${shown.length} of ${listed} entries`}</text>
        {/* Hidden entries are checks' fixtures (the entry's `hidden` setting): listed on demand. */}
        {hidden > 0 ? (
          <Checkbox testID="canvas-show-hidden" size="small" isChecked={settings.showHidden} onChange={(v) => set({ showHidden: v })}>{`Show ${hidden} hidden`}</Checkbox>
        ) : null}
      </view>
    </view>
  );
}

// The stage's toolbar: what is shown, and the stage settings (appearance, size, background,
// zoom). The keys are in each control's tooltip.
function Toolbar({ current, version, sized, settings, set, onScale }: {
  current: Item | undefined; version: number; sized: readonly [number, number] | null; settings: Settings;
  set: (p: Partial<Settings>) => void; onScale: (s: number) => void;
}) {
  const scales = SCALES.includes(settings.scale) ? SCALES : [...SCALES, settings.scale].sort((a, b) => a - b);
  const step = (dir: 1 | -1) => {
    const next = dir > 0 ? SCALES.find((v) => v > settings.scale + 1e-6) : [...SCALES].reverse().find((v) => v < settings.scale - 1e-6);
    if (next !== undefined) onScale(next);
  };
  return (
    <view className="flex flex-row items-center gap-2 h-11 ps-4 pe-3 bg-surface-1">
      <view className="flex flex-col grow shrink min-w-0">
        <text testID="canvas-title" className="font-medium text-primary truncate">{current ? current.title : version === 0 ? "" : "No entries"}</text>
        <text className="text-xs text-tertiary truncate">{current ? `${current.group} · ${current.rel}${sized ? ` · ${sized[0]}×${sized[1]}` : ""}` : ""}</text>
      </view>
      <Tooltip label="Light or Dark (D)">
        <SegmentedControl testID="appearance" label="Appearance" value={settings.dark ? "dark" : "light"}
          options={[{ value: "light", label: "Light", icon: sun, isIconOnly: true }, { value: "dark", label: "Dark", icon: moon, isIconOnly: true }]}
          onChange={(v) => set({ dark: v === "dark" })} />
      </Tooltip>
      <Select testID="size" label="Stage size" options={SIZES} value={settings.size} onChange={(v) => set({ size: v as SizeChoice })} />
      <Select testID="background" label="Background" options={BACKGROUNDS} value={settings.background} onChange={(v) => set({ background: v as BackgroundChoice })} />
      <view className="flex flex-row items-center gap-1">
        <Tooltip label="Zoom Out (−)"><IconButton testID="zoom-out" icon={zoomOut} label="Zoom Out" isBare onPress={() => step(-1)} isDisabled={settings.scale <= SCALES[0]} /></Tooltip>
        <Select testID="scale" label="Zoom" options={scales.map((v) => ({ value: String(v), label: percent(v) }))} value={String(settings.scale)} onChange={(v) => onScale(Number(v))} width={76} />
        <Tooltip label="Zoom In (+)"><IconButton testID="zoom-in" icon={zoomIn} label="Zoom In" isBare onPress={() => step(1)} isDisabled={settings.scale >= SCALES[SCALES.length - 1]} /></Tooltip>
      </view>
    </view>
  );
}

// ------------------------------------------------------------------ the window

export function useEntries(initial: EntryFile[]) {
  // The list as last read (discover.mjs) when the canvas mounts again after a hot update of its
  // own components; `initial`, imported once at launch, would drop the files added since (T192).
  const current = (): EntryFile[] => (globalThis as any).__canvasFileList ?? initial;
  const [loaded, setLoaded] = useState<Loaded>(() => ({ files: current(), items: [], errors: [] }));
  const [version, setVersion] = useState(0);
  useEffect(() => {
    let live = true;
    // Loads can overlap (a file's own update and the list's, when a file is added or deleted):
    // only the latest one started lands, so an older list read before a change cannot win.
    let latest = 0;
    const load = (files: EntryFile[]) => {
      const n = ++latest;
      return loadEntries(files).then((l) => {
        if (!live || n !== latest) return;
        // Dev mode times the save from here (the next commit carries it) ...
        (globalThis as any).__scheduleRefresh?.();
        // ... and reloaded entries land at once: their remounted elements do not replay
        // their entrances.
        instantly(() => {
          setLoaded(l);
          setVersion((v) => v + 1);
        });
      });
    };
    load(current());
    // The list of entry files changed, or one of them did (hot reload).
    (globalThis as any).__canvasFiles = (files: EntryFile[]) => load(files);
    return () => { live = false; };
  }, []);
  return { loaded, version };
}

export function Canvas({ files }: { files: EntryFile[] }) {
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
    <view className="flex flex-row w-full h-full bg-surface-1">
      <Sidebar items={items} shown={shown} loaded={loaded} loading={version === 0} settings={settings} set={set} />
      <view className="w-[0.5px] h-full bg-line-1" />
      <view className="flex flex-col grow min-w-0 h-full">
        <Toolbar current={current} version={version} sized={sized} settings={settings} set={set} onScale={onScale} />
        <view className="h-[0.5px] bg-line-1" />
        {current ? (
          // The stage clips: whatever an entry draws (a transform, a box wider than the window)
          // stays inside it, off the sidebar and the toolbar.
          <view ref={stageBox} measure className="flex flex-col grow min-h-0" style={{ clip: true }} onZoom={onZoom}>
            {size || fit ? (
              // One scroll both ways, panned freely: a trackpad moves the frame in any direction,
              // as a design tool's canvas does. Its vertical bar ends clear of the window's rounded
              // bottom corner (16 points: kit/docs/scrolling.md). An entry sized to its content
              // is in it too, kept centred across the stage while it is narrower: one larger
              // than the stage (a code example page) would otherwise be cut by it (T159).
              <scroll ref={zoom.stage} testID="canvas-stage" horizontal vertical panning="free" className="grow min-h-0 bg-surface-3 scroll-bar-inset-b-[10.5px]" onScroll={zoom.onScroll}>
                <view className={sized ? "flex flex-row p-8" : fit && !freeZoom ? "flex flex-col items-center min-w-full" : "flex flex-row"}>
                  <Frame item={current} settings={settings} version={version} size={freeZoom ? freeSize : null} />
                </view>
              </scroll>
            ) : (
              <view testID="canvas-stage" className="flex flex-col grow min-h-0">
                <Frame item={current} settings={settings} version={version} />
              </view>
            )}
          </view>
        ) : (
          <view className="flex flex-col grow items-center justify-center gap-2">
            {loaded.errors.length ? <ErrorView error={loaded.errors[0]} title={`${loaded.errors[0].rel} failed to load`} /> : null}
            {/* Until the first entry list has arrived, nothing is known: no empty-state message. */}
            <text className="text-sm text-secondary">{version === 0 ? "Loading entries…" : loaded.errors.length ? "" : "No entries found. Add a file named *.canvas.tsx."}</text>
          </view>
        )}
      </view>
    </view>
  );
}
