// The Tasks app (specs/14-task-board.md): the tasks of a folder in a list grouped by status, and
// the selected task's details beside it. Tasks are changed by agents through tools/task, or in an
// editor; the one change made from the window is the owner's answer to a choice, written by
// tools/task too (Choice.tsx). The window follows the folder (folder.ts) through live queries
// on the in-memory database (store.ts), so a change to a file is one pass of the interface: its
// row moves and the details redraw in the same frame.
//
// `TasksView` fills its container (the app's window); `TasksWindow` puts it in the drawn window
// frame, at a size, for the canvas.
import { useLiveQuery } from "@rouge-kit/live-query";
import { tiwi } from "@rouge-kit/style";
import { SearchField, SegmentedControl, Toolbar, ToolbarSpace, ToolbarTitle, WindowFrame } from "@rouge-kit/components";
import { useMemo, useRef, useState } from "react";
import { Details } from "./Details.tsx";
import type { Answerer } from "./Choice.tsx";
import { containsPattern } from "./format.ts";
import { LIST_SQL, listParams, type Filter, type ListRow } from "./store.ts";
import { strings } from "./strings.ts";
import { TaskList } from "./TaskList.tsx";

export interface TasksProps {
  /** The folder's key in the database (its path in the app). */
  folder: string;
  now: Date;
  /** The zone times are shown in, minutes east of UTC. */
  offset?: number;
  /** The file selected first; default: the first task as drawn, below the files that need attention. */
  start?: string | null;
  initialSearch?: string;
  initialFilter?: Filter;
  /** Writes the owner's answer to a choice (tools/task answer); none: the form cannot send. */
  onAnswer?: Answerer;
  testID?: string;
}

const Body = tiwi.view`flex flex-row w-full grow min-h-0`;
const SidePane = tiwi.view`flex flex-col w-[320px] shrink-0 h-full pt-1.5 bg-surface-2 border-r border-line-0`;
const Main = tiwi.view`flex flex-col grow min-w-0 h-full bg-surface-1`;
const Empty = tiwi.view`flex flex-col grow w-full items-center justify-center gap-1 px-8`;
const EmptyTitle = tiwi.text`text-sm font-semibold text-tertiary`;
const EmptyText = tiwi.text`text-xs text-tertiary whitespace-normal text-center`;
const SearchBox = tiwi.view`w-[200px] shrink`;
const Column = tiwi.view`flex flex-col w-full h-full`;
// The real window's toolbar strip. The window frame (WindowFrame) draws a frame of a fixed size,
// with its own controls, for previews; it has no form that fills a real window yet, so the app
// gives the toolbar the frame's bar as it is (52 pt, surface-2, a line under it) until the
// unified window layout does this (a gap, noted in the app's report).
const Strip = tiwi.view`flex flex-row items-center shrink-0 h-[52px] px-3 pt-px bg-surface-2 border-b border-line-0`;

const FILTERS: { value: Filter; label: string }[] = [
  { value: "all", label: strings.all },
  { value: "in-progress", label: strings.inProgress },
  { value: "queued", label: strings.queued },
  { value: "done", label: strings.done },
];

/** The file first selected among rows (already in the list's order): the first task as drawn,
 *  below the files that need attention (on a real board, the first task waiting on the owner);
 *  the first row if every file needs attention. */
export function firstSelection(rows: readonly ListRow[]): string | null {
  return (rows.find((r) => r.error == null) ?? rows[0])?.file ?? null;
}

function toolbarOf(count: number, filter: Filter, setFilter: (f: Filter) => void, search: string, setSearch: (s: string) => void, testID: string) {
  return (
    <Toolbar label={strings.appName} testID={`${testID}-toolbar`}>
      <ToolbarTitle title={strings.appName} subtitle={strings.count(count)} testID={`${testID}-title`} />
      <ToolbarSpace />
      <SegmentedControl label={strings.show} value={filter} onChange={setFilter} options={FILTERS} testID={`${testID}-filter`} />
      <SearchBox role="none"><SearchField variant="light" value={search} onChange={setSearch} testID={`${testID}-search`} /></SearchBox>
    </Toolbar>
  );
}

