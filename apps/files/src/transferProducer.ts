// One transfer attempt. The queue validates Home-relative keys and keeps the
// original selection across waits, retries and a change of target name.
import type { FileHandle } from "node:fs/promises";
import { copyWithoutReplacing, identifyEntries, moveWithoutReplacing } from "@rouge-kit/fs";
import { nameBytes } from "./byteNames.ts";
import type { TransferProducer, TransferResult } from "./transferQueue.ts";

export function transferProducer(
  pin: (path: string) => Promise<FileHandle>,
  refresh: (path: string, key: string | undefined, destination: string, name: string) => Promise<void>,
): TransferProducer {
  return async (request, { binding, signal, onProgress }) => {
    if ((request.operation !== "copy" && request.operation !== "move") || !binding.item.length) return { kind: "unsupported" };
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

      const originEntry = { directory: from, name: name.startsWith("\0") ? nameBytes(name) : name };
      const targetEntry = { directory: to, name: targetName.startsWith("\0") ? nameBytes(targetName) : targetName };
      const item = binding.item;
      let result: TransferResult;
      if (request.operation === "move") {
        const move = await moveWithoutReplacing(originEntry, targetEntry, { item });
        if (move.kind !== "moved") return move;

        // Kit compares the source just before a rename by name. The
        // destination may differ by the time we look. A rename happened
        // either way, so never retry or try to put anything back.
        let destinationStatus: "confirmed" | "changed" | "unverified" = "unverified";
        try {
          const { entries: [found] } = await identifyEntries(to, [targetEntry.name]);
          if (found?.kind === "missing") destinationStatus = "changed";
          if (found?.kind === "identified" && found.identity.length) {
            destinationStatus = Buffer.compare(found.identity, item) === 0 ? "confirmed" : "changed";
          }
        } catch {
          // No evidence about the destination. Keep the committed result.
        }
        result = { kind: "moved", destinationStatus };
      } else {
        result = await copyWithoutReplacing(originEntry, targetEntry, { item, signal, onProgress });
        if (result.kind !== "copied") return result;
      }
      // A busy folder can keep superseding its read. Schedule invalidation
      // before releasing the pins, without holding a worker until it settles.
      void Promise.resolve().then(() => result.kind === "moved"
        ? refresh(source, name, destination, targetName)
        : refresh(destination, undefined, destination, targetName)
      ).catch(() => {
        // A failed refresh must never turn a published operation into a retry.
      });
      return result;
    } finally {
      // Closing one read-only pin must not hide a result or leak the other.
      await Promise.allSettled([from?.close(), to?.close()]);
    }
  };
}
