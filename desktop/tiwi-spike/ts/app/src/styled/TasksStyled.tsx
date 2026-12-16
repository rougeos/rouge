// app/src/Tasks.tsx rewritten with styled components. Same behaviour, same test ids, same
// rendering; the inline-class version stays in Tasks.tsx for comparison.
import { memo, useEffect, useState } from "react";
import { tiwi } from "tiwi-rune";
import { useLiveQuery } from "live-query";
import { addTask, deleteTask, saveTask, toggleTask, type Task } from "../db";
import { Body, Button, Card, Field, Muted } from "./uiStyled";

const FILTERS = { all: "", open: "WHERE done = 0", done: "WHERE done = 1" } as const;

//
// Style.
//

const Row = tiwi.view`
  flex items-center gap-2.5 h-9 px-2 rounded-lg
  hover:bg-raised
  enter-slide-up exit-fade

  ${{ isSelected: "bg-accent-soft hover:bg-accent-soft" }}
`;

const Check = tiwi.view`
  flex items-center justify-center size-4.5 rounded-md border
  transition duration-200
  border-line bg-surface

  ${{ isDone: "bg-accent border-accent" }}
`;

const CheckMark = tiwi.text`text-[11px] font-bold text-white`;

const RowTitle = tiwi(Body)`
  grow truncate

  ${{ isDone: "text-muted" }}
`;

const NotesInput = tiwi.input`
  min-h-28 px-3 py-2 rounded-lg bg-canvas border border-line
  text-sm text-ink
`;

const Columns = tiwi.view`flex gap-4 grow min-h-0`;
const Bar = tiwi.view`flex gap-2 ${{ isCentered: "items-center" }}`;
const Filters = tiwi.view`flex gap-1 items-center`;

const FilterTab = tiwi.view`
  px-2.5 py-1 rounded-md hover:bg-raised

  ${{ isActive: "bg-raised" }}
`;

const Small = tiwi.text`text-xs text-ink ${{ tone: { muted: "text-muted ml-2" } }}`;
const List = tiwi.scroll`grow min-h-0`;

//
// Components.
//

// Rows keep their identity while unchanged (live-query), so memo skips all but the changed row.
const TaskRow = memo(function TaskRow({ task, selected, onSelect }: { task: Task; selected: boolean; onSelect: (id: number) => void }) {
  (globalThis as any).__taskRowRenders = ((globalThis as any).__taskRowRenders ?? 0) + 1;
  return (
    <Row testID={`task-${task.id}`} role="listitem" aria-label={task.title} onPress={() => onSelect(task.id)} layout
      $isSelected={selected}>
      <Check testID={`check-${task.id}`} role="checkbox" aria-label={`Done: ${task.title}`} aria-checked={!!task.done}
        onPress={() => toggleTask(task)} $isDone={!!task.done}>
        {task.done ? <CheckMark>✓</CheckMark> : null}
      </Check>
      <RowTitle $isDone={!!task.done}>{task.title}</RowTitle>
    </Row>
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
      <NotesInput testID="draft-notes" aria-label="Notes" multiline value={notes} onChangeText={setNotes} placeholder="Notes" />
      <Bar>
        <Button testID="save" label="Save" variant="primary" onPress={save} />
        <Button testID="delete" label="Delete" variant="danger" onPress={() => deleteTask(task.id)} />
      </Bar>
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
    <Columns>
      <Card className="w-96 min-h-0">
        <Bar>
          <Field testID="task-new" label="New task" placeholder="New task, Enter to add" value={draft} onChangeText={setDraft} onSubmit={add} className="grow" />
          <Button testID="task-add" label="Add" variant="primary" onPress={add} />
        </Bar>
        <Filters>
          {(Object.keys(FILTERS) as (keyof typeof FILTERS)[]).map((f) => (
            <FilterTab key={f} testID={`filter-${f}`} role="tab" aria-checked={filter === f} onPress={() => setFilter(f)} $isActive={filter === f}>
              <Small>{f}</Small>
            </FilterTab>
          ))}
          <Small testID="open-count" role="status" $tone="muted">{`${open} open`}</Small>
        </Filters>
        <List role="list" testID="task-list">
          {tasks.map((t) => <TaskRow key={t.id} task={t} selected={t.id === selected} onSelect={setSelected} />)}
        </List>
      </Card>
      {sel ? <Detail key={sel.id} task={sel} /> : <Muted>Select a task to edit it.</Muted>}
    </Columns>
  );
}
