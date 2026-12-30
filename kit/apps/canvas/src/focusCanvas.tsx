// The focused canvas: the window a design round opens (kit/docs/design-rounds.md). It shows only
// the entries its task names, from the branch's worktree it runs in, with hot reload as in any
// canvas; light or dark and the zoom; and, at its right, the task's thread with the agent. The
// task, its entries and the board's folder come from the preview script (dev/preview-mac) through
// KIT_CANVAS_FOCUS.
import { useCallback, useEffect, useMemo, useState, type FC } from "react";
import { addKeyListener, quit, request, Window } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "@rouge-kit/components";
import { localOffset } from "../../../../tools/tasks/src/format.ts";
import type { Replier } from "../../../../tools/tasks/src/thread.ts";
import { useControl } from "./control.ts";
import type { EntryFile, Item } from "./entries.ts";
import { ErrorView } from "./errorView.tsx";
import { FocusToolbar } from "./focusToolbar.tsx";
import { KnobRow } from "./knobRow.tsx";
import { Stage } from "./stage.tsx";
import { loadSettings, saveSettings, type Settings } from "./state.ts";
import { ThreadPanel } from "./threadPanel.tsx";
import { useEntries } from "./use-entries.ts";
import { useStage } from "./use-stage.ts";

//
// Types.
//

/** What the preview script tells the focused canvas (KIT_CANVAS_FOCUS, as JSON). */
export interface Focus {
  readonly tid: string;
  /** The entries' titles, `Group/Title`s or ids, in the task's order. */
  readonly entries: readonly string[];
  /** The board's folder: tasks/ of the main checkout. */
  readonly folder: string;
}

//
// Constants.
//

/** The smallest the window may be made: below it the thread, which keeps its width, leaves the
 *  toolbar too little, and the appearance switch covers what is beside it (T1616). */
const MIN_SIZE = { width: 720, height: 400 };

//
// Props.
//

interface FocusCanvasProps {
  readonly files: EntryFile[];
  readonly focus: Focus;
  readonly onReply: Replier | undefined;
}

//
// Style.
//

const Shell = tiwi(Row)`
  w-full
  h-full
  bg-surface-1
`;

const Main = tiwi(Column)`
  grow
  h-full
`;

const Line = tiwi.view`
  h-[0.5px]
  bg-line-1
`;

const SideLine = tiwi.view`
  w-[0.5px]
  h-full
  bg-line-1
`;

const Empty = tiwi(Column)`
  grow
  items-center
  justify-center
  gap-2
  px-8
`;

const EmptyText = tiwi.text`
  text-sm
  text-secondary
  whitespace-normal
`;

//
// Component.
//

/** The clock the thread's times are read against, moved on every 20 seconds. */
function useClock(): Date {
  const [now, setNow] = useState(() => new Date());
  useEffect(() => {
    const t = setInterval(() => setNow(new Date()), 20_000);
    return () => clearInterval(t);
  }, []);
  return now;
}

/** The item a task names: by id, by `Group/Title`, else by title. */
function find(items: readonly Item[], name: string): Item | undefined {
  const n = name.trim().toLowerCase();
  return items.find((i) => i.id.toLowerCase() === n)
    ?? items.find((i) => `${i.group}/${i.title}`.toLowerCase() === n)
    ?? items.find((i) => i.title.toLowerCase() === n);
}

export const FocusCanvas: FC<FocusCanvasProps> = props => {
  const { files, focus, onReply } = props;
  const { loaded, version } = useEntries(files);
  const [settings, setSettings] = useState<Settings>(loadSettings);
  const set = useCallback((p: Partial<Settings>) => setSettings((s) => ({ ...s, ...p })), []);
  useEffect(() => saveSettings(settings), [settings]);
  useEffect(() => { request({ op: "appearance", dark: settings.dark }); }, [settings.dark]);
  const now = useClock();

  const named = useMemo(() => focus.entries.map((e) => ({ name: e, item: find(loaded.items, e) })), [focus.entries, loaded.items]);
  const items = useMemo(() => named.flatMap((n) => (n.item ? [n.item] : [])), [named]);
  const missing = named.filter((n) => !n.item).map((n) => n.name);
  // The entry looked at last, or the first one when the task has named others since: a new
  // iteration puts what it wants looked at in front.
  const among = focus.entries.join("\n");
  const current = (settings.selectedAmong === among ? items.find((i) => i.id === settings.selected) : undefined) ?? items[0];
  // The entries as their files set them: their own size and background.
  const shown: Settings = { ...settings, size: "preferred", background: "preferred" };

  // D switches light and dark, as in the canvas; the zoom keys are the stage's.
  useEffect(() => addKeyListener((k) => {
    if (k.key.toLowerCase() === "d" && !k.alt && !k.cmd) {
      setSettings((s) => ({ ...s, dark: !s.dark }));
    }
  }), []);

  const stage = useStage(current, shown, set);
  useControl({ loaded, version, settings: shown, current, frameSize: stage.size, set, zoomTo: stage.onScale });
  const offset = localOffset(now);
  return (
    <Window minSize={MIN_SIZE} onClose={quit}>
      <Shell>
        <Main>
          <FocusToolbar items={items} current={current} isDark={settings.dark} scale={settings.scale}
            onSelect={(id) => set({ selected: id, selectedAmong: among })} onDark={(isDark) => set({ dark: isDark })} onScale={stage.onScale} />
          <Line role="none" />
          <KnobRow />
          {current ? (
            <Stage item={current} settings={shown} version={version} view={stage} />
          ) : (
            <Empty role="none">
              {loaded.errors.length ? <ErrorView error={loaded.errors[0]!} title={`${loaded.errors[0]!.rel} failed to load`} /> : null}
              <EmptyText testID="focus-missing">
                {version === 0 ? "Loading entries…" : `No entry named ${missing.map((m) => `“${m}”`).join(" or ")} on this branch.`}
              </EmptyText>
            </Empty>
          )}
        </Main>
        <SideLine role="none" />
        <ThreadPanel folder={focus.folder} tid={focus.tid} now={now} offset={offset} testID="focus-thread" onReply={onReply} />
      </Shell>
    </Window>
  );
};
