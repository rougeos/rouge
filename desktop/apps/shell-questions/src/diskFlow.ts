// The rules of the dialog of a disk that cannot be ejected yet (T111, D88).
//
// - The disk service's file is the one way in: a new `busy` end of an eject that this person asked for,
//   from anywhere. What the file held when the desktop's program started is not said again. So no app
//   calls the desktop, and no app is told who holds anything (D173).
// - One dialog at a time, in the order the ejects ended.
// - While it stands the holders are looked at again every two seconds, never behind the lock. If those
//   seen have all let go by themselves, the disk is ejected, once: the person asked for it and has not
//   cancelled.
// - Quit and Eject asks the windows of the holding apps that have one to close (the compositor). Nothing
//   is stopped by force: an app with no window runs on and is named. While windows are left only a notice
//   stands, as a dialog would cover the question that an app asks. When they are gone and nothing holds
//   the disk, it is ejected. Where something still holds it (another, at once; one that was asked, five
//   seconds later), the dialog names it, and no eject is tried.
// - The compositor says that an order was not taken, or that a window stays (the person said no to its
//   app's question): the dialog comes back once nothing else is waited for.
// - A window that stayed, or a press of the person's that was not on an app's own dialog, means that a
//   window which goes may have gone by their hand: the disk is then not ejected at the end of the order,
//   and the dialog says where it stands. The compositor says of the press, as an app may ask inside its
//   window, where no answer can be seen.
// - An eject that did nothing (the service is away, or has too much to do) gives the dialog back.
// - Cancel takes the order back and sends no eject. After a press on Quit and Eject, the disk is ejected
//   without another press only while that order stands.
// - A press counts if it went down half a second or more after the dialog was drawn, and a held key
//   that comes again never does.
import type { DiskHolders } from "@rouge-kit/system/disk-holders";
import type { DisksState, EjectDiskResult } from "@rouge-kit/system/disks";
import { IN_SIGHT } from "@rouge-kit/components/in-sight";
import type { InputBegan } from "@rouge-kit/react/platform";
import { pressRefusal } from "./pressRefusal.ts";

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
  /** `openIds`: the holding apps that have a window, which can be asked to quit. */
  /** `hasLetGo`: all that held it was seen to, and a whole look finds nobody any more. */
  | { readonly kind: "asking" | "stillOpen"; readonly holders: DiskHolders; readonly openIds: readonly string[]; readonly hasLetGo: boolean }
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
  /** What the compositor says of the order: it was not taken, a window of that app stays, or the person
   *  pressed something of their own. */
  readonly watchQuit: (listener: (word: "refused" | "kept" | "pressed", appId: string | undefined) => void) => void;
  readonly after: (ms: number, then: () => void) => () => void;
  /** `Date.now`. */
  readonly now: () => number;
  readonly log: (text: string) => void;
}

//
// Constants.
//

