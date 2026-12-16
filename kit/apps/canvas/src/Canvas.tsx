// The canvas window: the list of entries on the left (with a filter and the stage settings
// under it), the selected entry on the stage to the right.
import { memo, useCallback, useEffect, useMemo, useState, type ReactNode } from "react";
import { addKeyListener, request } from "@rouge-kit/react";
import { filterItems, loadEntries, type EntryFile, type Loaded, type Item } from "./entries.ts";
import { saveSettings, type Settings, type SizeChoice, type BackgroundChoice } from "./state.ts";
import { ErrorView, Frame, frameSize } from "./Stage.tsx";

// ------------------------------------------------------------------ small controls

function Chip({ label, on, onPress, testID }: { label: string; on: boolean; onPress: () => void; testID: string }) {
  return (
    <view testID={testID} role="radio" aria-label={label} aria-checked={on} onPress={onPress}
      className={on ? "flex items-center h-6 px-2 rounded-md bg-fill-3" : "flex items-center h-6 px-2 rounded-md active:bg-fill-2"}>
      <text className={on ? "text-xs text-primary" : "text-xs text-secondary"}>{label}</text>
    </view>
  );
}

function Choice<T extends string | number>({ label, value, options, onChange, id }: {
  label: string; value: T; options: [T, string][]; onChange: (v: T) => void; id: string;
}) {
  return (
    <view className="flex flex-col gap-1">
      <text className="text-xs text-tertiary">{label}</text>
      <view role="group" aria-label={label} className="flex flex-row flex-wrap gap-0.5">
        {options.map(([v, l]) => <Chip key={String(v)} testID={`${id}-${v}`} label={l} on={v === value} onPress={() => onChange(v)} />)}
      </view>
    </view>
  );
}

const SIZES: [SizeChoice, string][] = [["preferred", "Entry's"], ["free", "Free"], ["popup", "Popup"], ["phone", "Phone"], ["800x600", "800×600"], ["1280x800", "1280×800"], ["1920x1080", "1920×1080"]];
const BACKGROUNDS: [BackgroundChoice, string][] = [["preferred", "Entry's"], ["window", "Window"], ["sunken", "Sunken"], ["checker", "Checker"], ["image", "Image"]];
const SCALES: [Settings["scale"], string][] = [[1, "100%"], [1.5, "150%"], [2, "200%"]];

// ------------------------------------------------------------------ the sidebar

const EntryRow = memo(function EntryRow({ item, selected, onSelect }: { item: Item; selected: boolean; onSelect: (id: string) => void }) {
  return (
    <view testID={`entry:${item.id}`} role="option" aria-label={`${item.group}/${item.title}`} aria-checked={selected} onPress={() => onSelect(item.id)}
      className={selected ? "flex flex-row items-center h-7 pl-5 pr-2 rounded-md bg-fill-3" : "flex flex-row items-center h-7 pl-5 pr-2 rounded-md"}>
      <text className="text-xs text-primary truncate">{item.title}</text>
    </view>
  );
});

function Sidebar({ items, shown, loaded, settings, set }: {
  items: Item[]; shown: Item[]; loaded: Loaded; settings: Settings; set: (p: Partial<Settings>) => void;
}) {
  const rows: ReactNode[] = [];
  let group: string | null = null;
  for (const it of shown) {
    if (it.group !== group) {
      group = it.group;
      rows.push(
        <view key={`g:${group}`} className="flex flex-row items-center h-7 px-2 mt-1">
          <text className="text-xs font-medium text-tertiary truncate">{group}</text>
        </view>,
      );
    }
    rows.push(<EntryRow key={it.id} item={it} selected={it.id === settings.selected} onSelect={(id) => set({ selected: id })} />);
  }
  return (
    <view className="flex flex-col w-64 h-full bg-surface-2">
      <view className="flex flex-col p-2 gap-1">
        <input testID="canvas-filter" aria-label="Filter entries" placeholder="Filter" value={settings.filter}
          onChangeText={(t) => set({ filter: t })}
          className="h-[26px] px-2 rounded-lg bg-surface-1 border border-line-0 text-xs text-primary focus:border-line-2" />
        <text className="text-xs text-tertiary px-1">{`${shown.length} of ${items.length} entries`}</text>
      </view>
      <scroll testID="canvas-list" role="listbox" aria-label="Entries" className="grow min-h-0 px-2">
        {rows}
        {loaded.errors.map((e) => (
          <view key={`e:${e.rel}`} testID={`file-error:${e.rel}`} role="alert" aria-label={e.message} className="flex flex-col gap-0.5 p-2 my-1 rounded-md bg-fill-1">
            <text className="text-xs text-danger truncate">{e.rel}</text>
            <text className="text-xs text-secondary">{e.message}</text>
          </view>
        ))}
        <view className="h-2" />
      </scroll>
      <view className="h-px bg-line-0" />
      <view className="flex flex-col gap-2.5 p-3">
        <Choice id="appearance" label="Appearance" value={settings.dark ? "dark" : "light"} options={[["light", "Light"], ["dark", "Dark"]]} onChange={(v) => set({ dark: v === "dark" })} />
        <Choice id="size" label="Stage size" value={settings.size} options={SIZES} onChange={(v) => set({ size: v })} />
        <Choice id="background" label="Background" value={settings.background} options={BACKGROUNDS} onChange={(v) => set({ background: v })} />
        <Choice id="scale" label="Scale" value={settings.scale} options={SCALES} onChange={(v) => set({ scale: v })} />
        <text className="text-xs text-tertiary">↑ ↓ entries · D light or dark</text>
      </view>
    </view>
  );
}

