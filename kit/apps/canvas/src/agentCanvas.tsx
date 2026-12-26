// Agent mode (`kit-canvas start`): the stage alone, for the headless canvas agents drive through
// the control API (kit/apps/canvas/AGENTS.md). No sidebar or toolbar: the window holds the frame
// with a margin around it, and the control server fits the window to it.
import { useCallback, useEffect, useMemo, useState, type FC } from "react";
import { request, Window } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { useControl } from "./control.ts";
import type { EntryFile } from "./entries.ts";
import { Frame } from "./frame.tsx";
import { frameSize, isContentFit } from "./frame-size.ts";
import { DEFAULTS, saveSettings, type Settings } from "./state.ts";
import { useEntries } from "./use-entries.ts";

//
// Constants.
//

/** Free-size entries get this frame here, as in snapshots. */
const FREE: [number, number] = [800, 600];
const MARGIN = 24;
/** The window is fitted to its stage, whatever the stage's size: it has no smallest of its own. */
const MIN_SIZE = { width: 1, height: 1 };
/** Closing the window ends the canvas (it is its process's). */
const onClose = () => {};

//
// Props.
//

interface AgentCanvasProps {
  readonly files: EntryFile[];
  readonly initial?: Partial<Settings>;
}

//
// Style.
//

const Shell = tiwi.view`
  flex
  flex-col
  w-full
  h-full
  bg-surface-3
`;

const Message = tiwi.text`
  text-sm
  text-secondary
  m-6
`;

//
// Component.
//

export const AgentCanvas: FC<AgentCanvasProps> = props => {
  const { files, initial } = props;
  const { loaded, version } = useEntries(files);
  const [settings, setSettings] = useState<Settings>({ ...DEFAULTS, ...initial });
  const set = useCallback((p: Partial<Settings>) => setSettings((s) => { const n = { ...s, ...p }; saveSettings(n); return n; }), []);
  const items = loaded.items;
  const current = items.find((i) => i.id === settings.selected) ?? items[0];
  // An entry sized `content` is drawn at its own size, and the window is fitted to it as drawn
  // (packages/canvas/node/control/stage.mjs, fitWindow); any other entry without a size gets FREE.
  const isFitted = current ? isContentFit(current, settings) : false;
  const size = current ? frameSize(current, settings) ?? FREE : FREE;
  useControl({ loaded, version, settings, current, frameSize: isFitted ? null : size, isContentFit: isFitted, set });
  useEffect(() => { request({ op: "appearance", dark: settings.dark }); }, [settings.dark]);
  const z = settings.scale;
  const frameSettings = useMemo(() => ({ ...settings, size: isFitted || frameSize(current ?? ({ entry: {} } as any), settings) ? settings.size : ([...FREE] as any) }), [settings, current, isFitted]);
  return (
    <Window minSize={MIN_SIZE} onClose={onClose}>
      <Shell>
        {current ? (
          // An entry is a preview: its fields do not take the focus at start (T353).
          <view ignoresAutoFocus style={isFitted ? { abs: [MARGIN, MARGIN] } : { abs: [MARGIN, MARGIN], w: size[0] * z, h: size[1] * z }}>
            <Frame key={current.id} item={current} settings={frameSettings} version={version} />
          </view>
        ) : (
          <Message>{version === 0 ? "Loading entries…" : loaded.errors.length ? `${loaded.errors[0].rel}: ${loaded.errors[0].message}` : "No entries found."}</Message>
        )}
      </Shell>
    </Window>
  );
};