/** How long the dialog is in sight before a press counts, in ms. */
export { IN_SIGHT };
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
  let wasEverHeld = false;
  let hasEjectedByItself = false;
  /** After a press on Quit and Eject nothing is ejected by itself but at the end of that order. */
  let hasPressedQuit = false;
  /** Whether a window of the order may go by the person's own hand, or one has stayed. */
  let isInPersonsHands = false;
  /** Whether an order ended with something still holding the disk. */
  let isStillOpen = false;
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
    wasHeld = wasEverHeld = hasEjectedByItself = hasPressedQuit = isStillOpen = isInPersonsHands = false;
    goneAt = undefined;
    show(undefined);
    take();
  };

  const take = () => {
    if (item || waiting.length === 0) return;
    item = waiting.shift();
    void look();
  };

  /** The holding apps that have a window. */
  const openOf = (holders: DiskHolders) =>
    [...new Set(holders.holders.flatMap(({ who }) => ("app" in who && (windows === undefined || (windows.get(who.app) ?? 0) > 0) ? [who.app] : [])))];

  const standing = (holders: DiskHolders) => {
    const isHeld = holders.holders.length > 0 || item!.heldBy.length > 0;
    wasEverHeld ||= isHeld;
    const hasLetGo = wasEverHeld && !isHeld && !holders.isNotWhole;
    show({ kind: isStillOpen ? "stillOpen" : "asking", holders, openIds: openOf(holders), hasLetGo });
    later(LOOK_AGAIN, () => void look());
  };

  /** The order to quit is over, and the dialog is back. */
  const back = () => {
    system.quitWindows([]);
    asked = [];
    stopTimer?.();
    turn++;
    void look();
  };

  const eject = async () => {
    const of = item;
    if (!of) return;
    const mine = ++turn;
    stopTimer?.();
    isEjecting = true;
    isStillOpen = false;
    show(undefined);
    let result: EjectDiskResult | undefined;
    try {
      result = await system.eject(of.attachment);
    } catch (error) {
      system.log(`[disk] an eject ended in an error: ${String(error)}`);
    }
    if (mine !== turn) return;
    isEjecting = false;
    // Nothing was done: the person can ask again, and nothing does it for them.
    if (result?.kind === "unavailable") {
      hasEjectedByItself = true;
      wasHeld = false;
      return void look();
    }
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
    if (wasHeld && !isHeld && !holders.isNotWhole && !hasEjectedByItself && !hasPressedQuit && stage) {
      hasEjectedByItself = true;
      return void eject();
    }
    wasHeld = isHeld;
    standing(holders);
  };

  /** While apps were asked to quit: until their windows are gone, then until they let go. */
  const follow = () => {
    if (!item || stage?.kind !== "waiting" || asked.length === 0) return;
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
    // Somebody that was not asked holds it: no eject is worth trying.
    const isAnother = of.heldBy.length > 0 || !!holders?.holders.some(({ who }) => !("app" in who && asked.includes(who.app)));
    const isStillHeld = !holders || holders.holders.length > 0;
    if (!isAnother && !isStillHeld) {
      system.quitWindows([]);
      asked = [];
      if (!isInPersonsHands) return void eject();
      wasHeld = false;
      return standing(holders!);
    }
    if (isAnother || system.now() - goneAt! >= LET_GO) {
      system.quitWindows([]);
      asked = [];
      isStillOpen = true;
      // A look that failed all along: nothing is known to have let go.
      wasHeld = holders !== undefined;
      return standing(holders ?? { holders: [], isNotWhole: true });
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

  system.watchQuit((word, appId) => {
    if (stage?.kind !== "waiting") return;
    if (word === "refused") return back();
    isInPersonsHands ||= word === "pressed" || (appId !== undefined && asked.includes(appId));
    if (appId === undefined || !asked.includes(appId)) return;
    asked = asked.filter((id) => id !== appId);
    if (asked.length === 0) return back();
    show({ kind: "waiting", appIds: stage.appIds.filter((id) => id !== appId) });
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
  const counts = (input: InputBegan | undefined) => {
    const why = pressRefusal({ isSeen: true, isDrawn: drawnAt !== undefined, isWaited: true, isSending: false }, input, (drawnAt ?? 0) + IN_SIGHT);
    if (why) {
      system.log(`[disk] a press was not taken: ${why}`);
    }
    return why === undefined;
  };

  return {
    view: () => view,
    subscribe: (listener) => (listeners.add(listener), () => listeners.delete(listener)),
    drawn: (of) => {
      if (of === drawing) drawnAt = system.now();
    },
    quitAndEject: (input) => {
      if (stage?.kind !== "asking" || !counts(input)) return;
      const open = openOf(stage.holders);
      if (open.length === 0) return;
      wasEverHeld = true;
      stopTimer?.();
      turn++;
      // The order first: it is good only with the press that was just made. Those that did not fit in
      // it are not waited for: they are named when the others have gone.
      asked = system.quitWindows(open);
      hasPressedQuit = true;
      isStillOpen = isInPersonsHands = false;
      goneAt = undefined;
      // Nothing went out: there is nothing to wait for.
      if (asked.length === 0) return back();
      show({ kind: "waiting", appIds: asked });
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
