// Agent mode (`kit-canvas start`): the stage alone, for the headless canvas agents drive through
// the control API (kit/apps/canvas/AGENTS.md). No sidebar or toolbar: the window holds the frame
// with a margin around it, and the control server fits the window to it.
import { useCallback, useEffect, useMemo, useState } from "react";
import { request } from "@rouge-kit/react";
import { useEntries } from "./Canvas.tsx";
import { Frame, frameSize } from "./Stage.tsx";
import { DEFAULTS, saveSettings, type Settings } from "./state.ts";
import { useControl } from "./control.ts";
import type { EntryFile } from "./entries.ts";

/** Free-size entries get this frame here, as in snapshots. */
const FREE: [number, number] = [800, 600];
const MARGIN = 24;

export function AgentCanvas({ files, initial }: { files: EntryFile[]; initial?: Partial<Settings> }) {
  const { loaded, version } = useEntries(files);
  const [settings, setSettings] = useState<Settings>({ ...DEFAULTS, ...initial });
  const set = useCallback((p: Partial<Settings>) => setSettings((s) => { const n = { ...s, ...p }; saveSettings(n); return n; }), []);
  const items = loaded.items;
  const current = items.find((i) => i.id === settings.selected) ?? items[0];
  const size = current ? frameSize(current, settings) ?? FREE : FREE;
  useControl({ files, loaded, version, settings, current, frameSize: size, set });
  useEffect(() => { request({ op: "appearance", dark: settings.dark }); }, [settings.dark]);
  const z = settings.scale;
  const frameSettings = useMemo(() => ({ ...settings, size: frameSize(current ?? ({ entry: {} } as any), settings) ? settings.size : ([...FREE] as any) }), [settings, current]);
  return (
    <view className="flex flex-col w-full h-full bg-surface-3">
      {current ? (
        <view style={{ abs: [MARGIN, MARGIN], w: size[0] * z, h: size[1] * z }}>
          <Frame key={current.id} item={current} settings={frameSettings} version={version} />
        </view>
      ) : (
        <text className="text-sm text-secondary m-6">{version === 0 ? "Loading entries…" : loaded.errors.length ? `${loaded.errors[0].rel}: ${loaded.errors[0].message}` : "No entries found."}</text>
      )}
    </view>
  );
}
