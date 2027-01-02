import { useContext, useLayoutEffect, useMemo, useRef, useState } from "react";
import { controller } from "@rouge-kit/react";
import { byteLabel, nameBytes } from "./byteNames.ts";
import type { FolderCache, FolderEntry, FolderSnapshot, TrashProof } from "./folderCache.ts";
import { folderIndex, searchMatch } from "./folderRows.ts";
import type { HomeTrash, TrashItem } from "./homeTrash.ts";
import { FilesWindowContext } from "./useWindowState.ts";
import type { WindowState } from "./windowState.ts";

type Result = Awaited<ReturnType<FolderCache["moveToTrash" | "putBack"]>>;
type Cause = Exclude<Result, { kind: "trashed" }> | Exclude<TrashProof, { kind: "identified" }>
  | { readonly kind: "trashed" | "staleListing" | "unknown" | "leftFolder" };
// How far a move or an Undo of several items got, and where it stopped.
export interface TrashBatch {
  readonly isRestore: boolean;
  readonly done: number;
  readonly total: number;
  readonly name: string;
  readonly isStillInTrash: boolean;
}
type Answer = Cause & { readonly batch?: TrashBatch };
export type TrashWriter = Pick<FolderCache,
  "get" | "prepareForOpen" | "openHomeTrash" | "identifyForTrash" | "moveToTrash" | "putBack">;

interface Operation {
  readonly owner: symbol;
  // The last move, in the order its items went to Trash.
  readonly undo: readonly TrashItem[];
  readonly isPending: boolean;
  readonly answer: Answer | undefined;
  // What was selected when those items went. Undo replaces only that, or what it selected itself.
  readonly chosen: ReadonlySet<string>;
  // The items Undo selected, and the state of the window it left with them selected.
  readonly returned?: { readonly names: ReadonlySet<string>; readonly state: WindowState };
}

export interface TrashSelectionController {
  readonly canMove: boolean;
  readonly canUndo: boolean;
  readonly isPending: boolean;
  readonly answer: Answer | undefined;
  /** What Undo has just selected, until the window shows anything else. */
  readonly returned: ReadonlySet<string> | undefined;
  readonly canMoveItems: (keys: readonly string[]) => boolean;
  readonly move: (keys?: readonly string[]) => Promise<void>;
  readonly undo: () => Promise<void>;
  readonly clearAnswer: () => void;
  /** An item that left Trash another way leaves this window's Undo. */
  readonly forget: (item: Pick<TrashItem, "key" | "item">) => void;
}

// Answers after which Undo can do no more for an item: it went back, it is no longer in
// Trash, another item has its name there, or its record cannot say where it belongs.
const SPENT: ReadonlySet<Cause["kind"]> = new Set(
  ["restoreChanged", "restoreUnverified", "missing", "otherItem", "noRecord"]);

// A later watch event from our own rename can retire the listing again.
const ATTEMPTS = 3;

function isStaleError(error: unknown) {
  return (error as NodeJS.ErrnoException | undefined)?.code === "ESTALE";
}

// The listing after one of our moves, if nothing else came, went or changed kind.
async function afterMove(cache: TrashWriter, path: string, rest: readonly FolderEntry[]) {
  await cache.prepareForOpen(path);
  const listing = cache.get(path);
  if (!listing || listing.error || listing.entries.length !== rest.length) {
    return;
  }
  const rows = folderIndex(listing);
  if (rest.every(row => rows.get(row.name)?.kind === row.kind && rows.get(row.name)?.label === row.label)) {
    return listing;
  }
}

