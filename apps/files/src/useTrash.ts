// What is in the private Trash, and putting items back: the Trash view's
// controller (kit/docs/app-structure.md). Deleting for good is useTrashRemoval.ts.
import { watch, type FSWatcher } from "node:fs";
import { lstat } from "node:fs/promises";
import { join } from "node:path";
import { setTimeout } from "node:timers/promises";
import { useContext, useEffect, useLayoutEffect, useRef, useState } from "react";
import { controller, log } from "@rouge-kit/react";
import { byteLabel, nameBytes, nameKey } from "./byteNames.ts";
import type { FolderCache, FolderEntry } from "./folderCache.ts";
import { entryBytes, type HomeTrash, type TrashEntry, type TrashItem } from "./homeTrash.ts";
import { FolderCacheContext } from "./useFolder.ts";
import { FilesWindowContext } from "./useWindowState.ts";
import { TRASH_PATH } from "./windowState.ts";

export type TrashReader = Pick<FolderCache,
  "get" | "preload" | "openHomeTrash" | "listTrash" | "putBack"
  | "confirmTrash" | "removeTrashed" | "isRemovingFromTrash" | "subscribeRemoval">;

export interface DiscardedItem extends FolderEntry {
  /** The name in Trash, which tells two items of one name apart. */
  readonly id: string;
  /** A folder relative to Files. The empty string is Files, undefined is unknown. */
  readonly folder: string | undefined;
  readonly trashedAt: number | undefined;
  readonly size?: number;
  readonly isPartial?: true;
  /** Which item this row is, where the system can say. */
  readonly identity: Uint8Array | undefined;
  readonly target: TrashItem | undefined;
}

export interface TrashQuestion {
  readonly item: DiscardedItem;
  readonly otherName: string;
  readonly otherLabel: string;
}

export type TrashProblem =
  | "noTrash" | "gone" | "otherFolder" | "unverified" | "restoredUnverified" | "unknown"
  | "denied" | "noSpace" | "tooLong" | "failed";

/** What came of putting several back, where not all that were asked for went. */
export interface TrashReport {
  readonly done: number;
  readonly total: number;
  /** What was not put back, in the order asked. No problem: it was never tried. */
  readonly left: readonly { readonly name: string; readonly problem?: TrashProblem }[];
  readonly hasLeftView: boolean;
}

export interface TrashController {
  readonly status: "loading" | "ready" | "unavailable" | "failed";
  readonly items: readonly DiscardedItem[];
  readonly isPending: boolean;
  readonly question: TrashQuestion | undefined;
  readonly problem: TrashProblem | TrashReport | undefined;
  /** Each to the folder it came from. One that cannot go back does not keep the others. */
  readonly putBack: (items: readonly DiscardedItem[]) => void;
  readonly confirm: () => void;
  readonly cancel: () => void;
  readonly retry: () => void;
}

interface Listing {
  readonly status: TrashController["status"];
  readonly items: readonly DiscardedItem[];
}

/** One press of Put Back, until it has said what came of it. */
interface Run {
  readonly total: number;
  readonly restored: { readonly item: DiscardedItem; readonly folder: string; readonly name: string }[];
  readonly left: { readonly item: DiscardedItem; readonly problem?: TrashProblem }[];
  readonly waiting: DiscardedItem[];
  /** Those whose name is taken: asked about one at a time, once the others have gone. */
  readonly taken: DiscardedItem[];
}

const LOADING: Listing = { status: "loading", items: [] };
// A folder that never settles is reported rather than read for ever.
const CHANGED_READS = 5;
// Another window moving many items changes Trash every few milliseconds. The
// next read waits, so that reading does not take the time from the moving.
const READ_PAUSE = 250;

export function keyLabel(key: string) {
  return key.startsWith("\0") ? byteLabel(nameBytes(key)) : key;
}

async function discardedItem(trash: HomeTrash, entry: TrashEntry): Promise<DiscardedItem> {
  const { key, kind, identity, target, deletedAt, isPartial } = entry;
  const name = target?.name ?? key;
  const label = keyLabel(name);
  // The size is only shown. A change meanwhile brings another read.
  const size = kind !== "file" ? undefined
    : await lstat(Buffer.concat([Buffer.from(join(trash.volume, "trash/files/")), entryBytes(key)]))
      .then(info => info.size, () => undefined);
  return {
    id: key, name, kind, identity, target, size, isPartial, folder: target?.path,
    label: label === name ? undefined : label,
    // The record has local time and no zone.
    trashedAt: deletedAt ? new Date(deletedAt).getTime() : undefined,
  };
}

