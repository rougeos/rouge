// The demo app's pieces (kit/apps/demo) as entries, with a throwaway database where they read
// one. The demo's own tokens are in the canvas's app.css; its accent is the design accent here.
import { entry, variants, useFakeDb, useTicker } from "@rouge-kit/canvas";
import { useEffect } from "react";
import { Button, Card, Field } from "../../demo/src/ui";
import { Tasks } from "../../demo/src/Tasks";
import { BigList } from "../../demo/src/BigList";
import { BigListTemplate } from "../../demo/src/BigListTemplate";
import { migrate } from "../../demo/src/db";

export const Buttons = entry("Button", () =>
  variants(
    { Plain: { variant: "plain" as const }, Primary: { variant: "primary" as const }, Danger: { variant: "danger" as const } },
    { Rest: {}, Disabled: { disabled: true } },
    (row, column) => <Button label="Save" {...row} {...column} onPress={() => {}} />,
    { columnWidth: 120 },
  ), { group: "Demo/Components", size: [480, 240] });

export const CardEntry = entry("Card", () => (
  <view className="flex flex-row gap-4">
    <Card title="WITH A TITLE" className="w-64">
      <text className="text-sm text-ink">A card groups related content on a surface.</text>
      <Button label="Action" onPress={() => {}} />
    </Card>
    <Card className="w-64">
      <text className="text-sm text-muted">No title; just content.</text>
    </Card>
  </view>
), { group: "Demo/Components", size: [640, 260], background: "sunken" });

export const FieldEntry = entry("Field", () =>
  variants(
    { Empty: { value: "" }, Filled: { value: "Write the view in TSX" } },
    undefined,
    (row) => <Field value={row.value} onChangeText={() => {}} placeholder="New task" className="w-64" />,
    { columnWidth: 280 },
  ), { group: "Demo/Components", size: [440, 160] });

export const TasksScreen = entry("Tasks", () => <Tasks />, {
  group: "Demo/Screens",
  size: "1280x800",
  padding: 16,
  db: migrate,
});

// The same screen while another writer changes the database: a task is ticked and unticked
// every second and a half, and the list follows through its live queries.
function Writer() {
  const db = useFakeDb();
  const n = useTicker(1500);
  useEffect(() => {
    if (n > 0) db.run("UPDATE tasks SET done = 1 - done WHERE id = ?", [((n - 1) % 5) + 1], ["tasks"]);
  }, [n]);
  return null;
}

export const TasksLive = entry("Tasks, live updates", () => (
  <view className="flex flex-col grow w-full h-full">
    <Writer />
    <Tasks />
  </view>
), { group: "Demo/Screens", size: "1280x800", padding: 16, db: migrate });

export const BigListScreen = entry("10,000 rows", () => <BigList />, {
  group: "Demo/Screens",
  size: "800x600",
  padding: 16,
  db: migrate,
});

// The same list with rows the core builds from a template (kit/docs/lists.md).
export const BigListTemplateScreen = entry("10,000 rows, template", () => <BigListTemplate />, {
  group: "Demo/Screens",
  size: "800x600",
  padding: 16,
  db: migrate,
});
