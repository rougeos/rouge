// The folder as a whole, for the window (tasks-state.ts): how many tasks wait on the owner and
// how many files there are, the folder's areas with their open tasks, and every file with its
// task id. A controller (kit/docs/app-structure.md): live queries on the app's database
// (store.ts), which the app fills from the folder (folder.ts) and the canvas from its fixture.
import { useLiveQuery } from "@rouge-kit/live-query";
import { controller } from "@rouge-kit/react";
import { AREAS_SQL, COUNTS_SQL, type AreaRow } from "./store.ts";

/** A file of the folder and the task id it holds (null when it cannot be read). */
export interface TaskFile {
  readonly id: number;
  readonly file: string;
  readonly tid: string | null;
}

export interface TaskFolderController {
  /** The tasks waiting on the owner (the inbox). */
  readonly waiting: number;
  /** Every file, those that cannot be read included. */
  readonly total: number;
  readonly areas: readonly AreaRow[];
  readonly files: readonly TaskFile[];
}

export const useTaskFolder = controller(function useTaskFolder(folder: string): TaskFolderController {
  const counts = useLiveQuery<{ id: number; waiting: number; total: number }>(
    `SELECT 0 AS id, * FROM (${COUNTS_SQL})`, [folder, folder], ["task-counts", "tasks"])[0] ?? { id: 0, waiting: 0, total: 0 };
  const areas = useLiveQuery<AreaRow>(AREAS_SQL, [folder], ["areas", "tasks"]);
  // Every file of the folder, so a task stays shown when it leaves the list (answered in the
  // inbox, or reached by its parent link from another list).
  const files = useLiveQuery<TaskFile>("SELECT id, file, tid FROM tasks WHERE folder = ?", [folder], ["task-files", "tasks"]);
  return { waiting: counts.waiting, total: counts.total, areas, files };
});
