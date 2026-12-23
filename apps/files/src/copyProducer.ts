// One copy attempt. The queue validates Home-relative keys and keeps the
// original selection across waits, retries and a change of target name.
import type { FileHandle } from "node:fs/promises";
import { copyWithoutReplacing, identifyEntries } from "@rouge-kit/fs";
import { nameBytes } from "./byteNames.ts";
import type { TransferProducer } from "./transferQueue.ts";

export function copyProducer(
  pin: (path: string) => Promise<FileHandle>, changed: (path: string) => void,
): TransferProducer {
  return async (request, { binding, signal, onProgress }) => {
    if (request.operation !== "copy" || !binding.item.length) return { kind: "unsupported" };
    if (signal.aborted) return { kind: "canceled" };

    const { source, destination, name, targetName } = request;
    let from: FileHandle | undefined;
    let to: FileHandle | undefined;
    try {
      try {
        from = await pin(source);
        if (signal.aborted) return { kind: "canceled" };
        to = await pin(destination);
      } catch (error) {
        if (signal.aborted) return { kind: "canceled" };
        return { kind: "failed", side: from ? "to" : "from", code: (error as NodeJS.ErrnoException).code };
      }

      // Compare the same open parents that Kit will use. A listing may
      // have gone cold while this job was waiting for a slot.
      const [origin, target] = await Promise.all([identifyEntries(from, []), identifyEntries(to, [])]);
      if (signal.aborted) return { kind: "canceled" };
      for (const [side, { directory }, expected] of [
        ["from", origin, binding.sourceParent], ["to", target, binding.destinationParent],
      ] as const) {
        if (directory.kind === "failed") return { kind: "failed", side, code: directory.code };
        if (directory.kind !== "identified" || !directory.identity.length) return { kind: "unsupported" };
        if (Buffer.compare(directory.identity, expected) !== 0) return { kind: "failed", side, code: "ESTALE" };
      }

      // Only Kit can compare the file it actually opens. Cancellation
      // after publication must preserve that successful result.
      const result = await copyWithoutReplacing(
        { directory: from, name: name.startsWith("\0") ? nameBytes(name) : name },
        { directory: to, name: targetName.startsWith("\0") ? nameBytes(targetName) : targetName },
        { item: binding.item, signal, onProgress },
      );
      if (result.kind === "copied") {
        try {
          changed(destination);
        } catch {
          // A failed refresh must never turn a published copy into a retry.
        }
      }
      return result;
    } finally {
      // Closing one read-only pin must not hide a copy or leak the other.
      await Promise.allSettled([from?.close(), to?.close()]);
    }
  };
}