// A move belongs to the selection or to the row under a context menu.
// Undo belongs to the browser, even after the listing has changed.
export const useTrashSelection = controller(function useTrashSelection(
  state: WindowState, snapshot: FolderSnapshot | undefined, byName: ReadonlyMap<string, FolderEntry>,
  cache: TrashWriter | undefined, isDisabled = false, search = "",
): TrashSelectionController {
  const window = useContext(FilesWindowContext);
  const { path, selected } = state;
  const owner = useMemo(() => Symbol(), [window, cache]);
  const visit = useMemo(() => ({ owner }), [owner, state, snapshot, byName, isDisabled]);
  const active = useRef<typeof visit>(undefined);
  useLayoutEffect(() => {
    active.current = visit;
    return () => { active.current = undefined; };
  }, [visit]);

  const [last, setLast] = useState<Operation>();
  const latest = useRef<Operation>(undefined);
  // A search typed while Undo runs still decides what can be selected.
  const filter = useRef(search);
  useLayoutEffect(() => { filter.current = search; }, [search]);
  const operation = last?.owner === owner ? last : undefined;
  const isPending = !!operation?.isPending;
  const canAct = !isDisabled && !isPending && !!cache && !!window?.isOpen;
  const canUndo = canAct && !!operation?.undo.length;
  const canMoveItems = (keys: readonly string[]) => canAct && !!keys.length && !!snapshot && !snapshot.error
    && new Set(keys).size === keys.length
    && keys.every(key => !!byName.get(key) && folderIndex(snapshot).get(key) === byName.get(key));

  const publish = (next: Omit<Operation, "owner">) => {
    latest.current = { ...next, owner };
    setLast(latest.current);
  };
  const run = async (keys?: readonly string[]) => {
    // Reserve synchronously. An earlier button cannot act on a later Undo.
    if (active.current !== visit || latest.current !== last || !cache || !window?.isOpen
      || !(keys ? canMoveItems(keys) : canUndo)) {
      return;
    }
    // Keep what the press chose. Our own moves change the selection and listing.
    const names = keys && [...keys];
    const labels = names?.map(name => byName.get(name)!.label ?? name);
    const isOpen = () => active.current?.owner === owner && window.isOpen;
    const isUnchanged = () => isOpen()
      && (!names || (active.current === visit && window.get() === state && cache.get(path) === snapshot));
    const previous = operation?.undo ?? [];
    const chosen = names ? new Set(state.selected) : operation!.chosen;
    let returned = names ? undefined : operation!.returned;
    let undo = previous;
    // Set while a rename may have happened without an answer.
    let inFlight: number | undefined;
    let answer: Answer = { kind: "staleListing" };
    let hasLeft = false;
    const unsubscribe = window.subscribe(() => {
      // A closed window has no state left to read.
      hasLeft ||= window.isOpen && window.get().path !== path;
    });
    const total = names?.length ?? previous.length;
    const stop = (cause: Cause, done: number, name: string, isStillInTrash = false) => {
      answer = total > 1
        ? { ...cause, batch: { isRestore: !names, done, total, name, isStillInTrash } }
        : cause;
    };
    const move = async () => {
      const trash = await cache.openHomeTrash();
      if (!trash) {
        answer = { kind: "noTrash" };
        return;
      }
      try {
        if (!isUnchanged()) {
          return;
        }
        const proofs = names!.length > 1 ? await cache.identifyForTrash(trash, path, snapshot!, names!) : [];
        const moved: TrashItem[] = [];
        let listing = snapshot!;
        for (const [index, name] of names!.entries()) {
          // A closed window stops here. What moved stays moved.
          if (!(index ? isOpen() : isUnchanged())) {
            return;
          }
          if (index && hasLeft) {
            stop({ kind: "leftFolder" }, index, labels![index]);
            return;
          }
          const proof = proofs[index];
          if (proof && proof.kind !== "identified") {
            stop(proof, index, labels![index]);
            return;
          }
          let result: Awaited<ReturnType<FolderCache["moveToTrash"]>> | undefined;
          if (!index) {
            inFlight = index;
            result = await cache.moveToTrash(trash, path, listing, name, isUnchanged, proof);
          } else {
            const rest = listing.entries.filter(row => row.name !== names![index - 1]);
            for (let attempt = 1; !result; attempt++) {
              const fresh = await afterMove(cache, path, rest).catch(() => undefined);
              if (!fresh || !isOpen() || hasLeft) {
                stop({ kind: hasLeft ? "leftFolder" : "staleListing" }, index, labels![index]);
                return;
              }
              listing = fresh;
              try {
                inFlight = index;
                result = await cache.moveToTrash(trash, path, listing, name,
                  () => isOpen() && !hasLeft && cache.get(path) === fresh, proof);
              } catch (error) {
                if (!isStaleError(error) || attempt === ATTEMPTS) {
                  throw error;
                }
                inFlight = undefined;
              }
            }
          }
          inFlight = undefined;
          if (result.kind !== "trashed") {
            // The item moved, but not to where Undo could vouch for it.
            if (result.kind === "trashChanged" || result.kind === "trashUnverified") {
              undo = [...moved];
            }
            stop(result, index, labels![index]);
            return;
          }
          moved.push(result.undo);
          undo = [...moved];
        }
        answer = { kind: "trashed" };
      } finally {
        await trash.directory.close().catch(() => {});
      }
    };
    // Selects what Undo put back, where its folder is still the one shown and nothing else has
    // been selected. An item counts only if the same one is still at that place (D517).
    const select = async (trash: HomeTrash, arrived: readonly TrashItem[]) => {
      if (!arrived.length) {
        return;
      }
      const folder = arrived[0].path;
      const pressed = new Set(state.selected);
      const ours = new Set([...chosen, ...returned?.names ?? []]);
      const isWanted = () => isOpen() && !hasLeft && window.get().path === folder
        && window.get().selected.every(name => pressed.has(name) && ours.has(name));
      const keys = arrived.map(item => item.name);
      for (let attempt = 1; isWanted(); attempt++) {
        try {
          await cache.prepareForOpen(folder);
          const listing = cache.get(folder);
          if (!listing || listing.error) {
            return;
          }
          const proofs = await cache.identifyForTrash(trash, folder, listing, keys);
          const rows = folderIndex(listing);
          const matches = searchMatch(filter.current);
          const confirmed = arrived.filter(({ name, item, parent }, index) => {
            const proof = proofs[index];
            const row = rows.get(name);
            return row && matches(row.label ?? name) && proof?.kind === "identified"
              && Buffer.from(proof.item).equals(item) && Buffer.from(proof.parent).equals(parent);
          });
          if (confirmed.length && isWanted()) {
            const selected = new Set([
              ...window.get().selected.filter(name => returned?.names.has(name)),
              ...confirmed.map(entry => entry.name),
            ]);
            window.update({ selected: [...selected] });
            returned = { names: selected, state: window.get()! };
          }
          return;
        } catch (error) {
          if (!isStaleError(error) || attempt === ATTEMPTS) {
            // The items are back. Only the highlight is given up.
            return;
          }
        }
      }
    };
    const restore = async () => {
      const trash = await cache.openHomeTrash();
      if (!trash) {
        answer = { kind: "noTrash" };
        return;
      }
      const arrived: TrashItem[] = [];
      try {
        // Last moved, first back. The first that cannot go back stops the rest.
        // Undo lets go of one that is gone for good, so that the next reaches the others.
        let isRecordLeft = false;
        for (let index = previous.length - 1; index >= 0; index--) {
          if (!isOpen()) {
            return;
          }
          inFlight = index;
          const result = await cache.putBack(trash, previous[index], isOpen);
          inFlight = undefined;
          if (result.kind !== "restored") {
            const isSpent = SPENT.has(result.kind);
            undo = previous.slice(0, isSpent ? index : index + 1);
            stop(result, total - 1 - index, shownName(previous[index]), !isSpent);
            return;
          }
          arrived.push(previous[index]);
          undo = previous.slice(0, index);
          isRecordLeft ||= result.isRecordLeft;
        }
        answer = { kind: "restored", isRecordLeft };
      } finally {
        await select(trash, arrived);
        await trash.directory.close().catch(() => {});
      }
    };

    publish({ undo, isPending: true, answer: undefined, chosen, returned });
    try {
      if (!isUnchanged()) {
        return;
      }
      await (names ? move() : restore());
    } catch (error) {
      const done = names ? (undo === previous ? 0 : undo.length) : previous.length - undo.length;
      const index = inFlight ?? (names ? done : previous.length - 1 - done);
      const name = names ? labels![index] : shownName(previous[index]);
      if (isStaleError(error)) {
        stop({ kind: "staleListing" }, done, name, !names);
      } else {
        // A lost reply can follow a successful rename. Undo keeps only what
        // is known to be in Trash, never an earlier move in its place.
        if (inFlight !== undefined) {
          undo = names ? (undo === previous ? [] : undo) : previous.slice(0, inFlight);
        }
        // Among several, say "couldn't confirm" only when a rename was in doubt.
        stop(inFlight === undefined && total > 1 ? { kind: "failed", code: "EIO" } : { kind: "unknown" }, done, name);
      }
    } finally {
      unsubscribe();
      if (isOpen()) {
        publish({ undo, isPending: false, answer, chosen, returned });
      }
    }
  };
  return {
    canMove: canMoveItems(selected), canUndo, isPending, answer: operation?.answer, canMoveItems,
    returned: operation?.returned?.state === state ? operation.returned.names : undefined,
    move: (keys = selected) => run(keys),
    undo: () => run(),
    forget: ({ key, item }) => {
      const current = latest.current;
      if (current?.owner !== owner) {
        return;
      }
      // A later item can be given the same name in Trash.
      const undo = current.undo.filter(entry => entry.key !== key || !Buffer.from(entry.item).equals(item));
      if (undo.length !== current.undo.length) {
        publish({ ...current, undo });
      }
    },
    clearAnswer: () => {
      if (operation?.answer && latest.current === operation && active.current?.owner === owner) {
        publish({ ...operation, isPending: false, answer: undefined });
      }
    },
  };
});

function shownName({ name }: TrashItem) {
  return name.startsWith("\0") ? byteLabel(nameBytes(name)) : name;
}
