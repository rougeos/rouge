// The rules of the dialog of a disk that cannot be ejected yet (T111, D88).
//
// - The disk service's file is the one way in: a new `busy` end of an eject that this person asked for,
//   from anywhere. What the file held when the desktop's program started is not said again. So no app
//   calls the desktop, and no app is told who holds anything (D173).
// - One dialog at a time, in the order the ejects ended.
// - While it stands the holders are looked at again every two seconds, never behind the lock. If those
//   seen have all let go by themselves, the disk is ejected, once: the person asked for it and has not
//   cancelled.
// - Quit and Eject asks the apps' windows to close (the compositor) and ends an app with no window (as
//   the menu bar's Quit). While windows are left only a notice stands, as a dialog would cover the
//   question that an app asks. When they are gone and nothing of those apps holds the disk, it is
//   ejected. An app that still holds it five seconds later is said to be still open.
// - Cancel takes the order back and sends no eject. Nothing is tried again by itself after it.
// - A press counts if it went down half a second or more after the dialog was drawn, and a held key
//   that comes again never does.
import type { DiskHolders } from "@rouge-kit/system/disk-holders";
import type { DisksState, EjectDiskResult } from "@rouge-kit/system/disks";
import type { InputBegan } from "@rouge-kit/react/platform";

//
// Types.
//

export interface DiskItem {
  readonly attachment: string;
  /** Its disk, as the file last had it. */
  readonly disk: DisksState["ejected"][number];
  /** Sign-in names of the other people who hold it. */
  readonly heldBy: readonly string[];
}

export type DiskStage =
  | { readonly kind: "asking" | "stillOpen"; readonly holders: DiskHolders }
  /** `appIds`: those that still have a window. */
  | { readonly kind: "waiting"; readonly appIds: readonly string[] };

export interface DiskFlowView {
  readonly item: DiskItem;
  readonly stage: DiskStage;
  /** Another with each dialog whose half second has to start: `drawn` is told this number. */
  readonly drawing: number;
}

export interface DiskFlow {
  readonly view: () => DiskFlowView | undefined;
  readonly subscribe: (listener: () => void) => () => void;
  readonly drawn: (drawing: number) => void;
  readonly quitAndEject: (input: InputBegan | undefined) => void;
  readonly tryAgain: (input: InputBegan | undefined) => void;
  readonly cancel: () => void;
}

export interface DiskSurroundings {
  readonly watchDisks: (listener: (state: DisksState | undefined) => void) => void;
  /** How many windows each app has; `undefined` while the compositor does not say. */
  readonly watchWindows: (listener: (windows: ReadonlyMap<string, number> | undefined) => void) => void;
  readonly watchLocked: (listener: (isLocked: boolean) => void) => void;
  readonly look: (attachment: string) => Promise<DiskHolders>;
  readonly eject: (attachment: string) => Promise<EjectDiskResult>;
  /** The compositor asks their windows to close, with the person's press; none takes the order back.
   *  Returns the apps of the order, which may be fewer. */
  readonly quitWindows: (appIds: readonly string[]) => readonly string[];
  /** Ends an app that has no window. */
  readonly stop: (appId: string) => void;
  readonly after: (ms: number, then: () => void) => () => void;
  /** `Date.now`. */
  readonly now: () => number;
  readonly log: (text: string) => void;
}

//
// Constants.
//

/** How long the dialog is in sight before a press counts, in ms. */
export const IN_SIGHT = 500;
/** How often the holders are looked at while the dialog stands, in ms. */
export const LOOK_AGAIN = 2000;
/** How long an app may still hold the disk after its windows have gone, in ms. */
export const LET_GO = 5000;

//
// The flow.
//

