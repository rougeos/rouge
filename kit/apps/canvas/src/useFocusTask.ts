// The task a focused canvas is showing (focusCanvas.tsx): its file in the board's folder, read at
// once and again whenever the folder changes (tools/task replaces a file by renaming it into place,
// which changes the folder), with a re-read every two seconds as a safety net. A file caught
// half written keeps what was read before. A controller (kit/docs/app-structure.md).
import { readdirSync, readFileSync, watch, type FSWatcher } from "node:fs";
import { join } from "node:path";
import { useEffect, useState } from "react";
import { controller } from "@rouge-kit/react";
import { parseTask } from "../../../../tools/tasks/src/parse.ts";

export interface FocusTask {
  readonly tid: string;
  readonly title: string;
  /** The body after the block of fields: what the thread is read from. */
  readonly body: string;
  readonly isDone: boolean;
}

export interface FocusTaskController {
  /** None while the file cannot be found or read. */
  readonly task: FocusTask | undefined;
}

function read(folder: string, tid: string): FocusTask | undefined {
  try {
    const name = readdirSync(folder).find((f) => f === `${tid}.md` || f.startsWith(`${tid}-`) && f.endsWith(".md"));
    if (!name) {
      return undefined;
    }
    const p = parseTask(name, readFileSync(join(folder, name), "utf8"));
    return p.ok ? { tid: p.task.id, title: p.task.title, body: p.task.body, isDone: p.task.status === "done" } : undefined;
  } catch {
    return undefined;
  }
}

export const useFocusTask = controller(function useFocusTask(folder: string, tid: string): FocusTaskController {
  const [task, setTask] = useState<FocusTask | undefined>(() => read(folder, tid));
  useEffect(() => {
    const again = () => {
      const next = read(folder, tid);
      // A file caught half written does not parse: keep what was read before.
      if (next) {
        setTask((t) => (t && t.body === next.body && t.title === next.title && t.isDone === next.isDone ? t : next));
      }
    };
    let watcher: FSWatcher | undefined;
    try {
      watcher = watch(folder, () => again());
    } catch {
      watcher = undefined;
    }
    const timer = setInterval(again, 2000);
    again();
    return () => {
      watcher?.close();
      clearInterval(timer);
    };
  }, [folder, tid]);
  return { task };
});
