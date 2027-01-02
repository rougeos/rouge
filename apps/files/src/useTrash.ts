// What is in the private Trash, and putting one item back: the Trash view's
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

export interface TrashController {
  readonly status: "loading" | "ready" | "unavailable" | "failed";
  readonly items: readonly DiscardedItem[];
  readonly isPending: boolean;
  readonly question: TrashQuestion | undefined;
  readonly problem: TrashProblem | undefined;
  readonly putBack: (item: DiscardedItem) => void;
  readonly confirm: () => void;
  readonly cancel: () => void;
  readonly retry: () => void;
}

interface Listing {
  readonly status: TrashController["status"];
  readonly items: readonly DiscardedItem[];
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
  isShown: boolean, selected: string | undefined, onRestored: (folder: string, name: string) => void, onLeftTrash: (item: TrashItem) => void,
): TrashController {
  const reader = useContext(FolderCacheContext)?.trashReader;
  const window = useContext(FilesWindowContext);
  const [listing, setListing] = useState(LOADING);
  const [isPending, setPending] = useState(false);
  const [question, setQuestion] = useState<TrashQuestion>();
  const [problem, setProblem] = useState<TrashProblem>();
  const shown = useRef(false);
  const restored = useRef(onRestored);
  const leftTrash = useRef(onLeftTrash);
  const readAgain = useRef<() => void>(undefined);
  const busy = useRef(false);
  const tried = useRef(new Set<string>());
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
    };
  }, [isShown, reader]);

  // The selection is a name. It stays only while that name holds the item that was selected (D517).
  const picked = useRef<{ key: string; identity: Uint8Array }>(undefined);
  useLayoutEffect(() => {
    if (!isShown || selected === undefined) {
      picked.current = undefined;
      return;
    }
    const identity = listing.items.find(item => item.id === selected)?.identity;
    if (!identity) return;
    const before = picked.current;
    if (before?.key === selected && !Buffer.from(before.identity).equals(identity)) {
      picked.current = undefined;
      if (window?.isOpen) window.update({ selected: [] });
    } else {
      picked.current = { key: selected, identity };
    }
  }, [isShown, selected, listing]);

  const restore = async (item: DiscardedItem, keptAs?: string) => {
    const { target } = item;
    // Reserved at once, so that a second press does nothing.
    if (busy.current || !shown.current || !reader || !target || !window?.isOpen) return;
    busy.current = true;
    setPending(true);
    setQuestion(undefined);
    setProblem(undefined);
    const isCurrent = () => shown.current && window.isOpen;
    try {
      const trash = await reader.openHomeTrash();
      if (!trash) {
        setProblem("noTrash");
        return;
      }
      let result: Result;
      try {
        if (!isCurrent()) return;
        result = await reader.putBack(trash, target, isCurrent, keptAs);
      } finally {
        await trash.directory.close().catch(() => {});
      }
      if (result.kind === "restored") {
        leftTrash.current(target);
        if (isCurrent()) restored.current(target.path, keptAs ?? target.name);
      } else if (result.kind === "exists") {
        // The listing only proposes a name. The move at confirmation checks it.
        await reader.preload(target.path);
        tried.current.add(keptAs ?? target.name);
        const taken = new Set(tried.current);
        for (const row of reader.get(target.path)?.entries ?? []) taken.add(row.name);
        const otherName = freeName(item, taken);
        if (isCurrent()) setQuestion({ item, otherName, otherLabel: keyLabel(otherName) });
      } else {
        setProblem(problemOf(result));
      }
    } catch (error) {
      // ESTALE is this window's own refusal before the move. Anything else
      // can have lost the reply to a move that happened. Never try again.
      if ((error as NodeJS.ErrnoException).code !== "ESTALE") {
        setProblem("unknown");
      } else if (isCurrent()) {
        setProblem("gone");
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
    putBack: item => {
      tried.current.clear();
      void restore(item);
    },
    confirm: () => {
      if (question) void restore(question.item, question.otherName);
      else setProblem(undefined);
    },
    cancel: () => {
      setQuestion(undefined);
      setProblem(undefined);
    },
    retry: () => {
      setListing(LOADING);
      readAgain.current?.();
    },
  };
});
