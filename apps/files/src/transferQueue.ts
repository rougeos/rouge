// One Files queue for all views of the same operations (T814).
import { randomUUID } from "node:crypto";
import { plural, t } from "@rouge-kit/intl";
import type { NotKept } from "@rouge-kit/fs";
import type { UnfinishedWork } from "@rouge-kit/react";
import { HOME_PATH, isLookOnly, isWindowPath } from "./accountPlaces.ts";
import { byteNames, isNameKey, nameBytes, nameKey } from "./byteNames.ts";
import type { FolderCopyProgress, FolderCounts } from "./folderCopy.ts";
import { ClaimBlocked, type TransferRequests } from "./transferRequests.ts";
import { combinedRate, TransferMeter, type TransferProgress, type TransferSnapshot } from "./transferProgress.ts";

export interface TransferRequest {
  readonly operation: "copy" | "move";
  /** Files keys for the source and destination folders and the original entry. */
  readonly source: string;
  readonly destination: string;
  readonly name: string;
  /** The name to give the copy, where it is not the original's. */
  readonly targetName?: string;
  /** Said for a row that never got as far as making the folder. */
  readonly isFolder?: true;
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

export interface TransferAttempt extends TransferRequest {
  readonly id: string;
  readonly attempt: number;
  readonly targetName: string;
}

// Keep the queue independent of the native producer. A move requests
// only a rename. An otherVolume result never triggers a copy.
// `folder` is there once a folder copy has made its folder at the destination,
// which then stays as it is: such a result is never retried.
export type TransferResult = { readonly folder?: FolderCounts } & (
  | {
      readonly kind: "copied";
      readonly completedBytes: number;
      readonly isShared: boolean;
      readonly isFolderUnverified?: true;
      /** What the destination could not hold of the permissions and the like. */
      readonly notKept?: readonly NotKept[];
    }
  | {
      readonly kind: "exists";
      readonly sizes?: { readonly incoming: number; readonly existing: number };
      readonly isFolder?: true;
    }
  // The rename committed even when a later look cannot confirm the
  // selected item at the new name. Never offer a retry for that result.
  | { readonly kind: "moved"; readonly destinationStatus: "confirmed" | "changed" | "unverified" }
  // An older canceled answer carries no evidence of a deliberate Skip.
  | { readonly kind: "canceled"; readonly isSkipped?: true }
  | { readonly kind: "missing" | "notRegular" | "otherItem" | "sourceChanged" | "otherVolume" | "intoItself" | "unsupported" }
  | { readonly kind: "noSpace"; readonly side: "to" }
  | { readonly kind: "invalidName"; readonly name: "from" | "to" }
  | { readonly kind: "failed"; readonly code?: string; readonly side?: "from" | "to" }
);

// Everything arrived where it was meant to, whatever could not be kept about it.
function isWhole(result: TransferResult | undefined) {
  return isConfirmed(result) || (result?.kind === "copied" && !result.isFolderUnverified);
}

export function isConfirmed(result: TransferResult | undefined) {
  return (result?.kind === "copied" && !result.isFolderUnverified && !result.notKept?.length)
    || (result?.kind === "moved" && result.destinationStatus === "confirmed");
}

// Stop, failure or conflict can follow whole copies. Count only the writes
// that committed across attempts, even when no progress poll reached us.
type AttemptResult = TransferResult & { readonly committedBytes?: number };

export type TransferProducer = (request: TransferAttempt, options: {
  readonly binding: TransferBinding;
  readonly signal: AbortSignal;
  // Cumulative writes for the whole operation. Child sizes and finalization
  // belong to the child alone. A folder also counts its items, first alone.
  readonly onProgress: (progress: {
    readonly phase: "discovering" | "copying" | "finalizing";
    readonly completedBytes: number;
    readonly totalBytes?: number;
    readonly items?: FolderCopyProgress["items"];
    readonly byItems?: FolderCopyProgress["byItems"];
    readonly item?: string;
  }) => void;
}) => Promise<AttemptResult>;

// This object identifies one choice, even when the proposed key cycles
// back to an earlier name. Only the key can be submitted to the producer.
interface TransferConflict {
  readonly id: string;
  readonly targetLabel: string;
  readonly proposal?: { readonly key: string; readonly label: string };
}

function conflictFor({ id, targetName }: TransferAttempt, key?: string): TransferConflict {
  // Distinguish a byte escape from a literal lookalike just as a folder
  // listing does. Neither display string can be used to recover the key.
  const names = key === undefined ? [targetName] : [targetName, key];
  const [target, offered] = byteNames(names.map(name => ({
    name: name.startsWith("\0") ? nameBytes(name) : Buffer.from(name),
  })));
  return Object.freeze({
    id,
    targetLabel: target.label,
    proposal: key === undefined ? undefined : Object.freeze({ key, label: offered.label }),
  });
}

export interface QueuedTransfer extends TransferProgress, TransferAttempt {
  /** Files and links of a folder copy that runs. */
  readonly items?: FolderCopyProgress["items"];
  /** One number for all that one paste admitted. */
  readonly paste?: number;
  readonly isQueued: boolean;
  readonly isCanceling: boolean;
  readonly result: TransferResult | undefined;
  readonly conflict: TransferConflict | undefined;
}

export interface TransferHost {
  setUnfinishedWork(work: UnfinishedWork | undefined): boolean;
  quit(): void;
}

interface Quit {
  readonly phase: "question" | "finish" | "stop" | "ended";
}

export interface QueueSnapshot extends TransferSnapshot {
  readonly quit: Quit | undefined;
  readonly transfers: readonly QueuedTransfer[];
}

export type TransferWindowReason = "work" | "result" | undefined;

interface Job {
  paste?: number;
  readonly request: TransferAttempt;
  readonly binding: TransferBinding | undefined;
  isClaimed?: boolean;
  answerSave?: ReturnType<typeof setTimeout>;
  committedBytes?: number;
  controller?: AbortController;
  result?: TransferResult;
  conflict?: TransferConflict;
  nextSuffix?: number;
  items?: FolderCopyProgress["items"];
  row?: QueuedTransfer;
}

/** The longest a name may be, in bytes. */
const NAME_MAX = 255;

/** The name with a number before its ending, as Keep Both gives it: "note 2.txt".
 *  A folder has no ending: "Photos.2024 2". */
export function numberedName(name: string, number: number, isFolder = false) {
  const bytes = name.startsWith("\0") ? nameBytes(name) : Buffer.from(name);
  const dot = isFolder ? -1 : bytes.lastIndexOf(46);
  let end = dot > 0 && dot < bytes.length - 1 ? dot : bytes.length;
  const suffix = Buffer.from(` ${number}`);
  // An ending too long to leave a character of the name before it is cut with the rest.
  if (bytes.length - end + suffix.length >= NAME_MAX - 4) end = bytes.length;
  const ending = bytes.subarray(end);
  let cut = Math.min(end, NAME_MAX - suffix.length - ending.length);
  // Never through a character: back to where one starts.
  while (cut > 0 && cut < end && (bytes[cut]! & 0xc0) === 0x80) cut--;
  return nameKey(Buffer.concat([bytes.subarray(0, cut), suffix, ending]));
}

// The suffix can advance without a new attempt when another row takes
// the offered name. Keep the original bytes, including a non-UTF-8 stem.
function suggestName(job: Job, taken: ReadonlySet<string>) {
  const { name, attempt } = job.request;
  let suffix = job.nextSuffix ?? attempt + 1;
  let key: string;
  do {
    key = numberedName(name, suffix++, job.result?.kind === "exists" && job.result.isFolder);
  } while (taken.has(key));
  job.nextSuffix = suffix;
  job.conflict = conflictFor(job.request, key);
}

function clearAnswerSave(job: Job) {
  if (job.answerSave !== undefined) {
    clearTimeout(job.answerSave);
    job.answerSave = undefined;
  }
}

function isUnfinished({ result }: Job) {
  return !result || result.kind === "exists";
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

const CLAIM_WAIT_MS = 100;
const MAX_RUNNING = 2;
const ANSWER_SAVE_DELAY_MS = 100;

export class TransferQueue {
  readonly requests: TransferRequests | undefined;
  private readonly produce: TransferProducer;
  private readonly now: () => number;
  private readonly meter = new TransferMeter();
  private jobs = new Map<string, Job>();
  private waiting = new Set<Job>();
  private claimWait?: ReturnType<typeof setTimeout>;
  private canWaitForClaim = true;
  private readonly listeners = new Set<() => void>();
  private isScheduling = false;
  private isSavingSample = false;
  private edits = 0;
  private readonly answerWrites = new Set<Job>();
  private scheduleAgain = false;
  private running = 0;
  private nextId = 1;
  private nextPaste = 1;
  private readonly host: TransferHost | undefined;
  private needsClear = false;
  private summary: string | undefined;
  // An external close can arrive inside the host's quit call.
  private readonly closing: Quit = { phase: "ended" };
  private isEnded = false;
  private quit: Quit | undefined;

  constructor(produce: TransferProducer, now = () => performance.now(), host?: TransferHost, requests?: TransferRequests) {
    this.requests = requests;
    this.host = host;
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

  /** The names these pastes arrived under, once all have ended; none unless all of them arrived.
   *  A taken name has not ended: Keep Both or Skip answers it. */
  whenCopied(ids: readonly string[]): Promise<readonly string[]> {
    return new Promise(resolve => {
      let stop: (() => void) | undefined;
      // Kept as they end: a finished row is cleared while another still asks.
      const arrived = new Map<string, string>();
      const check = () => {
        let isWaiting = false;
        for (const id of ids) {
          const job = this.jobs.get(id);
          if (job && isWhole(job.result)) {
            arrived.set(id, job.request.targetName);
          }
          isWaiting ||= !!job && isUnfinished(job);
        }
        if (isWaiting) {
          return false;
        }
        stop?.();
        resolve(ids.every(id => arrived.has(id)) ? ids.map(id => arrived.get(id)!) : []);
        return true;
      };
      if (!check()) {
        stop = this.subscribe(check);
      }
    });
  }

  // Publish a saved sample and its speed together. The SQLite reader is
  // notified inside progress(), just before observe() updates the meter.
  subscribeReadings(notify: () => void) {
    let isDeferred = false;
    const changed = () => {
      // A retry replaces its original answer in one commit. Wait for the
      // exact job before classifying the new row as live or evidence.
      if (this.requests?.isHandingOff()) {
        if (!isDeferred) {
          isDeferred = true;
          // Even an admission rejected during Quit must reach the reader.
          queueMicrotask(() => {
            if (!isDeferred) return;
            isDeferred = false;
            notify();
          });
        }
        return;
      }
      isDeferred = false;
      notify();
    };
    const offStore = this.requests?.subscribe(() => {
      if (!this.isSavingSample) changed();
    });
    const offQueue = this.subscribe(changed);
    return () => {
      isDeferred = false;
      offQueue();
      offStore?.();
    };
  }

  // Results can be dismissed. Keep looking for work that must stay visible
  // even after finding a failure or a transfer that needs checking.
  windowReason(visible: ReadonlySet<string>): TransferWindowReason {
    if (this.quit?.phase === "ended") return;
    let reason: TransferWindowReason;
    for (const job of this.jobs.values()) {
      if (visible.has(job.request.id)) continue;
      if (isUnfinished(job)) return "work";
      const { result } = job;
      if (result && (resultPhase(result) === "failed"
        || (result.kind === "copied" && !isConfirmed(result))
        || (result.kind === "moved" && result.destinationStatus !== "confirmed"))) {
        reason = "result";
      }
    }
    return reason;
  }

  /** Whether any transfer has a row to show, without reading one. */
  get hasRows() {
    return this.jobs.size > 0;
  }

  // Views read on changes and on their own clock ticks while showing rates.
  snapshot(): QueueSnapshot {
    const now = this.now();
    const transfers: QueuedTransfer[] = [];
    for (const job of this.jobs.values()) {
      if (job.row) {
        transfers.push(job.row);
        continue;
      }
      const { request, controller, result } = job;
      const progress = this.meter.get(request.id, now);
      const row: QueuedTransfer = {
        ...request,
        paste: job.paste,
        phase: progress?.phase ?? (result ? resultPhase(result) : "discovering"),
        completedBytes: progress?.completedBytes ?? job.committedBytes ?? 0,
        totalBytes: progress?.totalBytes,
        items: job.items,
        byItems: progress?.byItems,
        fraction: progress?.fraction,
        bytesPerSecond: progress?.bytesPerSecond,
        isQueued: !controller && !result,
        isCanceling: controller?.signal.aborted ?? false,
        result,
        conflict: job.conflict,
      };
      // Only running jobs need a fresh clock reading. A conflict still has
      // an editable target, so give each view its own copy of that row.
      if (!controller && result?.kind !== "exists") job.row = Object.freeze(row);
      transfers.push(row);
    }
    return { quit: this.quit, transfers, bytesPerSecond: combinedRate(transfers) };
  }

  private readonly requestQuit = () => {
    if (this.quit) return;
    if (this.summary && this.windowReason(new Set()) === "work") {
      this.quit = { phase: "question" };
      this.notify();
    } else if (this.summary || this.needsClear) {
      // Edits and result saves have no transfer choice to make. A lost
      // clear can also leave this callback in Kit after the last write.
      this.quit = { phase: "finish" };
      this.schedule();
    }
  };

  // Kit keeps one report for the process. A browser can go away while
  // its edit is still writing, and Stop can only cancel transfers.
  async runEdit<T>(write: () => Promise<T>): Promise<T> {
    if (!this.canEnqueue) {
      throw new Error("Files is quitting");
    }
    this.edits++;
    try {
      this.publishWork("edit");
      if (!this.canEnqueue) {
        throw new Error("Files is quitting");
      }
      return await write();
    } finally {
      this.edits--;
      this.schedule();
    }
  }

  answerQuit(shown: Quit, choice: "finish" | "stop" | "cancel") {
    if (shown !== this.quit) return;
    const cancelFinish = shown.phase === "finish" && choice === "cancel";
    if (shown.phase !== "question" && !cancelFinish) return;
    this.quit = choice === "cancel" ? undefined : { phase: choice };
    if (choice === "stop") this.stopAll();
    this.schedule();
  }

  // onClosing("ended") has no guaranteed time for a reply or a dialog.
  end() {
    if (this.quit === this.closing) return;
    this.quit = this.closing;
    this.stopAll();
    this.isEnded = true;
    this.notify();
  }

  private get isStopping() {
    return this.quit?.phase === "stop" || this.quit?.phase === "ended";
  }

  private stopAll() {
    // Close admission and dispatch before abort listeners can call back.
    this.waiting.clear();
    this.clearClaimWait();
    for (const job of this.jobs.values()) {
      clearAnswerSave(job);
      if (job.controller) {
        job.controller.abort();
      } else if (isUnfinished(job)) {
        this.record(job, { kind: "canceled" });
      }
    }
  }

  // Only structural changes need an update. Neither progress ticks nor a
  // view's lifetime affect this public, name-free description.
  private publishWork(start?: "edit" | "transfer") {
    if (!this.host || this.quit?.phase === "ended") return;
    let copies = 0;
    let moves = 0;
    let saves = 0;
    // A live reader can call back inside the write, even dismissing its
    // row. Count that save once, unless the transfer is still in progress.
    for (const job of this.answerWrites) {
      if (!isUnfinished(job) && job.answerSave === undefined) {
        saves++;
      }
    }
    for (const job of this.jobs.values()) {
      if (!isUnfinished(job)) {
        if (job.answerSave !== undefined) {
          saves++;
        }
        continue;
      }
      if (job.request.operation === "copy") copies++;
      else moves++;
    }
    // A conflict is already counted as a transfer. A finished transfer
    // still needs its result saved through the one retry after a busy write.
    if (!copies && !moves && this.quit?.phase === "question") {
      this.quit = undefined;
    }
    const count = copies + moves + this.edits + saves;
    const summary = !count ? undefined
      : this.edits || saves ? t.string`${plural(count, { one: "Saving # change", other: "Saving # changes" })}`
      : !moves ? t.string`${plural(count, { one: "Copying # item", other: "Copying # items" })}`
      : !copies ? t.string`${plural(count, { one: "Moving # item", other: "Moving # items" })}`
      : t.string`${plural(count, { one: "Transferring # item", other: "Transferring # items" })}`;
    if (start || this.needsClear || summary !== this.summary) {
      this.summary = summary;
      try {
        if (!this.host.setUnfinishedWork(summary ? { summary, onQuitRequest: this.requestQuit } : undefined)) {
          // Quit already won, even if the closing event has not arrived.
          this.end();
          return;
        }
        this.needsClear = false;
      } catch (error) {
        if (start === "edit") {
          throw error;
        }
        // A failed update cannot undo a commit. Without an answer for a
        // start, leave the waiting work visible for an explicit retry.
        if (start === "transfer") {
          for (const job of this.waiting) this.record(job, { kind: "failed" });
          this.waiting.clear();
          this.scheduleAgain = true;
        } else if (!summary && !this.needsClear) {
          // Retry a lost clear once. Never loop on a broken host.
          this.needsClear = true;
          this.scheduleAgain = true;
        }
      }
    }
    if (!count && this.quit && !this.isEnded) {
      const shouldQuit = this.quit.phase === "finish" || this.quit.phase === "stop";
      this.quit = shouldQuit ? { phase: "ended" } : undefined;
      if (shouldQuit) {
        try {
          this.host.quit();
          for (const job of this.jobs.values()) {
            clearAnswerSave(job);
          }
        } catch {
          if (!this.isEnded) this.quit = undefined;
        }
      }
    }
  }

  // Scheduling can start the producer before enqueue returns. Keep the
  // binding on the job, never on a public snapshot or in a caller's buffer.
  enqueue(request: TransferRequest, binding: TransferBinding | undefined): string | undefined {
    return this.enqueueAll([{ request, binding }])?.[0];
  }

  get canEnqueue() {
    return !this.quit || this.quit.phase === "question";
  }

  enqueueAll(selection: readonly {
    readonly request: TransferRequest;
    readonly binding: TransferBinding | undefined;
  }[]): readonly string[] | undefined {
    if (!this.canEnqueue) return undefined;
    const group = this.beginGroup();
    for (const { request, binding } of selection) group.add(request, binding);
    return group.admit();
  }

  // A large selection can span many identity reads. Only this group owns
  // its jobs until the caller rechecks both folders and admits it once.
  beginGroup() {
    const jobs = new Map<string, Job>();
    const waiting = new Set<Job>();
    const ids: string[] = [];
    let submitted = false;
    const paste = this.nextPaste++;
    return {
      add: (request: TransferRequest, binding: TransferBinding | undefined) => {
        if (submitted) return;
        const id = this.requests ? randomUUID() : String(this.nextId++);
        const { operation, source, destination, name, targetName = name, isFolder } = request;
        const proof = binding?.sourceParent?.byteLength && binding.item?.byteLength && binding.destinationParent?.byteLength
          ? copyBinding(binding) : undefined;
        const job = this.stage({
          operation, source, destination, name, id, attempt: 1, targetName, ...(isFolder && { isFolder }),
        }, proof);
        job.paste = paste;
        jobs.set(id, job);
        if (!job.result) waiting.add(job);
        ids.push(id);
      },
      admit: (): readonly string[] | undefined => {
        if (submitted) return undefined;
        submitted = true;
        if (!this.canEnqueue) return undefined;
        const accept = () => {
          if (!this.canEnqueue) return;
          // Other groups may have arrived while this one was preparing.
          if (this.jobs.size) {
            for (const [id, job] of jobs) this.jobs.set(id, job);
            for (const job of waiting) this.waiting.add(job);
          } else {
            this.jobs = jobs;
            this.waiting = waiting;
          }
          this.schedule();
        };
        if (this.requests) this.requests.submit([...jobs.values()], accept);
        else accept();
        // A later refusal cannot erase the ids of jobs that already started.
        if (this.isStopping && ids.every(id => this.jobs.get(id)?.result?.kind === "canceled")) return undefined;
        return ids;
      },
    };
  }

  // A progress tick keeps a pending action valid. A result or a fresh
  // attempt makes an old view's actions stale.
  private current(shown: QueuedTransfer) {
    const job = this.jobs.get(shown.id);
    return job?.request.attempt === shown.attempt && job.result === shown.result ? job : undefined;
  }

  cancel(shown: QueuedTransfer) {
    const job = this.current(shown);
    if (!job || !isUnfinished(job)) {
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
    this.finish(job, { kind: "canceled" });
  }

  // Other proposals are still choices. Only skip names already requested
  // or observed in this folder. The producer still checks for other writers.
  targets(destination: string) {
    const names = new Set<string>();
    for (const { request, result } of this.jobs.values()) {
      if (request.destination !== destination) continue;
      if (!result || result.kind === "exists" || result.kind === "copied" || result.kind === "moved") {
        names.add(request.targetName);
      }
    }
    return names;
  }

  suggest(shown: TransferConflict) {
    const job = this.jobs.get(shown.id);
    if (this.isStopping || !job || job.conflict !== shown || shown.proposal) return;
    suggestName(job, this.targets(job.request.destination));
    this.notify();
  }

  // Capture the conflict before looking for a name. A delayed suggestion
  // cannot replace a newer one, even after the proposal was withdrawn.
  propose(shown: TransferConflict, key: string | undefined) {
    const job = this.jobs.get(shown.id);
    if (this.isStopping || !job || job.conflict !== shown) return;
    if (key !== undefined && shown.proposal?.key === key) return;
    const offered = isNameKey(key) && key !== job.request.targetName ? key : undefined;
    job.conflict = conflictFor(job.request, offered);
    this.notify();
  }

  // Like Keep Both, Skip answers one exact choice. Stop applies to the
  // attempt even if another window has just changed the suggestion.
  skip(shown: TransferConflict) {
    const job = this.jobs.get(shown.id);
    if (this.isStopping || !job || job.conflict !== shown) return;
    this.finish(job, { kind: "canceled", isSkipped: true });
  }

  keepBoth(shown: TransferConflict) {
    const job = this.jobs.get(shown.id);
    if (this.isStopping || !job || job.conflict !== shown || !shown.proposal) return;
    this.restart(job, shown.proposal.key);
  }

  retry(shown: QueuedTransfer) {
    if (!this.canEnqueue) return;
    const job = this.current(shown);
    if (job?.result && !job.result.folder && resultPhase(job.result) === "failed") {
      this.restart(job, job.request.targetName);
    }
  }

  private restart(previous: Job, targetName: string) {
    const request = { ...previous.request, attempt: previous.request.attempt + 1, targetName };
    const next = this.stage(request, previous.binding);
    next.paste = previous.paste;
    next.committedBytes = previous.committedBytes;
    next.nextSuffix = previous.nextSuffix;
    const accept = () => {
      if (this.isStopping || this.jobs.get(request.id) !== previous) return;
      clearAnswerSave(previous);
      this.jobs.set(request.id, next);
      if (!next.result) this.waiting.add(next);
      // Wait for the request to commit. Replace competing choices before
      // notifying any view, so an older Keep Both cannot accept a new name.
      let taken: Set<string> | undefined;
      for (const job of this.jobs.values()) {
        if (job.request.destination === request.destination && job.conflict?.proposal?.key === targetName) {
          taken ??= this.targets(request.destination);
          suggestName(job, taken);
        }
      }
      this.schedule();
    };
    if (!this.requests) return accept();
    try {
      this.requests.submit([next], accept, previous);
    } catch {
      // A failed change of name or retry leaves the original result visible.
    }
  }

  // Clear the presentation, never the saved answer. A stale timer cannot
  // retire another attempt or a job whose answer is still waiting to save.
  clearFinished(rows: readonly QueuedTransfer[]) {
    let hasChanges = false;
    for (const row of rows) {
      const job = this.current(row);
      if (job && isWhole(job.result) && job.answerSave === undefined && !this.answerWrites.has(job)) {
        this.jobs.delete(row.id);
        this.meter.remove(row.id);
        hasChanges = true;
      }
    }
    if (hasChanges) this.notify();
  }

  dismiss(shown: QueuedTransfer) {
    const job = this.current(shown);
    if (job && !isUnfinished(job)) {
      try {
        if (this.requests && !this.requests.dismiss(job)) return;
      } catch {
        return;
      }
      const hadSave = job.answerSave !== undefined;
      clearAnswerSave(job);
      this.jobs.delete(shown.id);
      this.meter.remove(shown.id);
      if (hadSave) {
        this.schedule();
      } else {
        this.notify();
      }
    }
  }

  /** Dismisses what is said of an earlier run's unfinished copy. */
  forget(request: TransferAttempt) {
    try {
      this.requests?.forget(request);
    } catch {
      // The row stays, to be dismissed again.
    }
  }

  private notify() {
    this.listeners.forEach(listener => listener());
  }

  private stage(request: TransferAttempt, binding: TransferBinding | undefined) {
    const job: Job = { request, binding };
    const { source, destination, name, targetName } = request;
    // Apps and Config may be copied out of (accountPlaces.ts). Nothing is moved from them, and no
    // destination starts with a slash.
    const from = request.operation === "copy" && isLookOnly(source) && source !== HOME_PATH && isWindowPath(source)
      ? source.slice(1) : source;
    if (!isNameKey(name) || (from !== "" && !from.split("/").every(isNameKey))) {
      this.record(job, { kind: "invalidName", name: "from" });
    } else if (!isNameKey(targetName) || (destination !== "" && !destination.split("/").every(isNameKey))) {
      this.record(job, { kind: "invalidName", name: "to" });
    } else if (!binding) {
      this.record(job, { kind: "unsupported" });
    }
    return job;
  }

  private clearClaimWait() {
    if (this.claimWait !== undefined) clearTimeout(this.claimWait);
    this.claimWait = undefined;
  }

  // Keep the blocked copy first. The wake asks the host again for each
  // start. No claim in that pass can delay the remaining waiters again.
  private waitForClaim(job: Job) {
    this.waiting = new Set([job, ...this.waiting]);
    const timer = setTimeout(() => {
      if (this.claimWait !== timer || this.isStopping) return;
      this.claimWait = undefined;
      this.canWaitForClaim = false;
      this.schedule();
    }, CLAIM_WAIT_MS);
    this.claimWait = timer;
  }

  private schedule() {
    // A producer may enqueue more work or fail synchronously. Always ask
    // for each start, even when Keep Both leaves the summary unchanged.
    if (this.isScheduling) {
      this.scheduleAgain = true;
      return;
    }
    this.isScheduling = true;
    try {
      do {
        this.scheduleAgain = false;
        const job = !this.isStopping && this.claimWait === undefined && this.running < MAX_RUNNING
          ? this.waiting.values().next().value : undefined;
        this.publishWork(job ? "transfer" : undefined);
        if (job && this.waiting.delete(job)) {
          this.running++;
          void this.run(job);
          if (this.waiting.size && this.running < MAX_RUNNING) this.scheduleAgain = true;
        }
      } while (this.scheduleAgain);
    } finally {
      this.isScheduling = false;
      this.canWaitForClaim = true;
    }
    this.notify();
  }

  private async run(job: Job) {
    const { id, operation } = job.request;
    const controller = new AbortController();
    job.row = undefined;
    job.controller = controller;
    if (this.requests) {
      let claimed = false;
      try {
        claimed = this.requests.claim(job.request);
      } catch (error) {
        if (error instanceof ClaimBlocked && operation === "copy" && this.canWaitForClaim
          && this.jobs.get(id) === job && !this.isStopping && !controller.signal.aborted) {
          job.controller = undefined;
          this.running--;
          this.waitForClaim(job);
          this.schedule();
          return;
        }
        // An uncertain commit does not authorize a start either.
      }
      if (!claimed) {
        this.running--;
        this.jobs.delete(id);
        this.schedule();
        return;
      }
      job.isClaimed = true;
      if (controller.signal.aborted) {
        job.controller = undefined;
        this.running--;
        this.finish(job, { kind: "canceled" });
        return;
      }
    }
    if (operation === "move") {
      this.meter.observe({ id, phase: "renaming", completedBytes: 0 }, this.now());
    }

    let result: AttemptResult;
    try {
      result = await this.produce({ ...job.request }, {
        binding: copyBinding(job.binding!),
        signal: controller.signal,
        onProgress: ({ phase, completedBytes, totalBytes, items, byItems, item }) => {
          if (job.controller !== controller || controller.signal.aborted || operation !== "copy") {
            return;
          }
          if (completedBytes < (job.committedBytes ?? 0)) {
            return;
          }
          if (this.requests) {
            this.isSavingSample = true;
            try {
              if (!this.requests.progress(job.request, { phase, completedBytes, totalBytes, items, byItems, item })) return;
            } catch {
              // Skip a missed sample without interrupting the copy. The next
              // committed count is cumulative and will catch up the meter.
              return;
            } finally {
              this.isSavingSample = false;
            }
          }
          job.items = items;
          this.meter.observe({ id, phase, completedBytes, totalBytes, byItems }, this.now());
          this.notify();
        },
      });
    } catch {
      result = { kind: "failed" };
    }
    if (result.committedBytes !== undefined) {
      const { committedBytes, ...outcome } = result;
      if (operation === "copy" && resultPhase(outcome) !== "completed"
        && Number.isSafeInteger(committedBytes) && committedBytes > (job.committedBytes ?? 0)) {
        job.committedBytes = committedBytes;
      }
      result = outcome;
    }
    // A producer can report a cancellation, never a user's Skip. A late
    // commit still wins over Stop, but a late conflict cannot open a prompt.
    if (result.kind === "canceled" || (controller.signal.aborted && result.kind === "exists")) {
      result = result.folder ? { kind: "canceled", folder: result.folder } : { kind: "canceled" };
    }
    job.controller = undefined;
    this.running--;
    this.finish(job, result);
  }

  private finish(job: Job, result: TransferResult) {
    this.record(job, result);
    this.schedule();
  }

  private record(job: Job, result: TransferResult) {
    const canceledWaiter = result.kind === "canceled" && this.waiting.delete(job);
    if (canceledWaiter && !this.waiting.size) this.clearClaimWait();
    clearAnswerSave(job);
    const previous = job.result;
    job.row = undefined;
    // The same result identifies this attempt for every view and action.
    job.result = Object.freeze(result.kind === "exists" && result.sizes
      ? { ...result, sizes: Object.freeze({ ...result.sizes }) }
      : { ...result });
    const { id } = job.request;
    job.conflict = result.kind === "exists" ? conflictFor(job.request) : undefined;
    // A partial, unpublished copy contributes no bytes to the summary.
    const written = result.kind === "copied" && !result.isShared ? result.completedBytes : undefined;
    this.meter.remove(id);
    if (written !== undefined) {
      this.meter.observe({ id, phase: "completed", completedBytes: written, totalBytes: written }, this.now());
    }
    const requests = this.requests;
    if (requests && !this.isEnded && this.jobs.get(id) === job) {
      const observed = job.result;
      const save = () => {
        // A live reader can reenter the queue from the commit notification.
        const isNested = this.answerWrites.has(job);
        this.answerWrites.add(job);
        try {
          return requests.answer(job.request, observed, job.isClaimed ? "claimed" : "pending", previous);
        } catch {
          // Leave the durable claim as evidence if the answer cannot be saved.
        } finally {
          if (!isNested) {
            this.answerWrites.delete(job);
          }
        }
      };
      // One more write for a live claim or an individually canceled copy.
      // The canceled copy has already left the queue and cannot start.
      const canSaveAgain = job.isClaimed || (canceledWaiter && job.request.operation === "copy");
      if (save() === "busy" && canSaveAgain && !this.isStopping) {
        const timer = setTimeout(() => {
          if (job.answerSave !== timer) {
            return;
          }
          job.answerSave = undefined;
          if (!this.isStopping && this.jobs.get(id) === job && job.result === observed) {
            save();
          }
          this.schedule();
        }, ANSWER_SAVE_DELAY_MS);
        job.answerSave = timer;
      }
    }
  }
}