function useTasks({ folder, start, initialSearch = "", initialFilter = "all" }: TasksProps) {
  const [search, setSearch] = useState(initialSearch);
  const [filter, setFilter] = useState<Filter>(initialFilter);
  const pattern = containsPattern(search);
  const rows = useLiveQuery<ListRow>(LIST_SQL, listParams(folder, filter, search, pattern), ["tasks"]);
  const total = useLiveQuery<{ n: number }>("SELECT count(*) AS n FROM tasks WHERE folder = ?", [folder], ["task-count", "tasks"])[0]?.n ?? 0;

  // The selection is a file; if the file goes, a file with the same task id takes its place (a
  // task renamed), else nothing is selected.
  const [chosen, setChosen] = useState<{ file: string | null; tid: string | null } | undefined>(() =>
    start !== undefined ? { file: start, tid: null } : undefined);
  const shown = useMemo(() => {
    const c = chosen ?? { file: firstSelection(rows), tid: null };
    if (c.file == null) return null;
    if (rows.some((r) => r.file === c.file)) return c.file;
    const same = c.tid != null ? rows.find((r) => r.tid === c.tid) : undefined;
    return same?.file ?? null;
  }, [chosen, rows]);
  // The task id of what is shown, kept for a rename.
  const tidOf = useRef(new Map<string, string | null>());
  for (const r of rows) tidOf.current.set(r.file, r.tid);
  const select = (file: string) => setChosen({ file, tid: tidOf.current.get(file) ?? null });
  // The first selection is fixed once there is one, so a new task does not take it.
  if (chosen === undefined && shown != null) setChosen({ file: shown, tid: tidOf.current.get(shown) ?? null });

  return { search, setSearch, filter, setFilter, rows, total, shown, select };
}

export function TasksView(props: TasksProps) {
  const { folder, now, offset = 0, testID = "tasks" } = props;
  const s = useTasks(props);
  const empty = s.total === 0;
  return (
    <Column role="none">
      <Strip role="none">{toolbarOf(s.total, s.filter, s.setFilter, s.search, s.setSearch, testID)}</Strip>
      <TasksBody {...props} s={s} empty={empty} now={now} offset={offset} folder={folder} testID={testID} />
    </Column>
  );
}

function TasksBody({ s, empty, folder, now, offset, onAnswer, testID }: { s: ReturnType<typeof useTasks>; empty: boolean; folder: string; now: Date; offset: number; onAnswer?: Answerer; testID: string }) {
  return (
    <Body role="none">
      <SidePane role="none">
        <TaskList
          rows={s.rows}
          selected={s.shown}
          onSelect={s.select}
          now={now}
          offset={offset}
          emptyText={empty ? "" : strings.noMatches}
          testID={`${testID}-list`}
        />
      </SidePane>
      <Main role="none">
        {empty ? (
          <Empty role="status" testID={`${testID}-empty`}>
            <EmptyTitle>{strings.noTasks}</EmptyTitle>
            <EmptyText>{strings.noTasksDetail}</EmptyText>
          </Empty>
        ) : s.shown == null ? (
          <Empty role="status" testID={`${testID}-none`}><EmptyTitle>{strings.noSelection}</EmptyTitle></Empty>
        ) : (
          <scroll key={s.shown} className="grow min-h-0 w-full" testID={`${testID}-details-scroll`}>
            <Details folder={folder} file={s.shown} now={now} offset={offset} onSelect={s.select} onAnswer={onAnswer} testID={`${testID}-details`} />
          </scroll>
        )}
      </Main>
    </Body>
  );
}

/** The app in the drawn window frame, at a size: the canvas's entries. */
export function TasksWindow({ width = 1000, height = 640, active = true, ...props }: TasksProps & { width?: number; height?: number; active?: boolean }) {
  const testID = props.testID ?? "tasks";
  const s = useTasks(props);
  return (
    <WindowFrame title={strings.appName} active={active} width={width} height={height} testID={testID}
      toolbar={toolbarOf(s.total, s.filter, s.setFilter, s.search, s.setSearch, testID)}>
      <TasksBody s={s} empty={s.total === 0} folder={props.folder} now={props.now} offset={props.offset ?? 0} onAnswer={props.onAnswer} testID={testID} />
    </WindowFrame>
  );
}
