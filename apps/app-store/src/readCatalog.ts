// The packaged reader's JSON lines are provisional until the entire import succeeds (T2069).
import { spawn } from "node:child_process";
import { randomUUID } from "node:crypto";
import { constants } from "node:fs";
import { open, unlink, type FileHandle } from "node:fs/promises";
import { isAbsolute, join } from "node:path";
import {
  appFolders, appHelper, catalogueOf, readCatalogueText, type AppSource, type CatalogueOf,
  type CatalogueReadStop, type InstalledApps, type ServiceResult,
} from "@rouge-kit/system";
import { isCachedIconName, isFlatPort, type CatalogEntry, type FlatPortValidation } from "./listings.ts";

/** The caller must reread List before trying this source again. */
export class CatalogChanged extends Error {}

/** A lost connection left the catalog unconfirmed (T2609). */
export class CatalogInterrupted extends Error {
  name = "CatalogInterrupted";
}

// List reports a lost answer as unknown, Text and Art as interrupted.
// Before the write, Kit can report a closed socket as noConnection
// or a refused connection as noService. Explicit refusals stay final.
export function wasInterrupted(result: ServiceResult<InstalledApps> | CatalogueReadStop) {
  return (result.kind === "unknown" || result.kind === "interrupted") && result.reason === "closed" ||
    result.kind === "notSent" && (result.reason === "noConnection" || result.reason === "noService");
}

// Try at 1, 3 and 7 seconds to span a five-second restart without polling
// an absent socket forever. Watch still covers a later reconnection.
export function catalogRetry(signal: AbortSignal) {
  let delay = 1_000;
  return (resume: () => void) => {
    if (signal.aborted || delay > 4_000) {
      return false;
    }
    const stop = () => clearTimeout(timer);
    const timer = setTimeout(() => {
      signal.removeEventListener("abort", stop);
      resume();
    }, delay);
    signal.addEventListener("abort", stop, { once: true });
    delay *= 2;
    return true;
  };
}

// Match catalog-reader/src/main.rs. FlatPort fields exclude control
// characters, so only quotes and backslashes can double in JSON.
const MAX_BYTES = 24 << 20;
const MAX_FIELD = 16 << 10;
const MAX_LINE = 3 * 6 * MAX_FIELD + 16 * 336 + 2 * (6 * 256 + 1024) + 256;
const DISCLOSURES = [
  "secret-service-keyring", "documents-folder-access", "pictures-folder-access", "videos-folder-access",
  "music-folder-access", "media-folders-access", "direct-camera-v4l2", "usb-license-dongle",
  "xwayland-required", "proprietary-extra-data",
];

function codes<T extends string>(value: string, known: readonly T[]): readonly T[] | undefined {
  const items = value.split(",");
  if (items.length <= known.length && new Set(items).size === items.length &&
      items.every((item): item is T => known.some(code => code === item))) {
    return items;
  }
}

// Unsupported details never hide a listing. Keep the historical result
// together so that a tier cannot be mistaken for a test on this machine.
function validation(value: unknown): FlatPortValidation | undefined {
  if (!value || typeof value !== "object" || Array.isArray(value)) {
    return undefined;
  }
  for (const [key, field] of Object.entries(value)) {
    if (!["tier", "wayland", "sandbox", "disclosures", "testedVersion", "testedArch", "testedDate"].includes(key) ||
        typeof field !== "string" || !field || field.trim() !== field || /[\p{C}\p{Zl}\p{Zp}]/u.test(field) ||
        Buffer.byteLength(field) > (key === "disclosures" ? 1024 : 256)) {
      return undefined;
    }
  }
  const fields = value as Partial<Record<string, string>>;
  const { tier, wayland, sandbox, testedVersion: version, testedDate: date, testedArch } = fields;
  const disclosures = fields.disclosures === undefined ? [] : codes(fields.disclosures, DISCLOSURES);
  if ((tier !== "gold" && tier !== "silver" && tier !== "compatible" && tier !== "pending") ||
      (wayland !== "native" && wayland !== "xwayland-required") ||
      (sandbox !== "strict" && sandbox !== "disclosed") || !disclosures) {
    return undefined;
  }
  if (!version && !testedArch && !date) {
    return { wayland, sandbox, disclosures };
  }
  const architectures = testedArch && codes(testedArch, ["x86_64", "aarch64"]);
  if (tier === "pending" || !version || !architectures || !date || !/^\d{4}-\d{2}-\d{2}$/.test(date) ||
      !Number.isFinite(Date.parse(date)) || new Date(date).toISOString().slice(0, 10) !== date) {
    return undefined;
  }
  return { wayland, sandbox, disclosures, tested: { tier, version, architectures, date } };
}

