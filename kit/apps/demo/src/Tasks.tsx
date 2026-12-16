import { memo, useEffect, useState } from "react";
import { useLiveQuery } from "@rouge-kit/live-query";
import { addTask, deleteTask, saveTask, toggleTask, type Task } from "./db";
import { Button, Card, Field } from "./ui";
import { cn } from "./cn";

const FILTERS = { all: "", open: "WHERE done = 0", done: "WHERE done = 1" } as const;

// Rows keep their identity while unchanged (live-query), so memo skips all but the changed row.
const TaskRow = memo(function TaskRow({ task, selected, onSelect }: { task: Task; selected: boolean; onSelect: (id: number) => void }) {
  (globalThis as any).__taskRowRenders = ((globalThis as any).__taskRowRenders ?? 0) + 1;
  return (
    <view
      testID={`task-${task.id}`}
      role="listitem"
      aria-label={task.title}
      onPress={() => onSelect(task.id)}
      layout
      className={cn("flex items-center gap-2.5 h-9 px-2 rounded-lg enter-slide-up exit-fade", selected ? "bg-accent-soft" : "hover:bg-raised")}
    >
      <view
        testID={`check-${task.id}`}
        role="checkbox"
        aria-label={`Done: ${task.title}`}
        aria-checked={!!task.done}
        onPress={() => toggleTask(task)}
        className={cn("flex items-center justify-center size-4.5 rounded-md border transition duration-200", task.done ? "bg-accent border-accent" : "border-line bg-surface")}
      >
        {task.done ? <text className="text-[11px] font-bold text-white">✓</text> : null}
      </view>
      <text className={cn("text-sm grow truncate", task.done ? "text-muted" : "text-ink")}>{task.title}</text>
    </view>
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
      <input testID="draft-notes" aria-label="Notes" multiline value={notes} onChangeText={setNotes} placeholder="Notes"
        className="min-h-28 px-3 py-2 rounded-lg bg-canvas border border-line text-sm text-ink" />
      <view className="flex gap-2">
        <Button testID="save" label="Save" variant="primary" onPress={save} />
        <Button testID="delete" label="Delete" variant="danger" onPress={() => deleteTask(task.id)} />
      </view>
    </Card>
  );
}

export function Tasks() {
  const [filter, setFilter] = useState<keyof typeof FILTERS>("all");
  const [draft, setDraft] = useState("");
  const [selected, setSelected] = useState<number | null>(null);
  const tasks = useLiveQuery<Task>(`SELECT id, title, notes, done FROM tasks ${FILTERS[filter]} ORDER BY id`, [], ["tasks"]);
  const [{ open }] = useLiveQuery<{ open: number }>("SELECT count(*) AS open FROM tasks WHERE done = 0", [], ["tasks"]);
  const add = () => {
    if (draft.trim()) addTask(draft.trim());
    setDraft("");
  };
  const sel = tasks.find((t) => t.id === selected);
  return (
    <view className="flex gap-4 grow min-h-0">
      <Card className="w-96 min-h-0">
        <view className="flex gap-2">
          <Field testID="task-new" label="New task" placeholder="New task, Enter to add" value={draft} onChangeText={setDraft} onSubmit={add} className="grow" />
          <Button testID="task-add" label="Add" variant="primary" onPress={add} />
        </view>
        <view className="flex gap-1 items-center">
          {(Object.keys(FILTERS) as (keyof typeof FILTERS)[]).map((f) => (
            <view key={f} testID={`filter-${f}`} role="tab" aria-checked={filter === f} onPress={() => setFilter(f)}
              className={cn("px-2.5 py-1 rounded-md", filter === f ? "bg-raised" : "hover:bg-raised")}>
              <text className="text-xs text-ink">{f}</text>
            </view>
          ))}
          <text testID="open-count" role="status" className="text-xs text-muted ml-2">{`${open} open`}</text>
        </view>
        <scroll role="list" testID="task-list" className="grow min-h-0">
          {tasks.map((t) => <TaskRow key={t.id} task={t} selected={t.id === selected} onSelect={setSelected} />)}
        </scroll>
      </Card>
      {sel ? <Detail key={sel.id} task={sel} /> : <text className="text-sm text-muted">Select a task to edit it.</text>}
    </view>
  );
}