// ------------------------------------------------------------------ the window

export function useEntries(initial: EntryFile[]) {
  const [loaded, setLoaded] = useState<Loaded>({ items: [], errors: [] });
  const [version, setVersion] = useState(0);
  useEffect(() => {
    let live = true;
    const load = (files: EntryFile[]) =>
      loadEntries(files).then((l) => {
        if (!live) return;
        setLoaded(l);
        setVersion((v) => v + 1);
        (globalThis as any).__scheduleRefresh?.();
      });
    load(initial);
    // The list of entry files changed, or one of them did (hot reload).
    (globalThis as any).__canvasFiles = (files: EntryFile[]) => load(files);
    return () => { live = false; };
  }, []);
  return { loaded, version };
}

export function Canvas({ files, initial }: { files: EntryFile[]; initial: Settings }) {
  const { loaded, version } = useEntries(files);
  const [settings, setSettings] = useState<Settings>(initial);
  const set = useCallback((p: Partial<Settings>) => setSettings((s) => ({ ...s, ...p })), []);
  useEffect(() => saveSettings(settings), [settings]);
  useEffect(() => { request({ op: "appearance", dark: settings.dark }); }, [settings.dark]);

  const items = loaded.items;
  const shown = useMemo(() => filterItems(items, settings.filter), [items, settings.filter]);
  const current = items.find((i) => i.id === settings.selected) ?? shown[0] ?? items[0];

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

  const size = current ? frameSize(current, settings) : null;
  return (
    <view className="flex flex-row w-full h-full bg-surface-1">
      <Sidebar items={items} shown={shown} loaded={loaded} settings={settings} set={set} />
      <view className="w-px h-full bg-line-0" />
      <view className="flex flex-col grow min-w-0 h-full">
        <view className="flex flex-row items-center gap-2 h-9 px-4 bg-surface-1">
          <text testID="canvas-title" className="text-xs font-medium text-primary">{current ? current.title : "No entries"}</text>
          <text className="text-xs text-tertiary truncate grow">{current ? `${current.group} · ${current.rel}` : ""}</text>
          <text className="text-xs text-tertiary">{size ? `${size[0]}×${size[1]}` : "free"}</text>
        </view>
        <view className="h-px bg-line-0" />
        {current ? (
          size ? (
            <scroll testID="canvas-stage" className="grow min-h-0 bg-surface-3">
              <scroll horizontal className="w-full">
                <view className="flex flex-row p-8">
                  <Frame item={current} settings={settings} version={version} />
                </view>
              </scroll>
            </scroll>
          ) : (
            <view testID="canvas-stage" className="flex flex-col grow min-h-0">
              <Frame item={current} settings={settings} version={version} />
            </view>
          )
        ) : (
          <view className="flex flex-col grow items-center justify-center gap-2">
            {loaded.errors.length ? <ErrorView error={loaded.errors[0]} title={`${loaded.errors[0].rel} failed to load`} /> : null}
            <text className="text-sm text-secondary">{loaded.errors.length ? "" : "No entries found. Add a file named *.canvas.tsx."}</text>
          </view>
        )}
      </view>
    </view>
  );
}
