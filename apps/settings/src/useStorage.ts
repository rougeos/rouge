import { controller } from "@rouge-kit/react";

// Read-only Storage design. Only the canvas supplies a disjoint disk breakdown.
// A missing measurement is distinct from a measured zero.
export type AppStorage = {
  readonly id: string;
  readonly name: string;
  // Allocated account data only. The program is shown separately in the breakdown.
  readonly bytes: number | undefined;
} & (
  | { readonly isInstalled: true; readonly program: number | undefined; readonly data: number | undefined;
      readonly cache: number | undefined; readonly temporary: number | undefined }
  | { readonly isInstalled: false; readonly retained: number | undefined }
);

export interface StorageReport {
  readonly diskCapacity: number;
  readonly account: {
    readonly capacity: number;
    readonly used: number;
    readonly free: number;
    readonly shared: number | undefined;
    readonly appData: number | undefined;
  };
  readonly apps: readonly AppStorage[];
  // Disk allocations outside the account. The pool can be bigger than the
  // amount this account could gain. The OS excludes programs and runtimes.
  readonly sharedPool: number | undefined;
  readonly programBytes: number | undefined;
  readonly fileBytes: number;
  // Independent, disjoint folder readings. Never add individual file allocations.
  readonly folders: readonly { readonly id: string; readonly name: string; readonly bytes: number }[];
  readonly files: readonly {
    readonly id: string;
    readonly name: string;
    readonly folderId: string;
    readonly folder: string;
    readonly bytes: number;
    readonly logicalSize: number;
  }[];
  readonly sharedRuntimes: number | undefined;
  readonly system: number | undefined;
  readonly reserve: number | undefined;
  // Absent only when this is the only account. Other accounts may have
  // a combined total, an unknown total, or individual sizes without paths.
  readonly others: {
    readonly total: number | undefined;
    readonly accounts: readonly { readonly id: string; readonly label: string; readonly bytes: number }[] | undefined;
  } | undefined;
}

export interface StorageController {
  readonly report: StorageReport | undefined;
  readonly isMeasuring: boolean;
  // What the person can still use, `free` and `shared` of their space file together: the figure the
  // desktop's notification goes by (T3118). It can be known before the report is.
  readonly free: number | undefined;
}

export const useStorage = controller(function useStorage(): StorageController {
  // Until the read-only service exists, only the canvas has a report.
  return { report: undefined, isMeasuring: false, free: undefined };
});