// The first free name of the form "Report 2.pdf", in the original bytes.
function freeName(item: DiscardedItem, taken: ReadonlySet<string>) {
  const bytes = entryBytes(item.name);
  const dot = bytes.lastIndexOf(".");
  const end = item.kind === "file" && dot > 0 && dot < bytes.length - 1 ? dot : bytes.length;
  for (let number = 2;; number++) {
    const next = nameKey(Buffer.concat([bytes.subarray(0, end), Buffer.from(` ${number}`), bytes.subarray(end)]));
    if (!taken.has(next)) return next;
  }
}

type Result = Awaited<ReturnType<TrashReader["putBack"]>>;

function problemOf(result: Exclude<Result, { kind: "restored" | "exists" }>): TrashProblem {
  switch (result.kind) {
    case "noTrash": return "noTrash";
    case "missing": case "otherItem": return "gone";
    case "otherParent": return "otherFolder";
    case "noRecord": return "unverified";
    case "restoreChanged": case "restoreUnverified": return "restoredUnverified";
    case "invalidName": return "tooLong";
    case "failed":
      if (result.code === "ENOSPC" || result.code === "EDQUOT") return "noSpace";
      if (result.code === "EACCES" || result.code === "EPERM" || result.code === "EROFS") return "denied";
      return "failed";
    case "otherVolume": case "intoItself": case "unsupported": return "failed";
  }
}