function isField(value: unknown): value is string {
  return typeof value === "string" && value.trim().length > 0 && Buffer.byteLength(value) <= MAX_FIELD;
}

function isArtwork(items: unknown): boolean {
  return Array.isArray(items) && items.length > 0 && items.length <= 16 &&
    items.every(icon => icon && typeof icon === "object" && Object.keys(icon).length === 4 &&
      icon.type === "cached" && isCachedIconName(icon.name) &&
      (icon.width === 64 || icon.width === 128) && icon.height === icon.width);
}

function isEntry(value: object): value is Omit<CatalogEntry, "flatport"> {
  return "bundle" in value && isField(value.bundle) &&
    (!("name" in value) || isField(value.name)) &&
    (!("summary" in value) || isField(value.summary)) &&
    (!("artwork" in value) || isArtwork(value.artwork)) &&
    Object.keys(value).every(key => key === "bundle" || key === "name" || key === "summary" ||
      key === "artwork" || key === "flatport");
}

function hasFinalCounts(item: object, records: number) {
  // A component may contribute no listings, or up to 16 Flatpak bundles.
  return "records" in item && item.records === records &&
    "components" in item && typeof item.components === "number" && Number.isInteger(item.components) &&
    item.components >= 0 && item.components <= 20_000 && records <= item.components * 16 &&
    Object.keys(item).length === 2;
}

async function readEntries(helper: string, fd: number, signal: AbortSignal, flatportCatalog?: CatalogueOf): Promise<CatalogEntry[]> {
  signal.throwIfAborted();
  const child = spawn(helper, [String(process.pid)], {
    cwd: "/", env: {}, shell: false, stdio: ["ignore", "pipe", "ignore", fd],
    timeout: 10_000, killSignal: "SIGKILL", signal,
  });
  // An abort or failed launch can emit an error before close. Keep the
  // controller's read slot until the child and its pipe have both closed.
  let failure: Error | undefined;
  child.on("error", error => { failure = error; });
  const closed = new Promise<number | null>(resolve => child.once("close", resolve));
  const entries: CatalogEntry[] = [];
  const decoder = new TextDecoder("utf-8", { fatal: true });
  let pending = "";
  let bytes = 0;
  let hasCounts = false;
  try {
    if (!child.stdout) {
      throw new Error("Missing catalog pipe");
    }
    for await (const chunk of child.stdout) {
      signal.throwIfAborted();
      bytes += chunk.length;
      if (bytes > MAX_BYTES) {
        throw new Error("Catalog output limit");
      }
      const lines = (pending + decoder.decode(chunk, { stream: true })).split("\n");
      pending = lines.pop()!;
      if (pending.length > MAX_LINE) {
        throw new Error("Catalog line limit");
      }
      for (const line of lines) {
        if (hasCounts || line.length > MAX_LINE) {
          throw new Error("Unexpected catalog output");
        }
        const item: unknown = JSON.parse(line);
        if (!item || typeof item !== "object" || Array.isArray(item)) {
          throw new Error("Invalid catalog record");
        }
        if (hasFinalCounts(item, entries.length)) {
          hasCounts = true;
        } else if (entries.length < 30_000 && isEntry(item)) {
          if (!("flatport" in item)) {
            entries.push(item);
            continue;
          }
          const { flatport, ...entry } = item;
          const details = flatportCatalog && validation(flatport);
          entries.push(details && flatportCatalog
            ? { ...entry, flatport: { catalog: flatportCatalog, bundle: entry.bundle, details } }
            : entry);
        } else {
          throw new Error("Invalid catalog listing or counts");
        }
      }
    }
    if (!hasCounts || pending || decoder.decode()) {
      throw new Error("Incomplete catalog");
    }
  } catch (error) {
    child.kill("SIGKILL");
    await closed;
    signal.throwIfAborted();
    throw failure ?? error;
  }
  const code = await closed;
  signal.throwIfAborted();
  if (failure || code !== 0) {
    throw failure ?? new Error("Catalog reader failed");
  }
  return entries;
}

