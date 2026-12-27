// Internal accounting only. A number is a whole reading. Neither a partial
// reading nor a missing one can contribute zero to another measurement.
type Missing = { readonly kind: "partial" | "unavailable"; readonly reason: string };
type Amount = number | Missing | undefined;
type Coverage<T> =
  | { readonly kind: "whole"; readonly value: T }
  | { readonly kind: "partial"; readonly value: T; readonly reason: string }
  | { readonly kind: "unavailable"; readonly reason: string };

interface Program {
  readonly id: string;
  readonly reference: string;
  readonly isStarting: boolean;
  readonly estimate: Amount;
}

interface Programs {
  readonly inventory: Coverage<readonly Program[]>;
  // An independently measured whole estimate can outlive missing detail.
  readonly estimate?: number;
}

export type AppReading = {
  readonly id: string;
  readonly name: string;
} & (
  | { readonly data: Amount; readonly cache: Amount; readonly temporary: Amount }
  | { readonly bytes: Amount }
);

export interface PersonalFile {
  readonly kind: "file";
  readonly id: string;
  readonly name: string;
  readonly folder: string;
  readonly bytes: number;
  readonly logicalSize: number;
}

interface AppData {
  readonly appData: Amount;
  readonly reclaimableCache: Amount;
}

// Both inventories, the copies that start and the measurements belong to one reading.
export interface AppStorageReading {
  readonly account: AppData | undefined;
  readonly programs: { readonly account: Programs; readonly image: Programs };
  // Rows and unmatched bytes are already inside account.appData.
  readonly apps: Coverage<{ readonly rows: readonly AppReading[]; readonly unmatched: Amount }>;
  readonly sharedRuntimes: Amount;
}

