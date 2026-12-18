// The tasks screen: a SQLite task list with live queries, a filter, and the selected task's editor.
import { memo, useEffect, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { useLiveQuery } from "@rouge-kit/live-query";
import { addTask, deleteTask, saveTask, toggleTask, type Task } from "./db";
import { Button } from "./button";
import { Card } from "./card";
import { Field } from "./field";
import { Row } from "./row";


//
// Constants.
//

const FILTERS = { all: "", open: "WHERE done = 0", done: "WHERE done = 1" } as const;

//
// Props.
//

interface TaskRowProps {
  readonly task: Task;
  readonly isSelected: boolean;
  readonly onSelect: (id: number) => void;
}

interface DetailProps {
  readonly task: Task;
}

//
// Style.
//

const RowBox = tiwi(Row)`
  items-center
  gap-2.5
  h-9
  px-2
  rounded-lg

  ${{
    state: {
      selected: "bg-accent-soft",
      idle: "",
    },
  }}
`;

const Check = tiwi(Row)`
  items-center
  justify-center
  size-4.5
  rounded-md
  border
  transition
  duration-200

  ${{
    state: {
      done: `
        bg-accent
        border-accent
      `,
      open: `
        border-line
        bg-surface
      `,
    },
  }}
`;

const CheckMark = tiwi.text`
  text-[11px]
  font-bold
  text-white
`;

const Title = tiwi.text`
  text-sm
  grow
  truncate

  ${{
    state: {
      done: "text-muted",
      open: "text-ink",
    },
  }}
`;

const Notes = tiwi.input`
  min-h-28
  px-3
  py-2
  rounded-lg
  bg-canvas
  border
  border-line
  text-sm
  text-ink
`;

const Actions = tiwi(Row)`
  gap-2
`;

const Screen = tiwi(Row)`
  gap-4
  grow
  min-h-0
`;

const NewTask = tiwi(Row)`
  gap-2
`;

const Filters = tiwi(Row)`
  gap-1
  items-center
`;

const FilterTab = tiwi.view`
  px-2.5
  py-1
  rounded-md

  ${{
    state: {
      on: "bg-raised",
      off: "",
    },
  }}
`;

const FilterLabel = tiwi.text`
  text-xs
  text-ink
`;

const OpenCount = tiwi.text`
  text-xs
  text-muted
  ml-2
`;

const List = tiwi.scroll`
  grow
  min-h-0
`;

const Hint = tiwi.text`
  text-sm
  text-muted
`;

const ListCard = tiwi(Card)`
  w-96
  min-h-0
`;

//
// Component.
//

// Rows keep their identity while unchanged (live-query), so memo skips all but the changed row.
const TaskRowBody: FC<TaskRowProps> = props => {
  const { task, isSelected, onSelect } = props;
  (globalThis as any).__taskRowRenders = ((globalThis as any).__taskRowRenders ?? 0) + 1;
  const state = task.done ? "done" : "open";
  return (
    <RowBox
      testID={`task-${task.id}`}
      role="listitem"
      aria-label={task.title}
      onPress={() => onSelect(task.id)}
      $state={isSelected ? "selected" : "idle"}
    >
      <Check
        testID={`check-${task.id}`}
        role="checkbox"
        aria-label={`Done: ${task.title}`}
        aria-checked={!!task.done}
        onPress={() => toggleTask(task)}
        $state={state}
      >
        {task.done ? <CheckMark>✓</CheckMark> : null}
      </Check>
      <Title $state={state}>{task.title}</Title>
    </RowBox>
  );
};

const TaskRow = memo(TaskRowBody) as typeof TaskRowBody;


const Detail: FC<DetailProps> = props => {
  const { task } = props;
  const [title, setTitle] = useState(task.title);
  const [notes, setNotes] = useState(task.notes);
  useEffect(() => { setTitle(task.title); setNotes(task.notes); }, [task.id]);
  const save = () => saveTask(task.id, title, notes);
  return (
    <Card title="EDIT" className="w-80">
      <Field testID="draft-title" label="Title" value={title} onChangeText={setTitle} onSubmit={save} />
      <Notes testID="draft-notes" aria-label="Notes" multiline value={notes} onChangeText={setNotes} placeholder="Notes" />
      <Actions>
        <Button testID="save" label="Save" variant="primary" onPress={save} />
        <Button testID="delete" label="Delete" variant="danger" onPress={() => deleteTask(task.id)} />
      </Actions>
    </Card>
  );
};

export const Tasks: FC = () => {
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
    <Screen>
      <ListCard>
        <NewTask>
          <Field testID="task-new" label="New task" placeholder="New task, Enter to add" value={draft} onChangeText={setDraft} onSubmit={add} className="grow" />
          <Button testID="task-add" label="Add" variant="primary" onPress={add} />
        </NewTask>
        <Filters>
          {(Object.keys(FILTERS) as (keyof typeof FILTERS)[]).map((f) => (
            <FilterTab key={f} testID={`filter-${f}`} role="tab" aria-checked={filter === f} onPress={() => setFilter(f)} $state={filter === f ? "on" : "off"}>
              <FilterLabel>{f}</FilterLabel>
            </FilterTab>
          ))}
          <OpenCount testID="open-count" role="status">{`${open} open`}</OpenCount>
        </Filters>
        <List role="list" testID="task-list">
          {tasks.map((t) => <TaskRow key={t.id} task={t} isSelected={t.id === selected} onSelect={setSelected} />)}
        </List>
      </ListCard>
      {sel ? <Detail key={sel.id} task={sel} /> : <Hint>Select a task to edit it.</Hint>}
    </Screen>
  );
};
