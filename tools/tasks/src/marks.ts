// A task's mark (taskList.tsx, details.tsx): a shape, not only a colour, for its state; and the
// names of its states.
import { t, type Msg } from "@rouge-kit/intl";
import type { ListRow } from "./store.ts";

export type Mark = "queued" | "in-progress" | "done" | "blocked" | "waiting" | "broken";

/** A task's mark: broken, waiting on the owner (a question mark), blocked, else its status. */
export function markOf(r: Pick<ListRow, "error" | "status" | "blocked" | "waiting">): Mark {
  if (r.error != null) return "broken";
  if (r.waiting) return "waiting";
  if (r.blocked) return "blocked";
  return r.status ?? "queued";
}

const STATUS_NAMES: Readonly<Record<"queued" | "in-progress" | "done", Msg>> = {
  queued: t`Queued`,
  "in-progress": t`In Progress`,
  done: t`Done`,
};

/** A status's name, as the list and the details show it. */
export const statusName = (status: ListRow["status"]): Msg => STATUS_NAMES[status ?? "queued"];
