// What Files says of the Trash now (T2884): from the dock's service, which the folders' controller has, to
// the Trash's. One for the process, as the service is.
import type { TrashReport } from "./foldersService.ts";

let report: TrashReport | undefined;
const listeners = new Set<() => void>();

export const trashReport = (): TrashReport | undefined => report;

export function setTrashReport(next: TrashReport | undefined): void {
  report = next;
  listeners.forEach(listener => listener());
}

export function subscribeTrashReport(listener: () => void): () => void {
  listeners.add(listener);
  return () => void listeners.delete(listener);
}
