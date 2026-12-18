// A task's mark (taskList.tsx, details.tsx): a shape, not only a colour, for its state.
import type { ListRow } from "./store.ts";

export type Mark = "queued" | "in-progress" | "done" | "blocked" | "waiting" | "broken";

/** A task's mark: broken, waiting on the owner (a question mark), blocked, else its status. */
export function markOf(r: Pick<ListRow, "error" | "status" | "blocked" | "waiting">): Mark {
  if (r.error != null) return "broken";
  if (r.waiting) return "waiting";
  if (r.blocked) return "blocked";
  return r.status ?? "queued";
}