export function diskFlow(system: DiskSurroundings): DiskFlow {
  const listeners = new Set<() => void>();
  /** The highest eject that was seen; none until the file is read. */
  let seen: number | undefined;
  let waiting: DiskItem[] = [];
  /** The one in hand, and what there is to show of it. `stage` is undefined while it is looked at or
   *  ejected. */
  let item: DiskItem | undefined;
  let stage: DiskStage | undefined;
  /** Whether a call of our own to eject is under way: its reply says how it ended. */
  let isEjecting = false;
  let view: DiskFlowView | undefined;
  let isLocked = false;
  let windows: ReadonlyMap<string, number> | undefined;
  /** The apps that were asked to quit. */
  let asked: readonly string[] = [];
  /** Whether something was seen to hold it at the last look, and the one eject by itself was done. */
  let wasHeld = false;
  let hasEjectedByItself = false;
  let goneAt: number | undefined;
  let drawing = 0;
  let drawnAt: number | undefined;
  /** Another with each item and each answer: what comes back from an earlier one is not used. */
  let turn = 0;
  let stopTimer: (() => void) | undefined;

  const show = (next: DiskStage | undefined) => {
    // A dialog that comes, or says something else, has its half second again.
    if (next && next.kind !== "waiting" && (view?.item !== item || JSON.stringify(stage) !== JSON.stringify(next))) {
      drawing++;
      drawnAt = undefined;
    }
    stage = next;
    view = item && stage ? { item, stage, drawing } : undefined;
    listeners.forEach((listener) => listener());
  };

  const later = (ms: number, then: () => void) => {
    stopTimer?.();
    stopTimer = system.after(ms, then);
  };

  /** Puts the one in hand away, takes the order to quit back, and takes the next. */
  const close = () => {
    stopTimer?.();
    turn++;
    if (stage?.kind === "waiting") system.quitWindows([]);
    item = undefined;
    isEjecting = false;
    asked = [];
    wasHeld = hasEjectedByItself = false;
    goneAt = undefined;
    show(undefined);
    take();
  };

  const take = () => {
    if (item || waiting.length === 0) return;
    item = waiting.shift();
    void look();
  };

  const eject = async () => {
    const of = item;
    if (!of) return;
    const mine = ++turn;
    stopTimer?.();
    isEjecting = true;
    show(undefined);
    let result: EjectDiskResult | undefined;
    try {
      result = await system.eject(of.attachment);
    } catch (error) {
      system.log(`[disk] an eject ended in an error: ${String(error)}`);
    }
    if (mine !== turn) return;
    isEjecting = false;
    if (result?.kind !== "busy") return close();
    item = { ...of, heldBy: result.heldBy.map((name) => name.text) };
    void look();
  };

  const look = async () => {
    const of = item;
    if (!of) return;
    // Behind the lock nothing is looked at; it is taken up again as the screen opens.
    if (isLocked) return;
    const mine = ++turn;
    let holders: DiskHolders;
    try {
      holders = await system.look(of.attachment);
    } catch (error) {
      system.log(`[disk] who holds a disk cannot be told: ${String(error)}`);
      // What could not be looked at is not all seen: nothing is ejected by itself for it.
      holders = { holders: [], isNotWhole: true };
    }
    if (mine !== turn) return;
    const isHeld = holders.holders.length > 0 || item!.heldBy.length > 0;
    // Those seen have let go by themselves.
    if (wasHeld && !isHeld && !holders.isNotWhole && !hasEjectedByItself && stage) {
      hasEjectedByItself = true;
      return void eject();
    }
    wasHeld = isHeld;
    show({ kind: asked.length > 0 ? "stillOpen" : "asking", holders });
    later(LOOK_AGAIN, () => void look());
  };

  /** While apps were asked to quit: until their windows are gone, then until they let go. */
  const follow = () => {
    if (!item || stage?.kind !== "waiting") return;
    const left = asked.filter((id) => (windows?.get(id) ?? 0) > 0);
    if (left.length > 0 || windows === undefined) {
      stopTimer?.();
      goneAt = undefined;
      if (windows !== undefined && left.length !== stage.appIds.length) show({ kind: "waiting", appIds: left });
      return;
    }
    goneAt ??= system.now();
    void settle();
  };

  const settle = async () => {
    const of = item;
    if (!of || stage?.kind !== "waiting") return;
    const mine = ++turn;
    let holders: DiskHolders | undefined;
    try {
      holders = await system.look(of.attachment);
    } catch {
      holders = undefined;
    }
    if (mine !== turn) return;
    const isStillHeld = !holders || holders.holders.some(({ who }) => "app" in who && asked.includes(who.app));
    if (!isStillHeld) {
      system.quitWindows([]);
      return void eject();
    }
    if (system.now() - goneAt! >= LET_GO) {
      system.quitWindows([]);
      // A look that failed all along: nothing is known to have let go.
      wasHeld = holders !== undefined;
      show({ kind: "stillOpen", holders: holders ?? { holders: [], isNotWhole: true } });
      return later(LOOK_AGAIN, () => void look());
    }
    later(LOOK_AGAIN / 2, () => void settle());
  };

  system.watchDisks((state) => {
    if (!state) return;
    const highest = Math.max(0, ...state.ejected.map((disk) => disk.eject));
    const before = seen;
    seen = Math.max(before ?? 0, highest);
    const isThere = (attachment: string) => state.disks.some((disk) => disk.attachment === attachment);
    waiting = waiting.filter(({ attachment }) => isThere(attachment));
    if (item && !isThere(item.attachment)) close();
    if (before === undefined) return;
    for (const disk of state.ejected.filter((disk) => disk.eject > before).sort((a, b) => a.eject - b.eject)) {
      const { attachment } = disk;
      // Somebody else's eject is theirs to hear of.
      const isOurs = disk.askedBy === "person" && disk.askedByOther === undefined;
      const next = { attachment, disk, heldBy: disk.heldBy.map((name) => name.text) };
      if (item?.attachment === attachment) {
        // Our own call's end is read from its reply (`eject`).
        if (isEjecting) continue;
        if (disk.end !== "busy") {
          close();
        } else if (isOurs) {
          item = next;
          if (stage?.kind !== "waiting") void look();
        }
      } else {
        waiting = waiting.filter((other) => other.attachment !== attachment);
        if (disk.end === "busy" && isOurs && isThere(attachment)) waiting.push(next);
      }
    }
    take();
  });

  system.watchWindows((next) => {
    windows = next;
    follow();
  });

  system.watchLocked((next) => {
    const was = isLocked;
    isLocked = next;
    if (next) {
      // The compositor takes an order to quit back at the lock, so the wait is over.
      if (stage?.kind === "waiting") close();
      else stopTimer?.();
    } else if (was && item) {
      void look();
    }
  });

  /** The press is the person's answer to what they can see. */
  const counts = (input: InputBegan | undefined) => drawnAt !== undefined && input !== undefined && !input.isRepeat && input.at - drawnAt >= IN_SIGHT;

  return {
    view: () => view,
    subscribe: (listener) => (listeners.add(listener), () => listeners.delete(listener)),
    drawn: (of) => {
      if (of === drawing) drawnAt = system.now();
    },
    quitAndEject: (input) => {
      if (stage?.kind !== "asking" || !counts(input)) return;
      asked = [...new Set(stage.holders.holders.flatMap(({ who }) => ("app" in who ? [who.app] : [])))];
      if (asked.length === 0) return;
      stopTimer?.();
      turn++;
      const open = asked.filter((id) => windows === undefined || (windows.get(id) ?? 0) > 0);
      // The order first: it is good only with the press that was just made.
      const sent = open.length > 0 ? system.quitWindows(open) : [];
      const closed = asked.filter((id) => !open.includes(id));
      closed.forEach(system.stop);
      // Those that did not fit in the order are not waited for: they are named when the eject says busy.
      asked = [...sent, ...closed];
      goneAt = undefined;
      show({ kind: "waiting", appIds: sent });
      follow();
    },
    tryAgain: (input) => {
      if (!stage || stage.kind === "waiting" || !counts(input)) return;
      asked = [];
      void eject();
    },
    cancel: close,
  };
}