export const useTrash = controller(function useTrash(
  isShown: boolean, selected: readonly string[], onRestored: (folder: string, names: string[]) => void,
  onLeftTrash: (item: TrashItem) => void,
): TrashController {
  const reader = useContext(FolderCacheContext)?.trashReader;
  const window = useContext(FilesWindowContext);
  const [listing, setListing] = useState(LOADING);
  const [isPending, setPending] = useState(false);
  const [question, setQuestion] = useState<TrashQuestion>();
  const [problem, setProblem] = useState<TrashProblem | TrashReport>();
  const shown = useRef(false);
  const restored = useRef(onRestored);
  const leftTrash = useRef(onLeftTrash);
  const readAgain = useRef<() => void>(undefined);
  const busy = useRef(false);
  const tried = useRef(new Set<string>());
  const run = useRef<Run>(undefined);
  useLayoutEffect(() => {
    restored.current = onRestored;
    leftTrash.current = onLeftTrash;
  });
  useLayoutEffect(() => {
    shown.current = isShown;
    return () => { shown.current = false; };
  }, [isShown]);

  useEffect(() => {
    if (!isShown || !reader) return;
    const stop = new AbortController();
    let watchers: FSWatcher[] = [];
    let watched = "";
    let isReading = false;
    let isDirty = false;
    const unwatch = () => {
      for (const watcher of watchers) watcher.close();
      watchers = [];
      watched = "";
    };
    // Watched before each read, so that a change during it is read too. The
    // watches stay while the folders are the same ones.
    const follow = async (volume: string) => {
      const paths = ["", "trash", "trash/files", "trash/info"].map(path => join(volume, path));
      const found = await Promise.all(paths.map(path => lstat(path).then(info => `${info.dev}:${info.ino}`, () => "")));
      stop.signal.throwIfAborted();
      const next = found.join();
      if (next === watched) return;
      unwatch();
      for (const path of paths) {
        try {
          const watcher = watch(path, { persistent: false }, () => { void read(); });
          watcher.on("error", () => {
            watcher.close();
            watched = "";
          });
          watchers.push(watcher);
        } catch {
          log("[Files] Unable to watch Trash");
        }
      }
      watched = next;
    };
    const load = async (): Promise<Listing> => {
      const trash = await reader.openHomeTrash();
      if (!trash) {
        unwatch();
        return { status: "unavailable", items: [] };
      }
      try {
        await follow(trash.volume);
        const entries = await reader.listTrash(trash, stop.signal);
        if (!entries) return { status: "unavailable", items: [] };
        const items = await Promise.all(entries.map(entry => discardedItem(trash, entry)));
        // Newest first. Items with no time follow, by name.
        items.sort((a, b) => (b.trashedAt ?? 0) - (a.trashedAt ?? 0) || a.id.localeCompare(b.id));
        return { status: "ready", items };
      } finally {
        await trash.directory.close().catch(() => {});
      }
    };
    // One read at a time. Changes that arrive meanwhile make one more, after a pause. While
    // items are being removed, a list that is shown waits for the end rather than read for each.
    let isLoaded = false;
    const isHeld = () => isLoaded && reader.isRemovingFromTrash();
    const read = async () => {
      isDirty = true;
      if (isReading) return;
      isReading = true;
      let changed = 0;
      while (isDirty && !stop.signal.aborted && !isHeld()) {
        isDirty = false;
        try {
          const next = await load();
          changed = 0;
          if (!stop.signal.aborted) {
            isLoaded = next.status === "ready";
            setListing(next);
          }
        } catch (error) {
          if (stop.signal.aborted) break;
          // A change reported during the read explains it: keep what is shown.
          const isStale = (error as NodeJS.ErrnoException).code === "ESTALE";
          if (isStale && !isDirty && ++changed < CHANGED_READS) {
            isDirty = true;
          } else if (!isStale || !isDirty) {
            setListing({ status: "failed", items: [] });
          }
        }
        await setTimeout(READ_PAUSE, undefined, { signal: stop.signal }).catch(() => {});
      }
      isReading = false;
      if (stop.signal.aborted) unwatch();
    };
    readAgain.current = () => { void read(); };
    const release = reader.subscribeRemoval(() => {
      if (!reader.isRemovingFromTrash()) void read();
    });
    void read();
    return () => {
      release();
      stop.abort();
      unwatch();
      readAgain.current = undefined;
      setListing(LOADING);
      setQuestion(undefined);
      // A run that is moving ends by itself. One that waits on a question is dropped with it.
      if (!busy.current) run.current = undefined;
    };
  }, [isShown, reader]);

  // The selection is names. Each stays only while it holds the item that was selected (D517).
  const picked = useRef(new Map<string, Uint8Array>());
  useLayoutEffect(() => {
    const before = picked.current;
    picked.current = new Map();
    if (!isShown || !selected.length) return;
    const listed = new Map(listing.items.map(item => [item.id, item.identity]));
    const replaced = new Set<string>();
    for (const key of selected) {
      const identity = listed.get(key);
      const had = before.get(key);
      if (identity && had && !Buffer.from(had).equals(identity)) {
        replaced.add(key);
      } else {
        const known = identity ?? had;
        if (known) picked.current.set(key, known);
      }
    }
    if (replaced.size && window?.isOpen) window.update({ selected: selected.filter(key => !replaced.has(key)) });
  }, [isShown, selected, listing]);

  const isCurrent = () => shown.current && !!window?.isOpen;

  // One item's move. `isLast`: nothing more can be tried. Nothing to say means the window left first.
  const restore = async (item: DiscardedItem, target: TrashItem, keptAs?: string): Promise<
    { kind: "restored" | "exists" | "leftView" } | { kind: "left"; problem: TrashProblem; isLast: boolean }
  > => {
    const left = (problem: TrashProblem, isLast = false) => ({ kind: "left", problem, isLast }) as const;
    try {
      const trash = await reader!.openHomeTrash();
      if (!trash) return left("noTrash", true);
      let result: Result;
      try {
        if (!isCurrent()) return { kind: "leftView" };
        result = await reader!.putBack(trash, target, isCurrent, keptAs);
      } finally {
        await trash.directory.close().catch(() => {});
      }
      if (result.kind === "restored") {
        leftTrash.current(target);
        return { kind: "restored" };
      }
      if (result.kind !== "exists") return left(problemOf(result), result.kind === "noTrash");
      // The listing only proposes a name. The move at confirmation checks it, so one that cannot
      // be read does not make this a move in doubt: this one was refused.
      await reader!.preload(target.path).catch(() => {});
      tried.current.add(keptAs ?? item.name);
      return { kind: "exists" };
    } catch (error) {
      // ESTALE is this window's own refusal before the move. Anything else
      // can have lost the reply to a move that happened. Never try again.
      if ((error as NodeJS.ErrnoException).code !== "ESTALE") return left("unknown", true);
      return isCurrent() ? left("gone") : { kind: "leftView" };
    }
  };

  // The question about the first of the taken names.
  const ask = (item: DiscardedItem) => {
    const taken = new Set(tried.current);
    for (const row of reader!.get(item.folder!)?.entries ?? []) taken.add(row.name);
    const otherName = freeName(item, taken);
    setQuestion({ item, otherName, otherLabel: keyLabel(otherName) });
  };

  const finish = (current: Run, hasLeftView: boolean) => {
    run.current = undefined;
    const { total, restored: arrived, left } = current;
    if (isCurrent() && arrived.length === total && arrived.every(entry => entry.folder === arrived[0].folder)) {
      // All to one place: show them there.
      restored.current(arrived[0].folder, arrived.map(entry => entry.name));
    } else {
      // The selection keeps only what is still in Trash.
      const went = new Set([
        ...arrived.map(entry => entry.item.id),
        ...left.filter(entry => entry.problem === "gone").map(entry => entry.item.id),
      ]);
      const state = window?.isOpen ? window.get() : undefined;
      if (state?.path === TRASH_PATH && state.selected.some(key => went.has(key))) {
        window!.update({ selected: state.selected.filter(key => !went.has(key)) });
      }
    }
    // Where all went back there is nothing to say, also if the window left during the last move.
    const isHalfDone = hasLeftView && arrived.length > 0 && arrived.length < total;
    if (total === 1) {
      if (left[0]?.problem) setProblem(left[0].problem);
    } else if (isHalfDone || left.some(entry => entry.problem)) {
      setProblem({
        done: arrived.length, total, hasLeftView: isHalfDone,
        left: left.map(({ item, problem }) => ({ name: item.label ?? item.name, problem })),
      });
    }
  };

  // Moves what waits, then stops at a taken name's question. `keptAs` answers the one asked.
  const advance = async (current: Run, keptAs?: string) => {
    // Reserved at once, so that a second press does nothing.
    if (busy.current || !shown.current || !reader || !window?.isOpen) return;
    busy.current = true;
    setPending(true);
    setQuestion(undefined);
    setProblem(undefined);
    let hasLeftView = false;
    let isEnded = false;
    const take = async (item: DiscardedItem, otherName?: string) => {
      const target = item.target!;
      const result = await restore(item, target, otherName);
      if (result.kind === "restored") {
        current.restored.push({ item, folder: target.path, name: otherName ?? target.name });
      } else if (result.kind === "left") {
        current.left.push({ item, problem: result.problem });
        isEnded = result.isLast;
      } else if (result.kind === "leftView") {
        hasLeftView = isEnded = true;
        current.left.push({ item });
      }
      return result.kind;
    };
    try {
      if (keptAs !== undefined) {
        const item = current.taken[0];
        if (await take(item, keptAs) === "exists") {
          if (isCurrent()) ask(item);
          return;
        }
        current.taken.shift();
        tried.current.clear();
      }
      while (!isEnded && current.waiting.length) {
        const item = current.waiting.shift()!;
        if (await take(item) === "exists") current.taken.push(item);
        // The names tried belong to one item.
        tried.current.clear();
      }
      if (!isEnded && current.taken.length && isCurrent()) {
        ask(current.taken[0]);
        return;
      }
      if (!isCurrent()) hasLeftView = true;
      current.left.push(...[...current.waiting, ...current.taken].map(item => ({ item })));
      finish(current, hasLeftView);
    } catch {
      // A run always ends, or Put Back would take no other press. What still waits stays, and is said.
      log("[Files] Unable to put back from Trash");
      if (run.current === current) {
        current.left.push(...[...current.waiting, ...current.taken].map(item => ({ item, problem: "failed" as const })));
        finish(current, false);
      }
    } finally {
      busy.current = false;
      setPending(false);
      readAgain.current?.();
    }
  };

  return {
    status: reader ? listing.status : "unavailable",
    items: listing.items,
    isPending,
    question,
    problem,
    putBack: items => {
      if (busy.current || run.current || !items.length || items.some(item => !item.target)) return;
      if (!shown.current || !reader || !window?.isOpen) return;
      tried.current.clear();
      run.current = { total: items.length, restored: [], left: [], waiting: [...items], taken: [] };
      void advance(run.current);
    },
    confirm: () => {
      if (question && run.current) void advance(run.current, question.otherName);
      else setProblem(undefined);
    },
    // Cancel at a question leaves in Trash what it and the ones after it would have asked about.
    cancel: () => {
      const current = run.current;
      setQuestion(undefined);
      setProblem(undefined);
      if (question && current && !busy.current) finish(current, false);
    },
    retry: () => {
      setListing(LOADING);
      readAgain.current?.();
    },
  };
});
