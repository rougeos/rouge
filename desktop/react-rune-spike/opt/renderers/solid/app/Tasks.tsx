// app/src/Tasks.tsx in Solid: the task list on a live query (toggle, add, select, edit). No memo:
// a row component runs once per row; a changed task updates only the bindings that read it.
import { createSignal, For, Show } from "solid-js";
import { addTask, deleteTask, saveTask, toggleTask, type Task } from "../../../../app/src/db";
import { liveQuery } from "../live";
import { Button, Card, Field } from "./ui";
import { cn } from "../../../../app/src/cn";

const FILTERS = { all: "", open: "WHERE done = 0", done: "WHERE done = 1" } as const;
const g = globalThis as any;

function TaskRow(props: { task: Task; selected: boolean; onSelect: (id: number) => void }) {
  g.__taskRowRenders = (g.__taskRowRenders ?? 0) + 1;
  return (
    <view
      testID={`task-${props.task.id}`}
      role="listitem"
      aria-label={props.task.title}
      onPress={() => props.onSelect(props.task.id)}
      layout
      className={cn("flex items-center gap-2.5 h-9 px-2 rounded-lg enter-slide-up exit-fade", props.selected ? "bg-accent-soft" : "hover:bg-raised")}
    >
      <view
        testID={`check-${props.task.id}`}
        role="checkbox"
        aria-label={`Done: ${props.task.title}`}
        aria-checked={!!props.task.done}
        onPress={() => toggleTask(props.task)}
        className={cn("flex items-center justify-center size-4.5 rounded-md border transition duration-200", props.task.done ? "bg-accent border-accent" : "border-line bg-surface")}
      >
        <Show when={props.task.done}><text className="text-[11px] font-bold text-white">✓</text></Show>
      </view>
      <text className={cn("text-sm grow truncate", props.task.done ? "text-muted" : "text-ink")}>{props.task.title}</text>
    </view>
  );
}

function Detail(props: { task: Task }) {
  const [title, setTitle] = createSignal(props.task.title);
  const [notes, setNotes] = createSignal(props.task.notes);
  const save = () => saveTask(props.task.id, title(), notes());
  return (
    <Card title="EDIT" className="w-80">
      <Field testID="draft-title" label="Title" value={title()} onChangeText={setTitle} onSubmit={save} />
      <input testID="draft-notes" aria-label="Notes" multiline value={notes()} onChangeText={setNotes} placeholder="Notes"
        className="min-h-28 px-3 py-2 rounded-lg bg-canvas border border-line text-sm text-ink" />
      <view className="flex gap-2">
        <Button testID="save" label="Save" variant="primary" onPress={save} />
        <Button testID="delete" label="Delete" variant="danger" onPress={() => deleteTask(props.task.id)} />
      </view>
    </Card>
  );
}

export function Tasks() {
  const [filter, setFilter] = createSignal<keyof typeof FILTERS>("all");
  const [draft, setDraft] = createSignal("");
  const [selected, setSelected] = createSignal<number | null>(null);
  const tasks = liveQuery<Task>(() => `SELECT id, title, notes, done FROM tasks ${FILTERS[filter()]} ORDER BY id`, [], ["tasks"]);
  const open = liveQuery<{ open: number }>("SELECT count(*) AS open FROM tasks WHERE done = 0", [], ["tasks"]);
  const add = () => {
    if (draft().trim()) addTask(draft().trim());
    setDraft("");
  };
  const sel = () => tasks.find((t) => t.id === selected());
  return (
    <view className="flex gap-4 grow min-h-0">
      <Card className="w-96 min-h-0">
        <view className="flex gap-2">
          <Field testID="task-new" label="New task" placeholder="New task, Enter to add" value={draft()} onChangeText={setDraft} onSubmit={add} className="grow" />
          <Button testID="task-add" label="Add" variant="primary" onPress={add} />
        </view>
        <view className="flex gap-1 items-center">
          <For each={Object.keys(FILTERS) as (keyof typeof FILTERS)[]}>{(f) => (
            <view testID={`filter-${f}`} role="tab" aria-checked={filter() === f} onPress={() => setFilter(f)}
              className={cn("px-2.5 py-1 rounded-md", filter() === f ? "bg-raised" : "hover:bg-raised")}>
              <text className="text-xs text-ink">{f}</text>
            </view>
          )}</For>
          <text testID="open-count" role="status" className="text-xs text-muted ml-2">{`${open[0]?.open ?? 0} open`}</text>
        </view>
        <scroll role="list" testID="task-list" className="grow min-h-0">
          <For each={tasks}>{(t) => <TaskRow task={t} selected={t.id === selected()} onSelect={setSelected} />}</For>
        </scroll>
      </Card>
      <Show when={sel()} keyed fallback={<text className="text-sm text-muted">Select a task to edit it.</text>}>
        {(t) => <Detail task={t} />}
      </Show>
    </view>
  );
}
