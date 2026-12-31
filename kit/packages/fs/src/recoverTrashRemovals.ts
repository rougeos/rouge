// Bringing back what a removal from the Trash that did not end left behind (README.md). The operation
// is the framework's core's (crates/core/src/fs/remove.rs), run by the native module on Node's thread
// pool.
import { getSystemErrorName } from "node:util";
import { loadHost } from "@rouge-kit/react/platform";
import { directoryDescriptor, type OpenDirectory } from "./entry.ts";

/** An item that was found set aside: `name` as it was, `now` its name in `files`, or none if it
 *  could not be moved there. */
export interface RecoveredItem {
  readonly name: Uint8Array;
  readonly now: Uint8Array | undefined;
}

export type RecoverResult =
  | { readonly kind: "done"; readonly items: readonly RecoveredItem[] }
  /** A removal is running, here or in another program: nothing was touched. */
  | { readonly kind: "busy" }
  | { readonly kind: "failed"; readonly reason: "noTrash" | "unsupported" }
  | { readonly kind: "failed"; readonly reason: "system"; readonly code: string };

/**
 * Moves every item that `removeFromTrash` set aside and did not finish with, as after a crash, back to
 * the `files` of the open Trash folder `trash`, under its name or the next free one, where its record
 * names it. It removes nothing. Call it when the app starts, before it lists the Trash.
 */
export async function recoverTrashRemovals(trash: OpenDirectory): Promise<RecoverResult> {
  const directory = directoryDescriptor(trash, "recoverTrashRemovals");
  const host = loadHost();
  if (!host.recoverTrashRemovals) {
    throw new Error("recoverTrashRemovals: the native module is older than @rouge-kit/fs; build it again");
  }
  const answer = await host.recoverTrashRemovals(directory);
  switch (answer.kind) {
    case "done":
      return { kind: answer.kind, items: answer.items.map(({ name, now }) => ({ name, now })) };
    case "busy":
      return { kind: answer.kind };
    case "failed":
      return answer.reason === "system"
        ? { kind: answer.kind, reason: answer.reason, code: getSystemErrorName(-answer.errno) }
        : { kind: answer.kind, reason: answer.reason };
  }
}
