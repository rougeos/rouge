// Creating a task from New Task (newTaskDialog.tsx). The task is created by the writer the
// app's root gives (tools/task new in the app; the canvas has one that refuses), which answers
// with the new task's id; nothing is shown ahead of the file: the dialog is busy from the press
// until the folder has a file with that id (`arrived`), or until the writer fails, with its
// one-line reason. A controller (kit/docs/app-structure.md).
import { useRef, useState } from "react";
import { controller } from "@rouge-kit/react";
import type { Creator, NewTask } from "./folder.ts";
import type { TaskFile } from "./useTaskFolder.ts";

export interface NewTaskController {
  /** There is a writer: without one the dialog cannot create. */
  readonly canCreate: boolean;
  /** From the press until the new file is in, or the writer failed. */
  readonly isBusy: boolean;
  /** The new task's file, once the folder has it. */
  readonly arrived: string | undefined;
  /** Why the last attempt failed, as the writer said it. */
  readonly error: string | undefined;
  readonly create: (task: NewTask) => void;
}

export const useNewTask = controller(function useNewTask(files: readonly TaskFile[], onCreate: Creator | undefined): NewTaskController {
  // Running: the writer has not answered yet; then the id it gave, until the file is in.
  const [isRunning, setRunning] = useState(false);
  const [waitFor, setWaitFor] = useState<string | undefined>(undefined);
  const [error, setError] = useState<string | undefined>(undefined);
  const isBusy = isRunning || waitFor !== undefined;
  // Return in the title field and the dialog's default button may both press Create in one tick.
  const sent = useRef(false);
  const arrived = waitFor !== undefined ? files.find((f) => f.tid === waitFor)?.file : undefined;

  const create = (task: NewTask) => {
    if (isBusy || sent.current || !onCreate) {
      return;
    }
    sent.current = true;
    setError(undefined);
    setRunning(true);
    onCreate(task).then(
      (tid) => {
        setRunning(false);
        setWaitFor(tid);
      },
      (e: unknown) => {
        sent.current = false;
        setRunning(false);
        setError(e instanceof Error ? e.message : String(e));
      },
    );
  };

  return { canCreate: !!onCreate, isBusy, arrived, error, create };
});
