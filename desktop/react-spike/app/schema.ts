import { col, table } from "../src/db/schema.ts";

export const tasks = table(
  "tasks",
  {
    id: col.pk(),
    title: col.text(),
    done: col.boolean(),
    position: col.real(),
    created_at: col.timestamp(),
  },
  { primaryKey: "id" },
);

/** UI state lives in a table too: the current tab, the task filter, the selected task. */
export const uiState = table(
  "ui_state",
  {
    key: col.textPk(),
    value: col.json(),
  },
  { primaryKey: "key" },
);

/** Rows for the 1,000-row benchmark. */
export const items = table(
  "items",
  {
    id: col.pk(),
    label: col.text(),
    n: col.integer(),
  },
  { primaryKey: "id" },
);

export const allTables = [tasks, uiState, items];
export type Task = typeof tasks.$row;
