// The Tasks app (specs/14-task-board.md): a sidebar of lists (the owner's inbox, all tasks, one
// list per area), the selected list's tasks, grouped by status, and the selected task's details
// beside it. Tasks are changed by agents through tools/task, or in an editor; the changes made from
// the window (the owner's answer to a question, a new task) are written by tools/task too
// (Choice.tsx, NewTask.tsx). The
// window follows the folder (folder.ts) through live queries on the in-memory database (store.ts),
// so a change to a file is one pass of the interface: its row moves, the counts change and the
// details redraw in the same frame.
//
// `TasksView` fills its container (the app's window); `TasksWindow` puts it in the drawn window
// frame, at a size, for the canvas. Both in the unified window layout the Files and Messages
// prototypes use (Window.tsx): the toolbar and the sidebar on the window's chrome tone with no
// lines, the task list and the details on the content card, the list's end edge a line.
import { useLiveQuery } from "@rouge-kit/live-query";
import { tiwi } from "@rouge-kit/style";
import { barMetrics, IconButton, SearchField, SegmentedControl, Sidebar, Toolbar, ToolbarSpace, ToolbarTitle, TOOLBAR_INSET, useMetrics, WindowContent, WindowFrame, type SidebarSection } from "@rouge-kit/components";
import { folder as folderIcon, inbox, listTodo, squarePen } from "@rouge-kit/icons";
import { useMemo, useRef, useState, type ReactNode } from "react";
import { Details } from "./Details.tsx";
import type { Answerer } from "./Choice.tsx";
import type { Creator } from "./folder.ts";
import { containsPattern } from "./format.ts";
import { NewTaskDialog } from "./NewTask.tsx";
import { AREAS_SQL, COUNTS_SQL, listQuery, type AreaRow, type Filter, type ListRow, type View } from "./store.ts";
import { strings } from "./strings.ts";
import { TaskList } from "./TaskList.tsx";

export interface TasksProps {
  /** The folder's key in the database (its path in the app). */
  folder: string;
  now: Date;
  /** The zone times are shown in, minutes east of UTC. */
  offset?: number;
  /** The list shown first; default: the inbox when something waits on the owner, else all tasks. */
  initialView?: View;
  /** The file selected first; default: the first task of the list as drawn, below the files that
   *  need attention. */
  start?: string | null;
  initialSearch?: string;
  initialFilter?: Filter;
  /** Writes the owner's answer to a question (tools/task answer); none: the form cannot send. */
  onAnswer?: Answerer;
  /** Creates a task (tools/task new); none: New Task cannot send. */
  onCreate?: Creator;
  /** The task list and the details as two cards (default) or one card with a line between. */
  panels?: Panels;
  /** Previews only: New Task open. */
  initialNewTask?: boolean;
  testID?: string;
}

const Body = tiwi.view`relative flex flex-row w-full grow min-h-0`;
// The sidebar on the window's background, as the Files prototype's (no background or edge of its
// own). Its first row level with the first row inside the panels, not with the panels' top edge
// (owner, T150): 7 pt down, as the task list's first row is (the list pane's pt-1 and the list's
// own 3 pt content inset). The check tasks.sidebar-level-with-first-row holds the two together.
const Lists = tiwi.view`flex flex-col w-[200px] shrink-0 h-full pt-[7px]`;
// The panels (owner, T150: "let's try to have the list and the details be two different panels
// instead of one segmented panel"): by default two cards, the task list's 300 pt wide and the
// details', with the window's 8 pt between them (the list card's end inset, as round the card);
// `panels="one"` keeps the single card with a line between the two, for the canvas's compare.
const ListColumn = tiwi.view`flex flex-col w-[308px] shrink-0 h-full`;
const Split = tiwi.view`flex flex-row w-full grow min-h-0`;
const ListPane = tiwi.view`flex flex-col shrink-0 h-full pt-1 ${{ panels: { one: "w-[300px] border-r border-line-0", two: "w-full" } }}`;
const Main = tiwi.view`flex flex-col grow min-w-0 h-full`;
const Empty = tiwi.view`flex flex-col grow w-full items-center justify-center gap-1 px-8`;
const EmptyTitle = tiwi.text`text-sm font-semibold text-tertiary`;
const EmptyText = tiwi.text`text-xs text-tertiary whitespace-normal text-center`;
const SearchBox = tiwi.view`w-[180px] shrink`;
const Column = tiwi.view`flex flex-col w-full h-full bg-chrome`;
// The real window's toolbar strip and content card. The window frame (WindowFrame) draws a frame
// of a fixed size, with its own controls, for previews; it has no form that fills a window the
// platform draws, and its unified layout (which WindowContent reads) cannot be set without it. So
// the app gives the strip the unified bar as it is (its controls' height and the toolbar inset
// above and below, barMetrics; on the chrome tone, no line; the platform's title bar holds the
// window's controls; the height set in TasksView) and the card WindowContent's look in the
// unified layout, copied from Window.tsx (a gap, in T128's log: a layout provider, or a frame that
// fills a platform window, would let this go).
const Strip = tiwi.view`flex flex-row items-center shrink-0 ps-3`;
const Card = tiwi.view`flex flex-col grow min-w-0 min-h-0 me-2 mb-2 rounded-window-card corner-continuous bg-surface-1 overflow-hidden ring-[0.5px] ring-line-1`;

