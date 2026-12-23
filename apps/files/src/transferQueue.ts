// One Files queue for all views of the same operations (T814).
import { isNameKey } from "./byteNames.ts";
import { TransferMeter, type TransferProgress, type TransferSnapshot } from "./transferProgress.ts";

export interface TransferRequest {
  readonly operation: "copy" | "move";
  /** Files keys for the source and destination folders and the original entry. */
  readonly source: string;
  readonly destination: string;
  readonly name: string;
}

// Kit identifyEntries tokens for the selected item and the two directories.
// An attempt must compare the newly opened parents and give Kit the original
// item. A matching path alone never establishes which item the person chose.
export interface TransferBinding {
  readonly sourceParent: Uint8Array;
  readonly item: Uint8Array;
  readonly destinationParent: Uint8Array;
}

function copyBinding(binding: TransferBinding): TransferBinding {
  return {
    sourceParent: new Uint8Array(binding.sourceParent),
    item: new Uint8Array(binding.item),
    destinationParent: new Uint8Array(binding.destinationParent),
  };
}

interface TransferAttempt extends TransferRequest {
  readonly id: string;
  readonly attempt: number;
  readonly targetName: string;
}

// Keep the queue independent of the native producer. A move requests
// only a rename. An otherVolume result never triggers a copy.
export type TransferResult =
  | { readonly kind: "copied"; readonly completedBytes: number; readonly isShared: boolean }
  | { readonly kind: "exists"; readonly sizes?: { readonly incoming: number; readonly existing: number } }
  // The rename committed even when a later look cannot confirm the
  // selected item at the new name. Never offer a retry for that result.
  | { readonly kind: "moved"; readonly destinationStatus: "confirmed" | "changed" | "unverified" }
  | { readonly kind: "missing" | "notRegular" | "otherItem" | "sourceChanged" | "otherVolume" | "intoItself" | "canceled" | "unsupported" }
  | { readonly kind: "noSpace"; readonly side: "to" }
  | { readonly kind: "invalidName"; readonly name: "from" | "to" }
  | { readonly kind: "failed"; readonly code?: string; readonly side?: "from" | "to" };

export type TransferProducer = (request: TransferAttempt, options: {
  readonly binding: TransferBinding;
  readonly signal: AbortSignal;
  readonly onProgress: (progress: {
    readonly phase: "copying" | "finalizing";
    readonly completedBytes: number;
    readonly totalBytes: number;
  }) => void;
}) => Promise<TransferResult>;

export interface QueuedTransfer extends TransferProgress, TransferAttempt {
  readonly isQueued: boolean;
  readonly isCanceling: boolean;
  readonly result: TransferResult | undefined;
}

interface QueueSnapshot extends TransferSnapshot {
  readonly transfers: readonly QueuedTransfer[];
}

interface Job {
  readonly request: TransferAttempt;
  readonly binding: TransferBinding | undefined;
  controller?: AbortController;
  result?: TransferResult;
}

function resultPhase(result: TransferResult) {
  switch (result.kind) {
    case "copied":
    case "moved": return "completed";
    case "exists": return "conflict";
    case "canceled": return "canceled";
    default: return "failed";
  }
}

const MAX_RUNNING = 2;

export class TransferQueue {
  private readonly produce: TransferProducer;
  private readonly now: () => number;
  private readonly meter = new TransferMeter();
  private readonly jobs = new Map<string, Job>();
  private readonly waiting = new Set<Job>();
  private readonly listeners = new Set<() => void>();
  private isScheduling = false;
  private running = 0;
  private nextId = 1;

  constructor(produce: TransferProducer, now = () => performance.now()) {
    this.produce = produce;
    this.now = now;
  }

  subscribe(notify: () => void) {
    const listener = () => {
      try {
        notify();
      } catch {
        // A view failure must never reach the producer or skip the other views.
      }
    };
    this.listeners.add(listener);
    return () => { this.listeners.delete(listener); };
  }

  // Views read on changes and on their own clock ticks while showing rates.
  snapshot(): QueueSnapshot {
    const { transfers, bytesPerSecond } = this.meter.snapshot(this.now());
    const byId = new Map(transfers.map(row => [row.id, row]));
    return {
      transfers: Array.from(this.jobs.values(), ({ request, controller, result }) => ({
        ...request,
        ...byId.get(request.id)!,
        isQueued: !controller && !result,
        isCanceling: controller?.signal.aborted ?? false,
        result,
      })),
      bytesPerSecond,
    };
  }

