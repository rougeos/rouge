// The list's rows, for the window (tasks-state.ts): the tasks of a view of the folder (the inbox,
// all tasks or an area), under a status filter and a search, in the order they are drawn. A
// controller (kit/docs/app-structure.md): a live query on the app's database (store.ts).
import { useLiveQuery } from "@rouge-kit/live-query";
import { controller } from "@rouge-kit/react";
import { containsPattern } from "./format.ts";
import { listQuery, type Filter, type ListRow, type View } from "./store.ts";

export interface TaskListController {
  readonly rows: readonly ListRow[];
}

export const useTaskList = controller(function useTaskList(folder: string, view: View, filter: Filter, search: string): TaskListController {
  const q = listQuery(folder, view, filter, search, containsPattern(search));
  return { rows: useLiveQuery<ListRow>(q.sql, q.params, ["tasks", "areas"]) };
});