const FILTERS: { value: Filter; label: string }[] = [
  { value: "all", label: strings.all },
  { value: "in-progress", label: strings.inProgress },
  { value: "queued", label: strings.queued },
  { value: "done", label: strings.done },
];

/** The file first selected among rows (already in the list's order): the first task as drawn,
 *  below the files that need attention; the first row if every file needs attention. */
export function firstSelection(rows: readonly ListRow[]): string | null {
  return (rows.find((r) => r.error == null) ?? rows[0])?.file ?? null;
}

function toolbarOf(s: State, testID: string) {
  return (
    <Toolbar label={strings.appName} testID={`${testID}-toolbar`}>
      <ToolbarTitle title={strings.appName} subtitle={strings.count(s.total)} testID={`${testID}-title`} />
      <ToolbarSpace />
      <SegmentedControl label={strings.show} value={s.filter} onChange={s.setFilter} options={FILTERS} testID={`${testID}-filter`} />
      {/* A task needs an area: without a list of areas there is nothing to choose from. */}
      <IconButton icon={squarePen} label={strings.newTask} disabled={!s.areas.length} onPress={() => s.setNewOpen(true)} testID={`${testID}-new`} />
      <SearchBox role="none"><SearchField variant="light" value={s.search} onChange={s.setSearch} testID={`${testID}-search`} /></SearchBox>
    </Toolbar>
  );
}

function useTasks({ folder, initialView, start, initialSearch = "", initialFilter = "all", initialNewTask = false }: TasksProps) {
  const [newOpen, setNewOpen] = useState(initialNewTask);
  const [search, setSearch] = useState(initialSearch);
  const [filter, setFilter] = useState<Filter>(initialFilter);
  const counts = useLiveQuery<{ id: number; waiting: number; total: number }>(
    `SELECT 0 AS id, * FROM (${COUNTS_SQL})`, [folder, folder], ["task-counts", "tasks"])[0] ?? { id: 0, waiting: 0, total: 0 };
  const areas = useLiveQuery<AreaRow>(AREAS_SQL, [folder], ["areas", "tasks"]);
  // The list shown: fixed at the start (the inbox if something waits, else all tasks), then the
  // sidebar's selection.
  const [chosenView, setChosenView] = useState<View | undefined>(initialView);
  const view: View = chosenView ?? (counts.waiting > 0 ? "inbox" : "all");
  if (chosenView === undefined) setChosenView(view);
  const pattern = containsPattern(search);
  const q = listQuery(folder, view, filter, search, pattern);
  const rows = useLiveQuery<ListRow>(q.sql, q.params, ["tasks", "areas"]);
  // Every file of the folder, so a task stays shown when it leaves the list (answered in the
  // inbox, or reached by its parent link from another list).
  const files = useLiveQuery<{ id: number; file: string; tid: string | null }>(
    "SELECT id, file, tid FROM tasks WHERE folder = ?", [folder], ["task-files", "tasks"]);

  // The selection is a file; if the file goes, a file with the same task id takes its place (a
  // task renamed), else nothing is selected.
  const [chosen, setChosen] = useState<{ file: string | null; tid: string | null } | undefined>(() =>
    start !== undefined ? { file: start, tid: null } : undefined);
  const shown = useMemo(() => {
    const c = chosen ?? { file: firstSelection(rows), tid: null };
    if (c.file == null) return null;
    if (files.some((r) => r.file === c.file)) return c.file;
    const same = c.tid != null ? files.find((r) => r.tid === c.tid) : undefined;
    return same?.file ?? null;
  }, [chosen, rows, files]);
  // The task id of each file, kept for a rename.
  const tidOf = useRef(new Map<string, string | null>());
  for (const r of files) tidOf.current.set(r.file, r.tid);
  const select = (file: string) => setChosen({ file, tid: tidOf.current.get(file) ?? null });
  // The first selection is fixed once there is one, so a new task does not take it.
  if (chosen === undefined && shown != null) setChosen({ file: shown, tid: tidOf.current.get(shown) ?? null });
  // Another list: its first task is selected.
  const setView = (v: View) => {
    if (v === view) return;
    setChosenView(v);
    setChosen(undefined);
  };

  // A new task is in: its area's list (unless All Tasks is shown), with it selected.
  const openNew = (file: string, area: string) => {
    setNewOpen(false);
    if (view !== "all") setChosenView(`area:${area}`);
    setChosen({ file, tid: tidOf.current.get(file) ?? null });
  };

  return { search, setSearch, filter, setFilter, rows, files, total: counts.total, waiting: counts.waiting, areas, view, setView, shown, select,
    newOpen, setNewOpen, openNew };
}

type State = ReturnType<typeof useTasks>;

