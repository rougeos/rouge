// Files transfer measurements (T798). Each observation describes the whole
// operation, regardless of how many windows show it.

/** A copy that shares data goes by its items: bytes that are not written measure nothing. */
export interface ByItems {
  /** Never goes back. Omitted where the items could not all be counted. */
  readonly fraction?: number;
}

export interface TransferObservation {
  readonly id: string;
  readonly phase: "discovering" | "copying" | "renaming" | "finalizing" | "conflict" | "completed" | "canceled" | "failed";
  /** Cumulative bytes written. A same-volume rename writes zero bytes. */
  readonly completedBytes: number;
  /** Omit until known, and throughout a same-volume rename. */
  readonly totalBytes?: number;
  /** Set where the progress is by items. There is no rate then (D518). */
  readonly byItems?: ByItems;
}

export interface TransferProgress extends TransferObservation {
  /** Of the bytes, or of `byItems`. The last write can still be followed by a failed commit. */
  readonly fraction: number | undefined;
  /** Zero after a full window without progress. Undefined when unmeasured. */
  readonly bytesPerSecond: number | undefined;
}

export interface TransferSnapshot {
  readonly transfers: readonly TransferProgress[];
  /** Combined speed, available when every nonempty copy has a rate. */
  readonly bytesPerSecond: number | undefined;
}

interface Sample {
  readonly at: number;
  readonly completedBytes: number;
}

interface Transfer {
  readonly observation: TransferObservation;
  readonly at: number;
  readonly samples: Sample[];
}

const WINDOW_MS = 2_000;
export const SAMPLE_MS = 100;
const MIN_RATE_MS = 1_000;

function record(samples: Sample[], at: number, completedBytes: number) {
  // Keep the baseline at or just before the window and the first and last
  // readings in each 100 ms interval since. At most 43 samples in a burst.
  while (samples.length > 1 && samples[1].at <= at - WINDOW_MS) {
    samples.shift();
  }
  const last = samples.at(-1);
  const previous = samples.at(-2);
  // Kit can give zero and the current count in the same poll. Start
  // measuring at that count, without charging those bytes to the next poll.
  if (samples.length === 1 && last?.completedBytes === 0 && completedBytes > 0 && at - last.at < SAMPLE_MS) {
    samples.pop();
  } else if (previous && last &&
    (last.at === at || Math.floor(at / SAMPLE_MS) === Math.floor(previous.at / SAMPLE_MS))) {
    // Losing the first reading after a stall spreads the next writes over
    // the whole pause. Replace only a duplicate time or a middle reading.
    samples.pop();
  }
  samples.push({ at, completedBytes });
}

function recentRate(samples: readonly Sample[], now: number): number | undefined {
  const last = samples.at(-1);
  if (!last || !Number.isFinite(now) || now < last.at) {
    return undefined;
  }
  const cutoff = now - WINDOW_MS;
  if (last.at <= cutoff) {
    return 0;
  }
  // Wait for a second of measurements, even if a view keeps reading.
  const first = samples[0];
  if (last.at - first.at < MIN_RATE_MS) {
    return undefined;
  }
  const index = samples.findLastIndex(sample => sample.at <= cutoff);
  if (index < 0) {
    if (last.completedBytes === first.completedBytes) {
      return undefined;
    }
    const rate = (last.completedBytes - first.completedBytes) * 1_000 / (now - first.at);
    return Number.isFinite(rate) ? rate : undefined;
  }
  // Count only the part of a reporting interval inside the window. With
  // sparse reports, dropping a whole interval at once can make the rate
  // jump up while the writer is idle.
  const before = samples[index];
  const after = samples[index + 1];
  const share = (after.at - cutoff) / (after.at - before.at);
  const bytes = last.completedBytes - after.completedBytes + (after.completedBytes - before.completedBytes) * share;
  return bytes * 1_000 / WINDOW_MS;
}

function progress({ observation, samples }: Transfer, now: number): TransferProgress {
  const { phase, completedBytes, totalBytes, byItems } = observation;
  const fraction = phase !== "copying" && phase !== "completed" ? undefined
    : byItems ? byItems.fraction
      : totalBytes !== undefined && totalBytes > 0 ? completedBytes / totalBytes : undefined;
  const bytesPerSecond = phase === "copying" && totalBytes !== 0 && !byItems ? recentRate(samples, now) : undefined;
  return { ...observation, fraction, bytesPerSecond };
}

export function isMeasuringRate(row: TransferProgress) {
  return row.phase === "copying" && row.totalBytes !== 0 && !row.byItems && row.bytesPerSecond === undefined;
}

export function combinedRate(transfers: readonly TransferProgress[]) {
  let sum: number | undefined;
  for (const row of transfers) {
    if (row.phase !== "copying" || row.totalBytes === 0 || row.byItems) continue;
    if (row.bytesPerSecond === undefined) return undefined;
    sum = (sum ?? 0) + row.bytesPerSecond;
  }
  return sum;
}

// Feed one meter from the source of progress. Use one monotonic clock in
// milliseconds for both methods. Reading it never changes the measurements.
export class TransferMeter {
  private readonly transfers = new Map<string, Transfer>();

  observe(observation: TransferObservation, at = performance.now()) {
    const { id, phase, completedBytes, totalBytes, byItems } = observation;
    const previous = this.transfers.get(id);
    const before = previous?.observation;
    if (!Number.isFinite(at) || at < 0 || (previous && at < previous.at)
      || !Number.isSafeInteger(completedBytes) || completedBytes < 0
      || (before && completedBytes < before.completedBytes)) {
      return;
    }
    // A trailing progress callback cannot reopen an operation.
    if (before?.phase === "completed" || before?.phase === "canceled" || before?.phase === "failed"
      || (before?.phase === "finalizing" && phase === "copying")) {
      return;
    }

    const samples = previous?.observation.phase === "copying" && phase === "copying" ? previous.samples : [];
    if (phase === "copying") {
      record(samples, at, completedBytes);
    }
    // If the size estimate no longer fits, keep the count and drop the estimate.
    const total = totalBytes !== undefined && Number.isSafeInteger(totalBytes) && totalBytes >= completedBytes
      && phase !== "renaming" && (phase !== "completed" || totalBytes === completedBytes)
      ? totalBytes : undefined;
    const measured = { id, phase, completedBytes, totalBytes: total, ...(byItems && { byItems }) };
    this.transfers.set(id, { observation: measured, at, samples });
  }

  get(id: string, now: number) {
    const transfer = this.transfers.get(id);
    return transfer && progress(transfer, now);
  }

  snapshot(now = performance.now()): TransferSnapshot {
    const transfers = Array.from(this.transfers.values(), transfer => progress(transfer, now));
    const bytesPerSecond = combinedRate(transfers);
    return { transfers, bytesPerSecond };
  }

  /** Retire a transfer once its producer has stopped. A view closing never retires it. */
  remove(id: string) {
    this.transfers.delete(id);
  }
}
