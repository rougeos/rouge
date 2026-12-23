// The Tasks window's state (tasksView.tsx, tasksWindow.tsx): the list shown, the filter, the
// search, the selection, the day of reports shown and New Task's being open. This is the window's UI logic, not a
// controller: what it shows of the folder comes from the controllers useTaskFolder,
// useTaskList and useReports (kit/docs/app-structure.md), so a canvas entry can fake them and keep all of this.
import type { SidebarSection } from "@rouge-kit/components";
import { folder as folderIcon, inbox, listTodo, newspaper } from "@rouge-kit/icons";
import { useMemo, useRef, useState } from "react";
import type { Filter, ListRow, View } from "./store.ts";
import { t } from "@rouge-kit/intl";
import type { TasksProps } from "./tasksView.tsx";
import { useTaskFolder } from "./useTaskFolder.ts";
import { useTaskList } from "./useTaskList.ts";
import { useReports } from "./useReports.ts";

export type Panels = "one" | "two";
/** Previews only, the design round's compare (T539, under trial): the sidebar with its scroll
 *  fade and its first row level with the task list's (`aligned`, the default), with the fade and
 *  its rows on the card's top line (`line`), with its first row just below the fade at rest
 *  (`clear`), or as before, without the fade (`today`). */
export type SidebarTrial = "aligned" | "line" | "clear" | "today";

/** The file first selected among rows (already in the list's order): the first task as drawn,
 *  below the files that need attention; the first row if every file needs attention. */
export function firstSelection(rows: readonly ListRow[]): string | null {
  return (rows.find((r) => r.error == null) ?? rows[0])?.file ?? null;
}

export function useTasks(props: TasksProps) {
  const { folder, initialView, start, initialDay, initialReportArea, initialSearch = "", initialFilter = "all", isNewTaskInitiallyOpen = false } = props;
  const [isNewOpen, setNewOpen] = useState(isNewTaskInitiallyOpen);
  const [search, setSearch] = useState(initialSearch);
  const [filter, setFilter] = useState<Filter>(initialFilter);
  const { waiting, total, areas, files } = useTaskFolder(folder);
  // The list shown: fixed at the start (the inbox if something waits, else all tasks), then the
  // sidebar's selection.
  const [chosenView, setChosenView] = useState<View | undefined>(initialView);
  const view: View = chosenView ?? (waiting > 0 ? "inbox" : "all");
  if (chosenView === undefined) setChosenView(view);
  const { rows } = useTaskList(folder, view, filter, search);
  const { days } = useReports(folder);

  // The day of reports shown: the one chosen while it has reports, else the newest.
  const [chosenDay, setChosenDay] = useState<string | undefined>(initialDay);
  const day = days.some((d) => d.day === chosenDay) ? chosenDay : days[0]?.day;
  // The area whose report is shown: kept from one day to the next.
  const [reportArea, setReportArea] = useState<string | undefined>(initialReportArea);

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

  // A task named in a report: All Tasks, with it selected.
  const openTask = (tid: string) => {
    const file = files.find((r) => r.tid === tid)?.file;
    if (file == null) return;
    setChosenView("all");
    setChosen({ file, tid });
  };

  // A new task is in: its area's list (unless All Tasks is shown), with it selected.
  const openNew = (file: string, area: string) => {
    setNewOpen(false);
    if (view !== "all") setChosenView(`area:${area}`);
    setChosen({ file, tid: tidOf.current.get(file) ?? null });
  };

  return { search, setSearch, filter, setFilter, rows, files, total, waiting, areas, view, setView, shown, select,
    days, day, setDay: setChosenDay, reportArea, setReportArea, openTask, isNewOpen, setNewOpen, openNew };
}

export type TasksState = ReturnType<typeof useTasks>;

/** The sidebar's lists: the inbox, all tasks and the reports, then one per area. */
export function sectionsOf(s: TasksState): SidebarSection[] {
  const lists: SidebarSection[] = [
    {
      id: "lists",
      items: [
        { id: "inbox", label: t`Inbox`, icon: inbox, badge: s.waiting || undefined },
        { id: "all", label: t`All Tasks`, icon: listTodo },
        { id: "reports", label: t`Reports`, icon: newspaper },
      ],
    },
    {
      id: "areas",
      title: t`Areas`,
      items: s.areas.map((a) => ({ id: `area:${a.aid}`, label: a.name, icon: folderIcon, badge: a.open || undefined })),
    },
  ];
  // A folder with no list of areas (no areas.md): no Areas section.
  return s.areas.length ? lists : lists.slice(0, 1);
}