function sectionsOf(s: State): SidebarSection[] {
  const lists: SidebarSection[] = [
    {
      id: "lists",
      items: [
        { id: "inbox", label: strings.inbox, icon: inbox, badge: s.waiting || undefined },
        { id: "all", label: strings.allTasks, icon: listTodo },
      ],
    },
    {
      id: "areas",
      title: strings.areas,
      items: s.areas.map((a) => ({ id: `area:${a.aid}`, label: a.name, icon: folderIcon, badge: a.open || undefined })),
    },
  ];
  // A folder with no list of areas (no areas.md): no Areas section.
  return s.areas.length ? lists : lists.slice(0, 1);
}

export type Panels = "one" | "two";

export function TasksView(props: TasksProps) {
  const { folder, now, offset = 0, testID = "tasks" } = props;
  const s = useTasks(props);
  // As WindowFrame sets its bar for its default toolbar size (large).
  const bar = barMetrics(useMetrics("large").height);
  return (
    <Column role="none">
      <Strip role="none" style={{ h: bar.height, pr: TOOLBAR_INSET }}>{toolbarOf(s, testID)}</Strip>
      <TasksBody s={s} folder={folder} now={now} offset={offset} onAnswer={props.onAnswer} onCreate={props.onCreate} testID={testID}
        panels={props.panels ?? "two"} card={(c, id) => <Card role="none" testID={id}>{c}</Card>} />
    </Column>
  );
}

function TasksBody({ s, folder, now, offset, onAnswer, onCreate, testID, panels, card }: {
  s: State; folder: string; now: Date; offset: number; onAnswer?: Answerer; onCreate?: Creator; testID: string; panels: Panels;
  /** A content card, round the task list or the details (or both, in one panel). */
  card: (children: ReactNode, testID: string) => ReactNode;
}) {
  const empty = s.total === 0;
  const sections = useMemo(() => sectionsOf(s), [s.waiting, s.areas]);
  const listEmpty = empty ? "" : s.search ? strings.noMatches : s.view === "inbox" ? strings.inboxEmpty : strings.noTasks;
  // The task list, then the details: in their own cards, or both in one card.
  const list = (
    <ListPane role="none" $panels={panels}>
      <TaskList
        rows={s.rows}
        selected={s.shown}
        onSelect={s.select}
        now={now}
        offset={offset}
        emptyText={listEmpty}
        grouped={s.view !== "inbox"}
        testID={`${testID}-list`}
      />
    </ListPane>
  );
  const details = (
    <Main role="none">
      {empty ? (
        <Empty role="status" testID={`${testID}-empty`}>
          <EmptyTitle>{strings.noTasks}</EmptyTitle>
          <EmptyText>{strings.noTasksDetail}</EmptyText>
        </Empty>
      ) : s.shown == null ? (
        <Empty role="status" testID={`${testID}-none`}><EmptyTitle>{strings.noSelection}</EmptyTitle></Empty>
      ) : (
        /* The details reach the card's rounded corners at its end: the scroll bar keeps clear
           of them (scroll-bar-inset-y-[1.5px], as the table in the card; Window.tsx). */
        <scroll key={s.shown} className="grow min-h-0 w-full scroll-bar-inset-y-[1.5px]" testID={`${testID}-details-scroll`}>
          <Details folder={folder} file={s.shown} now={now} offset={offset} onSelect={s.select} onAnswer={onAnswer} testID={`${testID}-details`} />
        </scroll>
      )}
    </Main>
  );
  return (
    <Body role="none">
      <Lists role="none">
        <Sidebar label={strings.sidebar} sections={sections} selected={s.view} onSelect={(id) => s.setView(id as View)} testID={`${testID}-sidebar`} />
      </Lists>
      {panels === "two" ? (
        <>
          <ListColumn role="none">{card(list, `${testID}-list-panel`)}</ListColumn>
          {card(details, `${testID}-content`)}
        </>
      ) : card(<Split role="none">{list}{details}</Split>, `${testID}-content`)}
      {s.newOpen ? (
        <NewTaskDialog areas={s.areas} area={s.view.startsWith("area:") ? s.view.slice("area:".length) : null} files={s.files}
          onCreate={onCreate} onDone={s.openNew} onCancel={() => s.setNewOpen(false)} testID={`${testID}-new-task`} />
      ) : null}
    </Body>
  );
}

/** The app in the drawn window frame, at a size: the canvas's entries. */
export function TasksWindow({ width = 1100, height = 640, active = true, ...props }: TasksProps & { width?: number; height?: number; active?: boolean }) {
  const testID = props.testID ?? "tasks";
  const s = useTasks(props);
  return (
    <WindowFrame title={strings.appName} active={active} width={width} height={height} testID={testID} layout="unified"
      toolbar={toolbarOf(s, testID)}>
      <TasksBody s={s} folder={props.folder} now={props.now} offset={props.offset ?? 0} onAnswer={props.onAnswer} onCreate={props.onCreate} testID={testID}
        panels={props.panels ?? "two"} card={(c, id) => <WindowContent testID={id}>{c}</WindowContent>} />
    </WindowFrame>
  );
}
