// T803 supplies one authorized set of readings, in bytes, per update.
// The account categories are disjoint allocated space. Large files are
// examples and can share blocks. T807's disk (program) and shared_disk
// (runtimes and extensions) are separate installed-size estimates. Two
// versions can count a shared file twice. Neither measures space freed.
export type AppReading = {
  readonly kind: "app";
  readonly id: string;
  readonly name: string;
} & (
  | { readonly isInstalled: true; readonly program: number | undefined; readonly data: number | undefined;
      readonly cache: number | undefined; readonly temporary: number | undefined }
  | { readonly isInstalled: false; readonly retained: number | undefined }
);

export type AppStorage = AppReading & {
  readonly privateBytes: number | undefined;
  readonly bytes: number | undefined;
};

export interface PersonalFile {
  readonly kind: "file";
  readonly id: string;
  readonly name: string;
  readonly folder: string;
  readonly bytes: number;
  readonly logicalSize: number;
}

export interface StorageReadings {
  readonly diskCapacity: number;
  readonly account: {
    readonly capacity: number;
    readonly free: number;
    readonly growth: number | undefined;
    readonly files: number | undefined;
    readonly appData: number | undefined;
    readonly reclaimableCache: number | undefined;
  };
  // All apps, including removed apps with retained data. Omit the list
  // if the inventory itself is incomplete. Individual readings can be missing.
  readonly apps: readonly AppReading[] | undefined;
  readonly files: readonly PersonalFile[];
  readonly sharedRuntimes: number | undefined;
  readonly system: number | undefined;
  readonly reserve: number | undefined;
  // Only the totals T803 already authorized. No other account’s files.
  readonly others: {
    readonly total: number;
    readonly accounts: readonly { readonly id: string; readonly label: string; readonly bytes: number }[] | undefined;
  } | undefined;
}

export interface StoragePart {
  readonly tone: "files" | "apps" | "rest" | "free";
  readonly bytes: number;
}

export interface StorageReport extends StorageReadings {
  readonly account: StorageReadings["account"] & {
    readonly used: number;
    readonly available: number | undefined;
    readonly rest: number;
    readonly parts: readonly StoragePart[];
  };
  readonly apps: readonly AppStorage[];
  readonly appTotals?: { readonly programs: number; readonly data: number; readonly total: number };
}

function measured(value: number | undefined, limit = Number.MAX_SAFE_INTEGER) {
  return value !== undefined && Number.isSafeInteger(value) && value >= 0 && value <= limit ? value : undefined;
}

function sum<T>(rows: readonly T[], read: (row: T) => number | undefined) {
  let total = 0;
  for (const row of rows) {
    const value = read(row);
    if (value === undefined || !Number.isSafeInteger(total + value)) return undefined;
    total += value;
  }
  return total;
}

function unique(rows: readonly { readonly id: string }[]) {
  return new Set(rows.map(row => row.id)).size === rows.length;
}

function largest(a: { readonly bytes: number | undefined }, b: { readonly bytes: number | undefined }) {
  return (b.bytes ?? -1) - (a.bytes ?? -1);
}

// Free is a direct account reading. Never try to infer it by subtracting
// categories from the physical disk, which can appear fully allocated.
export function storageReport(input: StorageReadings | undefined): StorageReport | undefined {
  if (!input?.account) return undefined;
  const { diskCapacity, account, files, others } = input;
  const { capacity, free } = account;
  if (!measured(diskCapacity) || !measured(capacity, diskCapacity)
    || measured(free, capacity) === undefined) return undefined;

  const used = capacity - free;
  const growth = measured(account.growth, diskCapacity - capacity);
  const personal = measured(account.files, used);
  const appData = measured(account.appData, used);
  if (personal !== undefined && appData !== undefined && personal > used - appData) return undefined;
  const rest = used - (personal ?? 0) - (appData ?? 0);
  const parts: StoragePart[] = [];
  if (personal !== undefined) parts.push({ tone: "files", bytes: personal });
  if (appData !== undefined) parts.push({ tone: "apps", bytes: appData });
  if (rest) parts.push({ tone: "rest", bytes: rest });
  parts.push({ tone: "free", bytes: free });

  const inventory = input.apps && unique(input.apps) ? input.apps : undefined;
  const apps = inventory?.map((app): AppStorage => {
    if (!app.isInstalled) {
      const retained = measured(app.retained, appData ?? used);
      return { ...app, retained, privateBytes: retained, bytes: retained };
    }
    const program = measured(app.program);
    const data = measured(app.data, appData ?? used);
    const cache = measured(app.cache, appData ?? used);
    const temporary = measured(app.temporary, appData ?? used);
    const privateBytes = measured(sum([data, cache, temporary], value => value), appData ?? used);
    const bytes = sum([program, privateBytes], value => value);
    return { ...app, program, data, cache, temporary, privateBytes, bytes };
  }).sort(largest);
  const programs = apps && sum(apps, app => app.isInstalled ? app.program : 0);
  const data = apps && sum(apps, app => app.privateBytes);
  const total = apps && sum(apps, app => app.bytes);
  const appTotals = programs !== undefined && data !== undefined && data === appData && total !== undefined
    ? { programs, data, total } : undefined;
  // The service estimates disposable bytes. Even a fully measured cache
  // is not a promise that deleting it would free that much.
  const cache = apps && sum(apps, app => app.isInstalled ? app.cache : 0);
  const reclaimableCache = appTotals && cache !== undefined ? measured(account.reclaimableCache, cache) : undefined;

  const accounts = others?.accounts;
  const people = others && measured(others.total, diskCapacity) !== undefined
    && (!accounts || (unique(accounts) && sum(accounts, row => measured(row.bytes, diskCapacity)) === others.total))
    ? { total: others.total, accounts: accounts?.map(({ id, label, bytes }) => ({ id, label, bytes })).sort(largest) }
    : undefined;

  return {
    diskCapacity,
    account: {
      capacity, free, used, growth, available: growth === undefined ? undefined : free + growth,
      files: personal, appData, rest, parts, reclaimableCache,
    },
    apps: apps ?? [], appTotals,
    files: unique(files) ? files.filter(file => measured(file.bytes, used) !== undefined
      && measured(file.logicalSize) !== undefined).sort(largest) : [],
    sharedRuntimes: measured(input.sharedRuntimes),
    system: measured(input.system, diskCapacity),
    reserve: measured(input.reserve, diskCapacity),
    others: people,
  };
}