  // Scheduling can start the producer before enqueue returns. Keep the
  // binding on the job, never on a public snapshot or in a caller's buffer.
  enqueue(request: TransferRequest, binding: TransferBinding | undefined): string {
    const id = String(this.nextId++);
    const { operation, source, destination, name } = request;
    this.submit({ operation, source, destination, name, id, attempt: 1, targetName: name },
      binding?.sourceParent?.byteLength && binding.item?.byteLength && binding.destinationParent?.byteLength
        ? copyBinding(binding) : undefined);
    return id;
  }

  // A progress tick keeps a pending action valid. A result or a fresh
  // attempt makes an old view's actions stale.
  private current(shown: QueuedTransfer) {
    const job = this.jobs.get(shown.id);
    return job?.request.attempt === shown.attempt && job.result === shown.result ? job : undefined;
  }

  cancel(shown: QueuedTransfer) {
    const job = this.current(shown);
    if (!job || (job.result && job.result.kind !== "exists")) {
      return;
    }
    if (job.controller) {
      // Only the result can tell whether the cancel beat the final commit.
      if (!job.controller.signal.aborted) {
        job.controller.abort();
        this.notify();
      }
      return;
    }
    this.waiting.delete(job);
    this.finish(job, { kind: "canceled" });
  }

  keepBoth(shown: QueuedTransfer, targetName: string) {
    const job = this.current(shown);
    if (job?.result?.kind === "exists" && targetName !== job.request.targetName) {
      this.submit({ ...job.request, attempt: shown.attempt + 1, targetName }, job.binding);
    }
  }

  retry(shown: QueuedTransfer) {
    const job = this.current(shown);
    if (job?.result && resultPhase(job.result) === "failed") {
      this.submit({ ...job.request, attempt: shown.attempt + 1 }, job.binding);
    }
  }

  dismiss(shown: QueuedTransfer) {
    const job = this.current(shown);
    if (job?.result && job.result.kind !== "exists") {
      this.jobs.delete(shown.id);
      this.meter.remove(shown.id);
      this.notify();
    }
  }

  private notify() {
    this.listeners.forEach(listener => listener());
  }

  private submit(request: TransferAttempt, binding: TransferBinding | undefined) {
    const job = { request, binding };
    this.jobs.set(request.id, job);
    const { source, destination, name, targetName } = request;
    if (!isNameKey(name) || (source !== "" && !source.split("/").every(isNameKey))) {
      this.finish(job, { kind: "invalidName", name: "from" });
      return;
    }
    if (!isNameKey(targetName) || (destination !== "" && !destination.split("/").every(isNameKey))) {
      this.finish(job, { kind: "invalidName", name: "to" });
      return;
    }
    if (!binding) {
      this.finish(job, { kind: "unsupported" });
      return;
    }
    this.waiting.add(job);
    this.meter.remove(request.id);
    this.meter.observe({ id: request.id, phase: "discovering", completedBytes: 0 }, this.now());
    this.schedule();
  }

  private schedule() {
    // A producer can throw before returning a promise. Keep draining in
    // this loop if finish calls back into schedule during a start.
    if (this.isScheduling) {
      return;
    }
    this.isScheduling = true;
    for (const job of this.waiting) {
      if (this.running >= MAX_RUNNING) {
        break;
      }
      this.waiting.delete(job);
      this.running++;
      void this.run(job);
    }
    this.isScheduling = false;
    this.notify();
  }

  private async run(job: Job) {
    const { id, operation } = job.request;
    const controller = new AbortController();
    job.controller = controller;
    if (operation === "move") {
      this.meter.observe({ id, phase: "renaming", completedBytes: 0 }, this.now());
    }

    let result: TransferResult;
    try {
      result = await this.produce({ ...job.request }, {
        binding: copyBinding(job.binding!),
        signal: controller.signal,
        onProgress: ({ phase, completedBytes, totalBytes }) => {
          if (job.controller !== controller || controller.signal.aborted || operation !== "copy") {
            return;
          }
          this.meter.observe({ id, phase, completedBytes, totalBytes }, this.now());
          this.notify();
        },
      });
    } catch {
      result = { kind: "failed" };
    }
    job.controller = undefined;
    this.running--;
    this.finish(job, result);
  }

  private finish(job: Job, result: TransferResult) {
    job.result = result;
    const { id } = job.request;
    // A partial, unpublished copy contributes no bytes to the summary.
    const written = result.kind === "copied" && !result.isShared ? result.completedBytes : undefined;
    this.meter.remove(id);
    this.meter.observe({ id, phase: resultPhase(result), completedBytes: written ?? 0, totalBytes: written }, this.now());
    this.schedule();
  }
}
