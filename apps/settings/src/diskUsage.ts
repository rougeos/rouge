import type { StorageFigure, StorageReport } from "@rouge-kit/system";

// Kit bounds each byte count. Their sum must still be exact.
function measuredBytes(figures: readonly StorageFigure[]) {
  const bytes = figures.reduce((sum, figure) => figure.kind === "missing" ? sum : sum + figure.bytes, 0);
  return Number.isSafeInteger(bytes) ? bytes : undefined;
}

// Check the detail against Other People without using it to fill in a missing total.
function accountRows({ view, accounts, others }: StorageReport) {
  if (view !== "admin" || !accounts) {
    return undefined;
  }
  const holds = accounts.map(row => row.holds);
  const coverage = holds.every(figure => figure.kind === "whole") ? "whole"
    : holds.every(figure => figure.kind === "missing") ? "missing" : "partial";
  return coverage === others.kind && (others.kind === "missing" || measuredBytes(holds) === others.bytes)
    ? accounts : undefined;
}

// Replace the entire result on each reading, including when access is lost.
export function diskUsage(report: StorageReport | undefined) {
  if (!report) {
    return undefined;
  }
  const { view, capacity, used, free, shared, others, system, kept } = report;
  const parts = [used, free, shared, others, system, kept];
  const measured = measuredBytes(parts);
  const isComplete = parts.every(figure => figure.kind === "whole");
  const partition = capacity.kind === "whole" && measured !== undefined && measured <= capacity.bytes
    && (!isComplete || measured === capacity.bytes)
    ? { isComplete, unmeasured: capacity.bytes - measured } : undefined;

  // A partial shared figure is a lower bound. It cannot establish a ceiling.
  const limit = capacity.kind === "whole" ? capacity.bytes : Number.MAX_SAFE_INTEGER;
  const writableNow = free.kind === "whole" && free.bytes <= limit ? free.bytes : undefined;
  const upTo = writableNow !== undefined && shared.kind === "whole" && shared.bytes <= limit - writableNow
    ? writableNow + shared.bytes : undefined;
  return {
    view, capacity, used, free, shared, others, system, kept,
    accounts: accountRows(report), writableNow, upTo, partition,
  };
}
