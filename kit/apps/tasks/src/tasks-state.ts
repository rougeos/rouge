// The Tasks app's state (tasksView.tsx, tasksWindow.tsx): the list shown, the filter, the search,
// the selection, read from the folder through live queries (store.ts).
import { useLiveQuery } from "@rouge-kit/live-query";
import type { SidebarSection } from "@rouge-kit/components";
import { folder as folderIcon, inbox, listTodo } from "@rouge-kit/icons";
import { useMemo, useRef, useState } from "react";
import { containsPattern } from "./format.ts";
import { AREAS_SQL, COUNTS_SQL, listQuery, type AreaRow, type Filter, type ListRow, type View } from "./store.ts";
import { strings } from "./strings.ts";
import type { TasksProps } from "./tasksView.tsx";

export type Panels = "one" | "two";

/** The file first selected among rows (already in the list's order): the first task as drawn,
 *  below the files that need attention; the first row if every file needs attention. */
export function firstSelection(rows: readonly ListRow[]): string | null {
  return (rows.find((r) => r.error == null) ?? rows[0])?.file ?? null;
}

export function useTasks(props: TasksProps) {
  const { folder, initialView, start, initialSearch = "", initialFilter = "all", isNewTaskInitiallyOpen = false } = props;
  const [isNewOpen, setNewOpen] = useState(isNewTaskInitiallyOpen);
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
    isNewOpen, setNewOpen, openNew };
}

export type TasksState = ReturnType<typeof useTasks>;

/** The sidebar's lists: the inbox and all tasks, then one per area. */
export function sectionsOf(s: TasksState): SidebarSection[] {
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
