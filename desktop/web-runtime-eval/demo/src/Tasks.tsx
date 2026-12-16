import { memo, useEffect, useState } from "react";
import { addTask, deleteTask, saveTask, toggleTask, useLive, type Filter, type Task } from "./data";
import { Button, Card, Field, cn } from "./ui";

const FILTERS: Filter[] = ["all", "open", "done"];

// All 1,000 rows are in the DOM (not virtualised), as in the kit demo; memo skips unchanged rows.
const TaskRow = memo(function TaskRow({ task, selected, onSelect }: { task: Task; selected: boolean; onSelect: (id: number) => void }) {
  return (
    <li
      data-testid={`task-${task.id}`}
      aria-label={task.title}
      onClick={() => onSelect(task.id)}
      className={cn("flex items-center gap-2.5 h-9 px-2 rounded-lg enter-slide-up", selected ? "bg-accent-soft" : "hover:bg-raised")}
    >
      <input
        type="checkbox"
        data-testid={`check-${task.id}`}
        aria-label={`Done: ${task.title}`}
        checked={!!task.done}
        onChange={() => toggleTask(task)}
        onClick={(e) => e.stopPropagation()}
        className="size-4.5 accent-accent"
      />
      <span className={cn("text-sm grow truncate", task.done ? "text-muted" : "text-ink")}>{task.title}</span>
    </li>
  );
});

function Detail({ task }: { task: Task }) {
  const [title, setTitle] = useState(task.title);
  const [notes, setNotes] = useState(task.notes);
  useEffect(() => { setTitle(task.title); setNotes(task.notes); }, [task.id]);
  const save = () => saveTask(task.id, title, notes);
  return (
    <Card title="EDIT" className="w-80">
      <Field testID="draft-title" label="Title" value={title} onChangeText={setTitle} onSubmit={save} />
      <textarea data-testid="draft-notes" aria-label="Notes" value={notes} onChange={(e) => setNotes(e.target.value)} placeholder="Notes"
        className="min-h-28 px-3 py-2 rounded-lg bg-canvas border border-line text-sm text-ink outline-none" />
      <div className="flex gap-2">
        <Button testID="save" label="Save" variant="primary" onPress={save} />
        <Button testID="delete" label="Delete" variant="danger" onPress={() => deleteTask(task.id)} />
      </div>
    </Card>
  );
}

export function Tasks() {
  const [filter, setFilter] = useState<Filter>("all");
  const [draft, setDraft] = useState("");
  const [selected, setSelected] = useState<number | null>(null);
  const tasks = useLive<Task[]>("tasks", "tasks", [filter], []);
  const open = useLive<number>("tasks", "openCount", [], 0);
  const add = () => {
    if (draft.trim()) addTask(draft.trim());
    setDraft("");
  };
  const sel = tasks.find((t) => t.id === selected);
  return (
    <div className="flex gap-4 grow min-h-0">
      <Card className="w-96 min-h-0">
        <div className="flex gap-2">
          <Field testID="task-new" label="New task" placeholder="New task, Enter to add" value={draft} onChangeText={setDraft} onSubmit={add} className="grow" />
          <Button testID="task-add" label="Add" variant="primary" onPress={add} />
        </div>
        <div role="tablist" className="flex gap-1 items-center">
          {FILTERS.map((f) => (
            <button key={f} role="tab" data-testid={`filter-${f}`} aria-selected={filter === f} onClick={() => setFilter(f)}
              className={cn("px-2.5 py-1 rounded-md text-xs text-ink", filter === f ? "bg-raised" : "hover:bg-raised")}>
              {f}
            </button>
          ))}
          <span data-testid="open-count" role="status" className="text-xs text-muted ml-2">{`${open} open`}</span>
        </div>
        <ul data-testid="task-list" className="grow min-h-0 overflow-auto m-0 p-0 list-none">
          {tasks.map((t) => <TaskRow key={t.id} task={t} selected={t.id === selected} onSelect={setSelected} />)}
        </ul>
      </Card>
      {sel ? <Detail key={sel.id} task={sel} /> : <span className="text-sm text-muted">Select a task to edit it.</span>}
    </div>
  );
}