export interface StorageReadings extends AppStorageReading {
  readonly diskCapacity: number;
  readonly account: (AppData & {
    readonly capacity: number;
    readonly free: number;
    readonly growth: Amount;
    readonly files: Amount;
  }) | undefined;
  // A plain list is a whole reading. A scan still in progress supplies coverage.
  readonly files: readonly PersonalFile[] | Coverage<readonly PersonalFile[]> | undefined;
  readonly system: Amount;
  readonly reserve: Amount;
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

function measured(value: Amount, limit = Number.MAX_SAFE_INTEGER) {
  return typeof value === "number" && Number.isSafeInteger(value) && value >= 0 && value <= limit ? value : undefined;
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

type Start = { readonly place: "account" | "image"; readonly reference: string };

// Installed-size estimates can count the same blocks several times. Never
// use them in the account bar, the app's private bytes or cache savings.
function programsByPlace(
  place: Start["place"], { inventory, estimate }: Programs, starts: Map<string, Start | undefined>,
) {
  const rows = inventory.kind === "unavailable" ? [] : inventory.value;
  const references = new Set<string>();
  const ambiguous = new Set<string>();
  for (const row of rows) {
    const [kind, id, arch, branch, extra] = row.reference.split("/");
    if (kind !== "app" || !id || id !== row.id || !arch || !branch || extra !== undefined || references.has(row.reference)) {
      ambiguous.add(row.reference);
    }
    references.add(row.reference);
  }
  // Count conflicting declarations even when a duplicate reference has
  // no usable estimate. Dropping it first could choose the other place.
  for (const { id, reference, isStarting } of rows) {
    if (isStarting) {
      starts.set(id, starts.has(id) || ambiguous.has(reference) ? undefined : { place, reference });
    }
  }
  const copies = rows.filter(row => !ambiguous.has(row.reference)).map(({ id, reference, estimate }) =>
    ({ id, reference, estimate: measured(estimate) }));
  const isComplete = inventory.kind === "whole" && !ambiguous.size;
  const total = estimate === undefined && isComplete
    ? sum(copies, copy => copy.estimate)
    : measured(estimate);
  return { copies, isComplete, estimate: total, reason: inventory.kind === "whole" ? undefined : inventory.reason };
}

// T803 names the copy that starts. Neither the largest estimate nor a running
// instance identifies that copy. Private usage belongs to the ID just once.
function appUsage(input: AppStorageReading, total: number | undefined, limit: number) {
  const starts = new Map<string, Start | undefined>();
  const account = programsByPlace("account", input.programs.account, starts);
  const image = programsByPlace("image", input.programs.image, starts);
  const isComplete = account.isComplete && image.isComplete;
  const known = new Set([...account.copies, ...image.copies].map(copy => copy.id));
  const detail = input.apps;
  const readings = detail.kind === "unavailable" ? [] : detail.value.rows;
  const distinct = unique(readings);
  const apps = (distinct ? readings : []).map(row => {
    const start = starts.get(row.id);
    const retained = row.id && isComplete && !known.has(row.id);
    const item = { id: row.id, name: row.name, start, status: start ? "active" : retained ? "retained" : "unmatched" } as const;
    if (!("data" in row)) return { ...item, bytes: measured(row.bytes, limit) };
    const data = measured(row.data, limit);
    const cache = measured(row.cache, limit);
    const temporary = measured(row.temporary, limit);
    const bytes = measured(sum([data, cache, temporary], value => value), limit);
    return { ...item, data, cache, temporary, bytes };
  }).sort(largest);
  const programs = { account, image, starts: starts as ReadonlyMap<string, Start | undefined> };
  const unmatched = detail.kind === "whole" ? measured(detail.value.unmatched, limit) : undefined;
  const usage = {
    apps, programs, appData: total, sharedRuntimes: measured(input.sharedRuntimes),
    detailReason: detail.kind === "whole" ? undefined : detail.reason,
  };
  const incomplete = { ...usage, split: undefined, reclaimableCache: undefined };
  if (!distinct || total === undefined || unmatched === undefined) return incomplete;

  // Unmatched is reported explicitly. A gap is not an estimate of it.
  const parts = { active: 0, retained: 0, unmatched };
  let remaining = total - unmatched;
  for (const app of apps) {
    if (app.bytes === undefined || app.bytes > remaining) return incomplete;
    remaining -= app.bytes;
    parts[app.status] += app.bytes;
  }
  if (remaining !== 0) return incomplete;
  const split = { ...parts, retained: isComplete ? parts.retained : undefined };
  const cache = sum(apps, app => {
    if (app.status !== "active") return 0;
    return "cache" in app ? measured(app.cache) : undefined;
  });
  const reclaimableCache = isComplete && !parts.unmatched && cache !== undefined
    ? measured(input.account?.reclaimableCache, cache) : undefined;
  return { ...usage, split, reclaimableCache };
}

// The disk service measures at a different time. Only the app reading can
// bound its own rows, even if it reports more than the disk's earlier usage.
export function appStorage(input: AppStorageReading | undefined) {
  if (!input) {
    return undefined;
  }
  const total = measured(input.account?.appData);
  return appUsage(input, total, total ?? Number.MAX_SAFE_INTEGER);
}

// Free is a direct account reading. Never infer it by subtracting categories
// from the physical disk, which can appear fully allocated.
function accountUsage({ account, diskCapacity }: StorageReadings) {
  if (!account) return undefined;
  const { capacity, free } = account;
  if (!measured(capacity, diskCapacity) || measured(free, capacity) === undefined) return undefined;
  const used = capacity - free;
  const growth = measured(account.growth, diskCapacity - capacity);
  const files = measured(account.files, used);
  const appData = measured(account.appData, used);
  if (files !== undefined && appData !== undefined && files > used - appData) return undefined;
  const rest = used - (files ?? 0) - (appData ?? 0);
  const parts: StoragePart[] = [];
  if (files !== undefined) parts.push({ tone: "files", bytes: files });
  if (appData !== undefined) parts.push({ tone: "apps", bytes: appData });
  if (rest) parts.push({ tone: "rest", bytes: rest });
  parts.push({ tone: "free", bytes: free });
  return {
    capacity, free, used, growth, available: growth === undefined ? undefined : free + growth,
    files, appData, rest, parts,
  };
}

function largeFiles(input: StorageReadings["files"], limit: number) {
  const reading = input ?? { kind: "unavailable" as const, reason: "not-known" };
  const source = "kind" in reading ? reading : { kind: "whole" as const, value: reading };
  const rows = source.kind === "unavailable" ? [] : source.value;
  // Count first. Even an invalid size leaves another row with that ID ambiguous.
  const counts = new Map<string, number>();
  for (const { id } of rows) counts.set(id, (counts.get(id) ?? 0) + 1);
  const files = rows.filter(file => counts.get(file.id) === 1 && measured(file.bytes, limit) !== undefined
    && measured(file.logicalSize) !== undefined).sort(largest);
  const fileCoverage: Missing | { readonly kind: "whole" } = source.kind !== "whole"
    ? { kind: source.kind, reason: source.reason }
    : files.length === rows.length ? { kind: "whole" } : { kind: "partial", reason: "invalid-rows" };
  return { files, fileCoverage };
}

export function storageReport(input: StorageReadings | undefined) {
  if (!input || !measured(input.diskCapacity)) return undefined;
  const { diskCapacity, files, others } = input;
  const account = accountUsage(input);
  const usage = appUsage(input, account?.appData, account?.appData ?? account?.used ?? diskCapacity);
  const accounts = others?.accounts;
  const people = others && measured(others.total, diskCapacity) !== undefined
    && (!accounts || (unique(accounts) && sum(accounts, row => measured(row.bytes, diskCapacity)) === others.total))
    ? { total: others.total, accounts: accounts?.map(({ id, label, bytes }) => ({ id, label, bytes })).sort(largest) }
    : undefined;
  return {
    diskCapacity,
    account: account && { ...account, reclaimableCache: usage.reclaimableCache },
    programs: usage.programs, apps: usage.apps, split: usage.split,
    detailReason: usage.detailReason,
    ...largeFiles(files, account?.used ?? diskCapacity),
    sharedRuntimes: usage.sharedRuntimes,
    system: measured(input.system, diskCapacity),
    reserve: measured(input.reserve, diskCapacity),
    others: people,
  };
}

export type StorageReport = NonNullable<ReturnType<typeof storageReport>>;
