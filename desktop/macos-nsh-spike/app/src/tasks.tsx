// The SQLite task list: live queries by table, rows kept by identity, writes through one wrapper.
import { List, signal, Text, View } from "nsh";
import { Input } from "nsh/base";
import { Sql } from "kit-sqlite";
import { liveQuery, open, stats, transaction, write } from "./db";

let opened = "";
function ensureOpen() {
  if (opened) return;
  opened = open();
  write(
    "CREATE TABLE IF NOT EXISTS tasks (id INTEGER PRIMARY KEY, title TEXT NOT NULL, done INTEGER NOT NULL DEFAULT 0, position INTEGER NOT NULL DEFAULT 0)",
    [],
    [],
  );
  if (!countNow()) {
    transaction(() => {
      ["Read the vision", "Try NSH on GTK 4", "Measure memory", "Test hot reload", "Write the verdict"].forEach((t, i) =>
        write("INSERT INTO tasks (title, position) VALUES (?, ?)", [t, i + 1], ["tasks"]),
      );
    });
  }
}

// Read once, outside the live-query machinery.
function countNow(): number {
  return (JSON.parse(Sql.query("SELECT count(*) AS n FROM tasks", "")) as { n: number }[])[0].n;
}

function TaskRow(props: { task: () => Record<string, unknown> }) {
  const t = () => props.task();
  stats.rowsMade++; // a component runs once per row made: unchanged rows are not made again
  return (
    <View
      class="flex-row items-center gap-3 px-3 py-2 border-b border-border"
      testID={`task-${t().id}`}
    >
      <View
        role="checkbox"
        accessibilityLabel={`Done: ${t().title}`}
        accessibilityState={{ checked: !!t().done }}
        testID={`task-${t().id}-done`}
        onPress={() => write("UPDATE tasks SET done = ? WHERE id = ?", [t().done ? 0 : 1, t().id], ["tasks"])}
        class={`w-5 h-5 rounded-md border-2 ${t().done ? "bg-emerald-500 border-emerald-500" : "border-zinc-400"}`}
      />
      <Text class={`flex-1 text-base ${t().done ? "line-through text-zinc-400" : "text-zinc-900"}`}>{String(t().title)}</Text>
      <View
        role="button"
        accessibilityLabel={`Delete ${t().title}`}
        testID={`task-${t().id}-delete`}
        onPress={() => write("DELETE FROM tasks WHERE id = ?", [t().id], ["tasks"])}
        class="px-2 py-1 rounded-md hover:bg-red-100"
      >
        <Text class="text-red-600">Delete</Text>
      </View>
    </View>
  );
}

export function Tasks() {
  ensureOpen();
  const tasks = liveQuery("SELECT id, title, done, position FROM tasks ORDER BY position, id", [], ["tasks"]);
  const open = liveQuery("SELECT count(*) AS n FROM tasks WHERE done = 0", [], ["tasks"]);
  const draft = signal("");
  const add = () => {
    const title = draft().trim();
    if (!title) return;
    write("INSERT INTO tasks (title, position) VALUES (?, (SELECT coalesce(max(position), 0) + 1 FROM tasks))", [title], ["tasks"]);
    draft.set("");
  };
  const addMany = (n: number) =>
    transaction(() => {
      for (let i = 0; i < n; i++)
        write("INSERT INTO tasks (title, position) VALUES (?, (SELECT coalesce(max(position), 0) + 1 FROM tasks))", [`Bulk task ${i + 1}`], ["tasks"]);
    });
  // DEMO_EACH=1 renders every row (no virtualisation), as the other spikes' lists do.
  const each = typeof process !== "undefined" && process.env?.DEMO_EACH === "1";
  // DEMO_TASK_FIELD=0 (macOS proof): the new-task field replaced by a drawn box, for its memory cost.
  const noField = typeof process !== "undefined" && process.env?.DEMO_TASK_FIELD === "0";
  return (
    <View class="flex-1 gap-3 p-4">
      <View class="flex-row items-center gap-2">
        {noField ? (
          <View class="flex-1 rounded-lg border border-zinc-300 px-3 py-2 bg-white">
            <Text class="text-zinc-400">New task (DEMO_TASK_FIELD=0: no field)</Text>
          </View>
        ) : <Input
          testID="task-input"
          accessibilityLabel="New task"
          value={draft()}
          onChange={({ value }) => draft.set(value)}
          onSubmit={add}
          placeholder="New task"
          class="flex-1 rounded-lg border border-zinc-300 px-3 py-2 text-zinc-900 bg-white"
        />}
        <View role="button" testID="task-add" onPress={add} class="rounded-lg bg-zinc-900 px-4 py-2 active:opacity-70">
          <Text class="text-white">Add</Text>
        </View>
        <View role="button" testID="task-add-10k" onPress={() => addMany(10000)} class="rounded-lg bg-zinc-200 px-3 py-2">
          <Text class="text-zinc-900">+10,000</Text>
        </View>
      </View>
      <Text testID="task-summary" class="text-sm text-zinc-500">
        {`${tasks().length} tasks, ${open()[0]?.n ?? 0} open · reruns ${stats.reruns} · rows made ${stats.rowsMade}`}
      </Text>
      {each ? (
        <View class="flex-1 overflow-hidden">
          <Each of={tasks()}>{(task) => <TaskRow task={task} />}</Each>
        </View>
      ) : (
        <List each={tasks()} keyExtractor={(t) => String(t.id)} estimatedItemSize={41} class="flex-1" testID="task-list">
          {(task) => <TaskRow task={task} />}
        </List>
      )}
    </View>
  );
}
