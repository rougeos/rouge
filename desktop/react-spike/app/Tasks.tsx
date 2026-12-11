import { memo, useEffect, useRef, useState } from "react";
import { from, sql } from "../src/db/schema.ts";
import { useLiveQuery } from "../src/db/live.ts";
import { tasks, type Task } from "./schema.ts";
import { addTask, deleteTask, renameTask, setUi, toggleTask, useUi } from "./model.ts";

type Filter = "all" | "open" | "done";

export function Tasks() {
  // UI state in a table: the filter survives restarts and is visible to other readers.
  const filter = useUi<Filter>("tasks.filter", "all");
  let q = from(tasks).orderBy("position");
  if (filter !== "all") q = q.where("done", "=", filter === "done");
  const rows = useLiveQuery(q.build());
  const [counts] = useLiveQuery(
    sql<{ open: number; done: number }>(
      "SELECT COALESCE(SUM(done = 0), 0) AS open, COALESCE(SUM(done = 1), 0) AS done FROM tasks",
      [],
      ["tasks"],
    ),
  );
  // Fast-changing input stays in component state.
  const [draft, setDraft] = useState("");

  const submit = () => {
    const title = draft.trim();
    if (!title) return;
    addTask(title);
    setDraft("");
  };

  return (
    <div className="card grow">
      <h2>Tasks</h2>
      <div className="row">
        <input
          id="task-new"
          className="field grow"
          placeholder="New task…"
          value={draft}
          onChange={(e) => setDraft(e.target.value ?? "")}
          onKeyDown={(e) => e.key === "Enter" && submit()}
        />
        <button id="task-add" className="primary" onClick={submit}>
          Add
        </button>
      </div>
      <div className="row tabs small">
        {(["all", "open", "done"] as const).map((f) => (
          <button key={f} id={`task-filter-${f}`} className={f === filter ? "chip on" : "chip"} onClick={() => setUi("tasks.filter", f)}>
            {f}
          </button>
        ))}
        <span className="muted grow right">
          {counts?.open ?? 0} open · {counts?.done ?? 0} done
        </span>
      </div>
      <div className="scroll" id="task-list">
        {rows.map((t) => (
          <TaskRow key={t.id} task={t} />
        ))}
      </div>
    </div>
  );
}

const TaskRow = memo(function TaskRow({ task }: { task: Task }) {
  const renders = useRef(0);
  renders.current += 1;
  const [editing, setEditing] = useState(false);
  return (
    <div className={task.done ? "task done" : "task"} id={`task-${task.id}`}>
      <button id={`task-${task.id}-toggle`} className="check" onClick={() => toggleTask(task.id, !task.done)}>
        {task.done ? "✓" : ""}
      </button>
      {editing ? (
        <TitleEditor task={task} onDone={() => setEditing(false)} />
      ) : (
        <span className="title grow" id={`task-${task.id}-title`} onDoubleClick={() => setEditing(true)}>
          {task.title}
        </span>
      )}
      <span className="badge" title="renders of this row">
        r{renders.current}
      </span>
      <button id={`task-${task.id}-edit`} className="ghost" onClick={() => setEditing((e) => !e)}>
        {editing ? "Done" : "Edit"}
      </button>
      <button id={`task-${task.id}-delete`} className="ghost danger" onClick={() => deleteTask(task.id)}>
        Delete
      </button>
    </div>
  );
});

/** Seeded from the row once; saved back with a short delay while typing. */
function TitleEditor({ task, onDone }: { task: Task; onDone: () => void }) {
  const [text, setText] = useState(task.title);
  useEffect(() => {
    if (text === task.title) return;
    const t = setTimeout(() => renameTask(task.id, text), 300);
    return () => clearTimeout(t);
  }, [text]);
  return (
    <input
      id={`task-${task.id}-input`}
      className="field grow"
      value={text}
      autoFocus
      onChange={(e) => setText(e.target.value ?? "")}
      onKeyDown={(e) => {
        if (e.key === "Enter") {
          renameTask(task.id, text);
          onDone();
        }
      }}
    />
  );
}
