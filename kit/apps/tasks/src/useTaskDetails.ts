// The selected task, for the details (details.tsx): its row, the task it is part of (by its
// parent link), and its area from the folder's list. A controller (kit/docs/app-structure.md):
// live queries on the app's database (store.ts).
import { useLiveQuery } from "@rouge-kit/live-query";
import { controller } from "@rouge-kit/react";
import { AREA_SQL, BY_ID_SQL, DETAIL_SQL, type AreaRow, type DetailRow } from "./store.ts";

export interface TaskDetailsController {
  /** None while the file is not in the database (it went, or the selection is stale). */
  readonly task: DetailRow | undefined;
  /** The task its parent link names, when the folder has it and can read it. */
  readonly parent: { readonly id: number; readonly file: string; readonly title: string } | undefined;
  /** Its area in the folder's list of areas, when the list has it. */
  readonly area: AreaRow | undefined;
}

export const useTaskDetails = controller(function useTaskDetails(folder: string, file: string): TaskDetailsController {
  // Its own identity space for rows ("task-detail"), so the list's rows keep theirs (live-query
  // keeps a row's object by the first table named and its id).
  const task = useLiveQuery<DetailRow>(DETAIL_SQL, [folder, file], ["task-detail", "tasks"])[0];
  const parent = useLiveQuery<{ id: number; file: string; title: string }>(BY_ID_SQL, [folder, task?.parent ?? ""], ["task-parent", "tasks"])[0];
  const area = useLiveQuery<AreaRow>(AREA_SQL, [folder, task?.area ?? ""], ["task-area", "areas"])[0];
  return { task, parent, area };
});
