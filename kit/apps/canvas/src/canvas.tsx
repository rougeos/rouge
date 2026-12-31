// The canvas window: the list of entries on the left (with a filter and the stage settings
// under it), the selected entry on the stage to the right.
import { useCallback, useEffect, useMemo, useRef, useState, type FC } from "react";
import { addKeyListener, request } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { CanvasSidebar } from "./canvasSidebar.tsx";
import { CanvasToolbar } from "./canvasToolbar.tsx";
import { useControl } from "./control.ts";
import { KnobRow } from "./knobRow.tsx";
import { filterItems, type EntryFile } from "./entries.ts";
import { ErrorView } from "./errorView.tsx";
import { noteSwitch } from "./recorder.ts";
import { loadSettings, saveSettings, type Settings } from "./state.ts";
import { Stage } from "./stage.tsx";
import { useEntries } from "./use-entries.ts";
import { useStage } from "./use-stage.ts";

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

  const stage = useStage(current, settings, set);
  // The control API (kit-canvas … --live) reads and changes the stage through this.
  useControl({ loaded, version, settings, current, frameSize: stage.size, set, zoomTo: stage.onScale });
  return (
    <Shell>
      <CanvasSidebar items={items} shown={shown} loaded={loaded} isLoading={version === 0} settings={settings} set={set} />
      <SidebarLine />
      <Main>
        <CanvasToolbar current={current} version={version} sized={stage.sized} settings={settings} set={set} onScale={stage.onScale} />
        <ToolbarLine />
        <KnobRow />
        {current ? (
          <Stage item={current} settings={settings} version={version} view={stage} />
        ) : (
          <Empty>
            {loaded.errors.length ? <ErrorView error={loaded.errors[0]} title={`${loaded.errors[0].rel} failed to load`} /> : null}
            {/* Until the first entry list has arrived, nothing is known: no empty-state message. */}
            <EmptyText>{version === 0 ? "Loading entries…" : loaded.errors.length ? "" : "No entries found. Add a file named *.canvas.tsx."}</EmptyText>
          </Empty>
        )}
      </Main>
    </Shell>
  );
};