// Text and Art are both provisional. Only a new List can identify a
// replacement, including a source that disappeared during a read.
export function checkCatalog(stop: CatalogueReadStop) {
  if (wasInterrupted(stop)) {
    throw new CatalogInterrupted();
  }
  if (stop.kind === "changed" || (stop.kind === "failed" && stop.error === "UnknownSource")) {
    throw new CatalogChanged();
  }
}

// Create both handles while the file is empty, unlink it before writing,
// and hand the helper only a read-only descriptor at offset zero.
export async function withCatalogFile<T>(
  cache: string, bytes: Uint8Array, signal: AbortSignal, read: (file: FileHandle) => Promise<T>,
): Promise<T> {
  signal.throwIfAborted();
  const path = join(cache, `catalog-${randomUUID()}`);
  const writer = await open(path, "wx", 0o600);
  let file: FileHandle | undefined;
  try {
    try {
      try {
        file = await open(path, constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK);
      } finally {
        await unlink(path);
      }
      const a = await writer.stat({ bigint: true });
      const b = await file.stat({ bigint: true });
      if (a.dev !== b.dev || a.ino !== b.ino || a.nlink !== 0n) {
        throw new Error("Replaced catalog file");
      }
      await writer.writeFile(bytes, { signal });
    } finally {
      await writer.close();
    }
    signal.throwIfAborted();
    return await read(file);
  } finally {
    await file?.close();
    signal.throwIfAborted();
  }
}

// T2070 emits untranslated fields for all bundles. prepareListings selects
// the architecture and branch only after every record has been accounted for.
export async function readCatalog(
  source: AppSource, _architecture: string, signal: AbortSignal, _locale?: string,
): Promise<readonly CatalogEntry[] | undefined> {
  signal.throwIfAborted();
  const helper = appHelper();
  const catalog = source.isOn && catalogueOf(source);
  if (!helper || !catalog) {
    return undefined;
  }
  if (!isAbsolute(helper)) {
    throw new Error("Invalid catalog reader path");
  }
  const { cache } = appFolders();
  if (!cache) {
    return undefined;
  }
  // Kit checks each part and the 16 MiB limit. Copy the borrowed bytes
  // synchronously into a single allocation for this transfer.
  let bytes: Buffer | undefined;
  let size = 0;
  const result = await readCatalogueText(catalog, {
    signal,
    onPart: (part, total) => {
      signal.throwIfAborted();
      bytes ??= Buffer.allocUnsafe(total);
      bytes.set(part, size);
      size += part.byteLength;
    },
  });
  signal.throwIfAborted();
  if (result.kind !== "done") {
    checkCatalog(result);
    return undefined;
  }
  if (!bytes || size !== bytes.length || size !== result.size) {
    throw new Error("Incomplete catalog transfer");
  }
  return withCatalogFile(cache, bytes, signal, file =>
    readEntries(helper, file.fd, signal, isFlatPort(source) ? catalog : undefined));
}
