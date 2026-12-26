import { types } from "node:util";
import { loadHost, type NativeHost } from "@rouge-kit/react/platform";

/** The most names a call takes. A longer list goes in several calls. */
export const MAX_NAMES = 65_536;
const MAX_FILTERS = 256;
/** Kinds and patterns, of all the filters together. */
const MAX_ENTRIES = 2048;
/** As many as a file's name has at most, and a MIME type. */
const MAX_ENTRY_BYTES = 255;

/** One line of a file dialog's menu of filters. A file that fits one of its kinds or patterns is shown. */
export interface FileFilter {
  readonly name: string;
  /** MIME types: "text/plain", "image/*". */
  readonly kinds: readonly string[];
  /** Patterns of names, whose case counts: "*.png", "*.[pP][nN][gG]". */
  readonly patterns: readonly string[];
}

export interface MatchOptions {
  /** Gives the match up. The promise settles at once. */
  readonly signal?: AbortSignal;
}

/** What the filters say of each name. Names and filters go by their index in the lists of the call; another
 *  index throws. */
export interface FilterMatches {
  fits(name: number, filter: number): boolean;
  /** The image's MIME database has no kind for this name, so a filter by kind could not tell. Never said when no
   *  filter needed one. */
  isUnknown(name: number): boolean;
}

export type MatchResult = { readonly kind: "matched"; readonly matches: FilterMatches } | { readonly kind: "canceled" };

/** Which of `names`, the names of files in a folder, each of `filters` lets through. By the names alone: no file
 *  is looked at. A folder has no kind: leave folders out, and show them always. Ask once for all the filters:
 *  another choice in the menu then needs no new call. */
export async function matchFilters(
  names: readonly (string | Uint8Array)[],
  filters: readonly Pick<FileFilter, "kinds" | "patterns">[],
  options: MatchOptions = {},
): Promise<MatchResult> {
  checkFilters(filters);
  const packed = packNames(names);
  const count = { names: names.length, filters: filters.length };
  const { signal } = options;
  if (signal?.aborted) {
    return { kind: "canceled" };
  }
  const host: NativeHost = loadHost();
  if (!host.matchFilters || !host.MatchCancel) {
    throw new Error("the filters of a file dialog: the native module is older than @rouge-kit/apps; build it again");
  }
  const cancel = new host.MatchCancel();
  const asked = host.matchFilters(packed, count.names, filters.map(f => ({ kinds: [...f.kinds], patterns: [...f.patterns] })), cancel);
  return new Promise((resolve, reject) => {
    const giveUp = () => {
      cancel.cancel();
      resolve({ kind: "canceled" });
    };
    signal?.addEventListener("abort", giveUp, { once: true });
    asked
      .then(bits => resolve(bits ? { kind: "matched", matches: readMatches(bits, count) } : { kind: "canceled" }), reject)
      .finally(() => signal?.removeEventListener("abort", giveUp));
  });
}

function checkFilters(filters: readonly Pick<FileFilter, "kinds" | "patterns">[]) {
  const entries = filters.flatMap(filter => [...filter.kinds, ...filter.patterns]);
  if (filters.length > MAX_FILTERS || entries.length > MAX_ENTRIES || entries.some(entry => Buffer.byteLength(entry) > MAX_ENTRY_BYTES)) {
    throw new RangeError(
      `expected at most ${MAX_FILTERS} filters, with ${MAX_ENTRIES} kinds and patterns in all, each of at most ${MAX_ENTRY_BYTES} bytes`,
    );
  }
}

/** The names in one piece, each ended by a zero byte, which no file's name has. */
function packNames(names: readonly (string | Uint8Array)[]): Uint8Array {
  if (names.length > MAX_NAMES) {
    throw new RangeError(`expected at most ${MAX_NAMES} names in a call, not ${names.length}`);
  }
  const bytes = names.map(name => {
    if (typeof name !== "string" && !types.isUint8Array(name)) {
      throw new TypeError("expected a file's name as a string or a Uint8Array");
    }
    return typeof name === "string" ? Buffer.from(name) : name;
  });
  const packed = new Uint8Array(bytes.reduce((size, name) => size + name.length + 1, 0));
  let at = 0;
  for (const name of bytes) {
    packed.set(name, at);
    at += name.length + 1;
  }
  return packed;
}

/** `bits` as the native module gives them (platform.ts, matchFilters). */
export function readMatches(bits: Uint8Array, count: { readonly names: number; readonly filters: number }): FilterMatches {
  const stride = Math.floor(count.filters / 8) + 1;
  const isSet = (name: number, bit: number) => {
    if (!Number.isInteger(name) || name < 0 || name >= count.names) {
      throw new RangeError(`no name ${name}: the call had ${count.names}`);
    }
    return ((bits[name * stride + (bit >> 3)] ?? 0) & (1 << (bit & 7))) !== 0;
  };
  return {
    fits(name, filter) {
      if (!Number.isInteger(filter) || filter < 0 || filter >= count.filters) {
        throw new RangeError(`no filter ${filter}: the call had ${count.filters}`);
      }
      return isSet(name, filter + 1);
    },
    isUnknown(name) {
      return isSet(name, 0);
    },
  };
}
