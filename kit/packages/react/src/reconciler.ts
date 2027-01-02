// A React renderer whose host tree is the core's retained tree (crates/core). Each React commit
// becomes one batch of ops (docs/protocol.md). The host config is the only React-specific part.
import Reconciler from "react-reconciler";
import { ConcurrentRoot, DefaultEventPriority, DiscreteEventPriority, ContinuousEventPriority, NoEventPriority } from "react-reconciler/constants.js";
import { cloneElement, createContext, createElement, isValidElement, type ReactNode, type RefObject } from "react";
// intl depends on nothing of ours (only on react): keep it so, or this import makes a cycle.
import { onLanguageChange, t, textEngineTag } from "@rouge-kit/intl";
import { commandLogoChanged, inWorker, loadHost, log, shellLock, useSyncConsole, type NativeHost } from "./platform.ts";
import type { AccessibleAction, FocusPlace, Glyph, ScrollPlace, TextCaret, ZoomOrWidth, ZoomTarget } from "./elements.ts";
import { answerRead, askReadClipboard, hearClipboard } from "./clipboard.ts";
import { answerCopy, askCopy, askCopyFiles, type FilesCopy } from "./copyText.ts";
import { answerCutText, askCutText } from "./cutText.ts";
import { answerHeldWindows, knowWindow } from "./forgottenWindows.ts";
import { answerQuitCopies } from "./quitCopies.ts";
import { answerLaunchEnvironment, dropWaitingShows, holdLaunches, readLaunch, releaseLaunches, runLaunch, sentPaths, waitingShows, type SentLaunch } from "./launch.ts";
import { runClosing, type ClosingReason } from "./closing.ts";
import { endRun, noteWindows } from "./runs.ts";
import { currentInput, handling, type Input } from "./mayConfirm.ts";
import { goesOnAfterErrors } from "./errors.ts";
import { quitByKey, runQuitRequest, settingsByKey } from "./unfinishedWork.ts";
import { sayUnknownStyleKeys } from "./styleKeys.ts";
import { accentChanged, PictureAccent } from "./accent.ts";
import { PictureScale, setDisplayScale } from "./displayScale.ts";
import { setMotionReduced } from "./motionReduced.ts";
import { setFocusedField, type FieldEdit } from "./focusedField.ts";
import { hearPassword, leavePasswordField, setPasswordField, wirePassword, type Password, type PasswordField } from "./password.ts";
import { forgetRecoveryKeys, type RecoveryKey } from "./recoveryKey.ts";
import { elementOf, surfaceOf, type Surface, hasShellSurfaces } from "./surfaces.ts";
import { cancelRelease, releaseSoon } from "./release.ts";
import type { TNodeWire } from "./template.ts";
import { uncaughtView } from "./uncaught.ts";
import type { ContentHeightSize, WindowSize } from "./window.tsx";

type Props = Record<string, any>;
type Op = unknown[];

const KINDS: Record<string, string> = { view: "view", text: "text", input: "input", scroll: "scroll", vlist: "vlist", surface: "surface", terminal: "terminal", scene: "scene", icon: "icon", tlist: "tlist", shell_surface: "shell_surface", window: "window", image: "image" };

export class HostNode {
  parent: HostNode | null = null;
  wire: Props = {};
  /** Last text and edit number the native field reported. */
  nativeValue: string | undefined;
  seq = 0;
  /** Lets go of the recovery key that it shows (recoveryKey.ts). */
  releaseKey?: () => void;
  /** React has said that it is gone (`detachDeletedInstance`). */
  isGone = false;
  /** The password it asks for, the first it was given, and what that one's handle has it do (password.ts). */
  passwordField: PasswordField | undefined;
  /** The children it was made with, until it is sent (`send`). */
  firstChildren: Instance[] = [];
  isSent = false;
  constructor(public id: number, public type: string, public props: Props) {}
}
class HostText {
  isSent = false;
  constructor(public id: number, public text: string) {}
}
type Instance = HostNode | HostText;

// ------------------------------------------------------------------ the thread's window
// One window and one tree per JavaScript thread, however many times this module is loaded. Dev
// mode's module runner loads it again on a program reload (an update that no module accepts runs
// the app's entry again, and every module with it: packages/cli/node/dev-worker.mjs), while the
// load before it still holds the window's root and the host still holds that tree's nodes. So
// what must outlive one load lives on the thread, not in the module (T278):
// - the numbers that name nodes, shared styles and glyphs, images' bytes and batches: a number the
//   host holds is never given again. Two loads that each counted from 1 gave the second's new
//   nodes the numbers of the first's, the host replaced those nodes and then deleted them with
//   the first's tree, and the window went blank for good;
// - the window's root and the load that mounted it: a later load's `render` has that load take
//   its tree down (one batch of removals) before it mounts its own, as a page reload starts from
//   an empty page;
// - the event callback, the waiters on a commit and its presentation, and the counters.
interface Mounted {
  reconciler: unknown;
  root: unknown;
  element: ReactNode;
  /** Takes the tree down at once, its removals sent to the host. */
  unmount(): void;
  /** Mounts `element` again from nothing (the safety net below). */
  remount(why: string): void;
  /** Whether the window is blank or shows the error, after an error that no boundary caught, and
   *  whether the app has been mounted again since the last hot reload (below, "an error nothing
   *  caught"). */
  down: "no" | "blank" | "error";
  hasRetried: boolean;
  /** Called by dev mode's hot reload before it applies new code (packages/cli/node/dev-worker.mjs);
   *  what it returns, after. */
  reloading(): () => void;
}
interface ThreadWindow {
  nextId: number;
  seq: number;
  shared: Record<string, number>;
  nextBytes: number;
  notifyNext: boolean;
  presentedWaiters: Map<number, (ms: number) => void>;
  commitListeners: Set<(seq: number) => void>;
  stats: typeof statsInit;
  /** The window closed: this thread is ending because it should. */
  windowClosed: boolean;
  /** The `<Window>` elements mounted, in that order, and whether a window of the app is open: one of
   *  theirs, or the one the process started with. */
  windows: Set<WindowClaim>;
  windowShown: boolean;
  /** The person closed the window the process started with before any `<Window>` had it: the
   *  next one mounted is that window, closed (T569). */
  closedUnclaimed: boolean;
  /** Why that one was closed, for the `<Window>` that is told. */
  closedReason: CloseReason;
  /** The launches after such a close wait (endCloseHold): for the next commit, or for the
   *  `<Window>` that tells it (`teller`) and the commit after. */
  closeHold: "none" | "commit" | "told";
  teller?: WindowClaim;
  /** Whether a commit has been made: a close after one waits for none. */
  hasCommitted: boolean;
  /** Whether a `<Window>` has been mounted: until then the window is the start's (syncWindow). */
  hasClaimed: boolean;
  /** Called once, after the next commit. */
  afterCommit: (() => void)[];
  connected: boolean;
  /** The app's first frame has been on screen. */
  hasDrawn: boolean;
  dispatch?: (json: string) => void;
  mounted?: Mounted;
  /** What is told when a menu the system shows is gone, by its number (openSystemMenu). */
  systemMenus: Map<number, (value: string | undefined) => void>;
  nextSystemMenu: number;
}
const statsInit = { commitPhaseMs: 0, lastCommitPhaseMs: 0, lastCommitAt: 0, commits: 0, ops: 0, bytes: 0, bridgeMs: 0, lastOps: 0, lastBytes: 0, lastBridgeMs: 0, events: 0, handlerMs: 0, lastHandlerMs: 0, merged: 0, hostFaults: 0, nodes: 0, releases: 0, releasesCancelled: 0, lastReleaseMs: 0, maxReleaseMs: 0, releaseArmedAt: 0, lastReleaseAt: 0 };
const thread: ThreadWindow = ((globalThis as any).__kitWindow ??= {});
// Filled field by field: a later version of this module may find the object an earlier one made.
for (const [k, v] of Object.entries({
  nextId: 1, seq: 0, shared: {}, nextBytes: 1, notifyNext: false, presentedWaiters: new Map(), commitListeners: new Set(),
  stats: {}, windowClosed: false, connected: false, windows: new Set(), windowShown: process.env.KIT_WINDOWLESS !== "1",
  closedUnclaimed: false, closedReason: "closed", closeHold: "none", hasCommitted: false, hasClaimed: false, afterCommit: [], hasDrawn: false,
  systemMenus: new Map(), nextSystemMenu: 1,
} satisfies Omit<ThreadWindow, "stats"> & { stats: object })) if (!(k in thread)) (thread as any)[k] = v;
for (const [k, v] of Object.entries(statsInit)) if (!(k in thread.stats)) (thread.stats as any)[k] = v;

// ------------------------------------------------------------------ batching and stats

let host: NativeHost;
let ops: Op[] = [];
let commitStart = 0;
const nodes = new Map<number, HostNode>();
/** The elements that have been told of the focus and not yet of its loss. */
const focused = new Set<HostNode>();
/** `onOfferEnd` of each drag that has begun and not ended, by its number. */
const offerEnds = new Map<number, ((isDropped: boolean, drag: number) => void) | undefined>();

export const stats = thread.stats;
const presentedWaiters = thread.presentedWaiters;
const commitListeners = thread.commitListeners;

/**
 * Ask for a `presented` callback for the next commit: for measurements, and for a control that
 * times what it does from what is on screen (the animated number's queue). Several callers may ask
 * for the same commit; each is answered.
 */
export function notifyOnNextCommit(): Promise<{ seq: number; ms: number }> {
  thread.notifyNext = true;
  return new Promise((resolve) => {
    const off = (s: number) => {
      commitListeners.delete(off);
      const before = presentedWaiters.get(s);
      presentedWaiters.set(s, (ms) => {
        before?.(ms);
        resolve({ seq: s, ms });
      });
    };
    commitListeners.add(off);
  });
}

/** A call of `presentedIn` that waits: for one window, once what its turn changed is committed (`sent`). */
interface ShownAsk {
  readonly answer: (isShown: boolean) => void;
  sent?: { readonly claim: WindowClaim; readonly number: number };
}
const shownAsks = new Set<ShownAsk>();

/**
 * Whether the window with this `id` has shown what the app has made of it: the first frame of that window,
 * and of no other, that is on the screen with it. Unlike `notifyOnNextCommit`, which any window that the
 * commit changed may answer.
 *
 * Call it in the turn that makes the change, before or after it, or in an effect of what is to be seen.
 * With nothing left to change it is answered by a frame of the window as it is.
 *
 * `isShown` is false when no window has that `id` once the change is made, when the window goes before it
 * has shown it (a later one with the same `id` is another window), and once `signal` is aborted. A window
 * that is covered or minimized shows nothing until it is seen again: give a `signal` where that may be long.
 */
export function presentedIn(windowId: string, { signal }: { readonly signal?: AbortSignal } = {}): Promise<{ readonly isShown: boolean }> {
  const { mounted } = thread;
  if (signal?.aborted || mounted?.down !== "no") return Promise.resolve({ isShown: false });
  return new Promise((resolve) => {
    const ask: ShownAsk = {
      answer: (isShown) => {
        signal?.removeEventListener("abort", giveUp);
        shownAsks.delete(ask);
        resolve({ isShown });
      },
    };
    const giveUp = () => ask.answer(false);
    signal?.addEventListener("abort", giveUp, { once: true });
    shownAsks.add(ask);
    // The same element again: nothing is drawn anew, and React commits it with what else this turn
    // changed. So it is then known which window has the `id`, and the question goes in that batch.
    reconciler.updateContainer(mounted.element, mounted.root, null, () => {
      if (!shownAsks.has(ask)) return;
      const claim = windowCalled(windowId);
      const root = claim?.element.current?.id;
      if (!claim || root === undefined) return giveUp();
      ask.sent = { claim, number: ++lastAsk };
      ops.push(["pi", root, lastAsk]);
      // A commit that changes nothing sends nothing by itself.
      scheduleFlush();
    });
  });
}

const handedAnswers = new Map<number, (isHanded: boolean) => void>();

/** A no of the renderer's is asked again after this pause, for this long from the first ask: less than
 *  the second the compositor waits for the locked screen (docs/shell-surfaces.md). */
const HANDED_AGAIN_MS = 30;
const HANDED_WITHIN_MS = 400;

/**
 * Whether every `<ShellSurface>` that is shown has given the display server its picture with what this
 * turn changed. Unlike `presentedIn` and `notifyOnNextCommit` it says nothing of the screen: the display
 * server may show the picture later, or not at all. For a program that tells it on another line that a
 * picture is there to be shown.
 *
 * Call it in the turn that makes the change, before or after it, or in an effect of what is to be drawn.
 * With nothing left to change it is answered as soon as that is known.
 *
 * The renderer can say no of a surface that is there and draws, for one while it still waits for the
 * display server's word to draw again. So a no is asked again here, with a pause, until the answer is
 * yes or 400 ms have gone by since the first ask. `isHanded` is false when it is still no then: a
 * surface that cannot be drawn, or one that went. An app with no surface, or one that is taken down,
 * is told no at once.
 */
export function surfacesHanded(): Promise<{ readonly isHanded: boolean }> {
  const { mounted } = thread;
  if (mounted?.down !== "no") return Promise.resolve({ isHanded: false });
  return new Promise((resolve) => {
    // As in `presentedIn`: the question goes in the batch of what this turn changed.
    reconciler.updateContainer(mounted.element, mounted.root, null, () => {
      const since = performance.now();
      const isTakenDown = () => thread.mounted !== mounted || mounted.down !== "no" || !hasShellSurfaces();
      const ask = () => {
        handedAnswers.set(++lastAsk, (isHanded) => {
          if (isHanded || isTakenDown() || performance.now() - since + HANDED_AGAIN_MS > HANDED_WITHIN_MS) return resolve({ isHanded });
          setTimeout(() => (isTakenDown() ? resolve({ isHanded: false }) : ask()), HANDED_AGAIN_MS);
        });
        ops.push(["hd", lastAsk]);
        scheduleFlush();
      };
      ask();
    });
  });
}

// ------------------------------------------------------------------ motion
// Every commit is sent as animated (docs/protocol.md, "Motion"): what then moves is decided per
// element by its classes (`transition`, `spring-*`, `enter-*`, `exit-*`), as CSS does. Three
// kinds of commit land at once instead: the first one (the app appearing), the commits of a hot
// reload (a remounted tree must not replay its entrances), and the rows a virtual list renders
// while it scrolls (they must not fly in).
// Commits of both kinds can go out in one batch: the batch says how its first one lands, and an
// `an` op where that changes.

let committed = false;
let instantDepth = 0;

/**
 * Runs `fn` and commits what it changed at once, without motion: a hot reload, a reset.
 * React commits before `instantly` returns; the batch goes out at the end of the task (flush).
 * What was changed before it is not of `fn`, and moves as it would have.
 */
export function instantly<T>(fn: () => T): T {
  if (instantDepth === 0) commitWaiting();
  instantDepth++;
  try {
    return reconciler.flushSyncFromReconciler(fn);
  } finally {
    instantDepth--;
  }
}

/**
 * Runs `fn` for a picture that is to stand as it is then. What `fn` changed is there at once, as with
 * `instantly`, and what earlier changes set moving is at its end too: what was on its way out is gone. In
 * everything the program draws, also when `fn` changes nothing.
 *
 * Which of the two: `instantly` for a change that is seen and should not move; `atRest` only for one of the
 * desktop's own surfaces as it is covered or put to rest. The display server asks that one for no more frames,
 * so what is half way then stays half way, and is the first thing that is seen again.
 */
export function atRest<T>(fn: () => T): T {
  const result = instantly(fn);
  if (thread.mounted?.down === "no") {
    ops.push(["rs"]);
    scheduleFlush();
  }
  return result;
}

// The lanes that React renders together with those of a synchronous update (getHighestPriorityLanes):
// the synchronous, the continuous and the default one.
const RENDERED_WITH_SYNC = 2 | 8 | 32;

/** Commits the changes that wait for React, on their own: rendered with those of `instantly` they would
 *  be one commit with it, and land at once too. A default update is rendered in a task of its own, or
 *  with a synchronous one, which rendering the same element again is. */
function commitWaiting() {
  const app = thread.mounted;
  if (!app || app.reconciler !== reconciler || !((app.root as { pendingLanes: number }).pendingLanes & RENDERED_WITH_SYNC)) return;
  reconciler.updateContainerSync(app.element, app.root, null, null);
  reconciler.flushSyncWork();
}

// Rows a frame is waiting for (the `rows` event, docs/lists.md): the next batch says it answers
// them, even with no ops, so the waiting frame learns at once that nothing more is coming.
let answering: number | undefined;
// Diagnostics (KIT_TRACE=1): each batch carries `trace`, what led to it as wall-clock
// milliseconds: the range and rows events it answers (list measurements, docs/lists.md), the press
// or key that caused it (`event`), when the commit began and when it was flushed; the backend keeps
// them with what it measures itself. A batch caused by a press or key also asks to be told when it
// reaches the screen, and then logs one line with its stages on this thread
// (`{"event":"trace", ...}`, read by tests/bench/switch.py).
const tracing = !!process.env.KIT_TRACE;
// The same stages for every press or key, given to a recorder (the canvas's switch recorder,
// apps/canvas/src/recorder.ts) without the log lines; set with `recordInputs`.
export interface InputTiming {
  t: string; at: number; seq: number; handlerMs: number; renderMs: number; commitMs: number; encodeMs: number; applyMs: number;
  ops: number; bytes: number; presentedMs: number; totalMs: number;
}
let inputRecorder: ((t: InputTiming) => void) | null = null;
export function recordInputs(fn: ((t: InputTiming) => void) | null) {
  inputRecorder = fn;
}
const timingInputs = () => tracing || inputRecorder !== null;
type Trace = { ranges: number[][]; rows: number[][]; event?: { t: string; at: number; handlerEnd: number }; commitStart?: number };
let trace: Trace | undefined;
const wall = () => performance.timeOrigin + performance.now();
const nextTurn = (f: () => void) => void (globalThis.setImmediate ?? ((f: () => void) => setTimeout(f, 0)))(f);
// The backend's clock, for a drag's input stages, which the backend compares with its own times.
const clock = () => host?.now?.() ?? wall();
const tracer = () => (trace ??= { ranges: [], rows: [] });

// One update in one pass (D76, docs/threads.md): the commits React makes in one task go out as one
// batch, at the end of the task. A layout effect that sets state (measure, then update) makes
// React commit a second time before the task ends; sent as it came, the first commit could be
// drawn without the second. Each commit in it keeps its own mark (above, "motion").
/** Whether the first commit of the batch being collected moves; undefined: it has none yet. */
let pendingAnimate: boolean | undefined;
/** The same of the last commit in it. */
let lastAnimate = false;
// The latest drag input handled since the last batch: the next batch names it (`input`), with
// when it arrived here, when its handler returned and when the batch was sent, so the backend
// can measure the delay from the input to the frame that shows it (docs/protocol.md, "Drag
// delay").
let answeredInput: { n: number; received: number; handled: number; committing?: number } | undefined;
let flushQueued = false;
// The app's commands, published to the core (`cm`, docs/commands.md): read when the batch is
// sent, so the last change of a task is what goes, once, with that task's commits.
/** By the window they are of, and as sent by its element; those of an app without a `<Window>` by none. */
const commandsSource = new Map<Surface | undefined, () => unknown>();
const commandsSent = new Map<number | undefined, string>();
// `native.focusFirst` calls waiting for the batch, and the promises waiting for their answers.
let focusAsks: { target: HostNode | RefObject<HostNode | null>; answer: (found: boolean) => void }[] = [];
let lastAsk = 0;
const focusAnswers = new Map<number, (found: boolean) => void>();
const focusPlaceAnswers = new Map<number, (place: FocusPlace | undefined) => void>();
/** A commit begins: its changes follow those that the batch has already. */
function commitBegins() {
  const animate = committed && instantDepth === 0;
  if (pendingAnimate === undefined || ops.length === 0) pendingAnimate = animate;
  else if (animate !== lastAnimate) ops.push(["an", animate]);
  lastAnimate = animate;
}
function scheduleFlush() {
  if (flushQueued) return;
  flushQueued = true;
  queueMicrotask(() => {
    flushQueued = false;
    flush();
  });
}

/** The state set in the same turn is committed first, so what it added is found and travels in
 *  the same batch, whichever of the two the handler did first. */
function sendFocusAsks() {
  reconciler.flushSyncWork();
  for (const { target, answer } of focusAsks.splice(0)) {
    const node = target instanceof HostNode ? target : target.current;
    if (!node) { answer(false); continue; }
    focusAnswers.set(++lastAsk, answer);
    ops.push(["ff", node.id, lastAsk]);
  }
}

function sendCommands() {
  for (const id of [...commandsSent.keys()]) if (id !== undefined && !surfaceOf(id)) commandsSent.delete(id);
  for (const [surface, read] of commandsSource) {
    const id = surface && elementOf(surface);
    // Its window has gone meanwhile.
    if (surface && id === undefined) continue;
    const text = JSON.stringify(read());
    if (text === commandsSent.get(id)) continue;
    commandsSent.set(id, text);
    ops.push(id === undefined ? ["cm", JSON.parse(text)] : ["cm", JSON.parse(text), id]);
  }
  commandsSource.clear();
}

function flush(force = false) {
  // The `<Window>` that is to be told of an early close was never open: it goes first (claimWindow).
  if (thread.teller && thread.closedUnclaimed) return;
  if (focusAsks.length) sendFocusAsks();
  for (const { sent, answer } of [...shownAsks]) if (sent && !isThere(sent.claim)) answer(false);
  syncHandles();
  syncSizes();
  if (commandsSource.size) sendCommands();
  if (ops.length === 0 && !(force && answering !== undefined) && !answeredInput) {
    // Nothing to send: whether these commits were to land at once or move is moot, and must not
    // be kept for the next batch (an `instantly` commit that changed nothing made the next motion
    // jump, T291).
    pendingAnimate = undefined;
    dropBytes();
    syncWindow();
    armRelease();
    return;
  }
  const seq = ++thread.seq;
  const t0 = performance.now();
  const animate = pendingAnimate ?? (committed && instantDepth === 0);
  pendingAnimate = undefined;
  committed = true;
  const traced = trace;
  if (traced?.event) thread.notifyNext = true;
  const msg: Record<string, unknown> = { seq, notify: thread.notifyNext, animate, ops };
  if (answering !== undefined) msg.answers = answering;
  if (traced && tracing) msg.trace = { ...traced, flushed: performance.timeOrigin + t0 };
  if (answeredInput) msg.input = { committing: 0, ...answeredInput, sent: clock() };
  answeredInput = undefined;
  answering = undefined;
  trace = undefined;
  const batch = JSON.stringify(msg);
  const tEncoded = performance.now();
  thread.notifyNext = false;
  host.apply(batch);
  dropBytes();
  const dt = performance.now() - t0;
  if (traced?.event) {
    const e = traced.event, start = traced.commitStart ?? performance.timeOrigin + t0, s = seq;
    const line = {
      event: "trace", seq: s, t: e.t, at: e.at, handlerMs: e.handlerEnd - e.at, renderMs: start - e.handlerEnd,
      commitMs: performance.timeOrigin + performance.now() - start, encodeMs: tEncoded - t0, applyMs: performance.now() - tEncoded,
      ops: ops.length, bytes: batch.length,
    };
    presentedWaiters.set(s, (ms) => {
      // With KIT_TRACE_NATIVE, the backend's own share as of the presented frame: applying the
      // batch to the tree, the last view build, and how many elements it built (T190).
      const st = process.env.KIT_TRACE_NATIVE ? native.stats() : undefined;
      const full = { ...line, presentedMs: ms, totalMs: ms - e.at, ...(st ? { viewMs: st.lastViewUs / 1000, nativeApplyMs: st.lastApplyUs / 1000, built: st.lastBuilt } : {}) };
      if (tracing) log(JSON.stringify(full));
      inputRecorder?.(full);
    });
  } else if (tracing) {
    log(JSON.stringify({ event: "trace-batch", seq, at: performance.timeOrigin + t0, encodeMs: tEncoded - t0, applyMs: performance.now() - tEncoded, ops: ops.length, bytes: batch.length }));
  }
  stats.commits++;
  stats.ops += ops.length;
  stats.bytes += batch.length;
  stats.bridgeMs += dt;
  stats.lastOps = ops.length;
  stats.lastBytes = batch.length;
  stats.lastBridgeMs = dt;
  if (process.env.KIT_DEBUG) log(`[commit ${seq}] ${ops.length} ops, ${batch.length} bytes`);
  ops = [];
  syncWindow();
  armRelease();
  for (const cb of [...commitListeners]) cb(seq);
}

// ------------------------------------------------------------------ the windows
// Each `<Window>` (window.tsx) that is open is a `window` element at the top of the tree, and its
// window opens and closes with that: the backend does both from the batch that adds or removes it, and
// reads what the app says of the window from its props. So a new window's first frame draws its content.
// The one thing asked apart is the close of the window that a visible start opened, when the app shows
// none (syncWindow). An app that does not run without a window (kit.runsWithoutWindow;
// docs/app-structure.md) ends with its last one, and is not told of that close.

/** Why a window closed: `closed`, the person closed this window; `quit`, the app was asked to quit, or
 *  the session is ending. The words are `onClosing`'s. */
export type CloseReason = Exclude<ClosingReason, "ended">;

/** A mounted `<Window>`: open while the app shows it (`isShown`) and the person has not closed it
 *  (`isClosed`). */
export interface WindowClaim {
  /** The app's name for it: two open ones never have the same. */
  id: string | undefined;
  /** Its element, while it is open: the events about its window name that. */
  readonly element: { readonly current: HostNode | null };
  isOpen: boolean;
  isShown: boolean;
  isClosed: boolean;
  /** `onClose` has been called for the close under way. */
  isTold: boolean;
  /** The window is gone: the content is taken down. */
  readonly gone: () => void;
  /** The person closed it, or quit the app: the app's `onClose`. */
  readonly told: (reason: CloseReason) => void;
  /** The person has resized it: the app's `onResizeEnd`. */
  readonly resized: (size: WindowSize) => void;
}
const keepsProcess = process.env.KIT_RUNS_WITHOUT_WINDOW === "1";

/** A start's own `--size` (packages/cli/node/launch.mjs) wins over what the app gives, for a window
 *  opened with no other there. */
const isSizeAsked = process.env.KIT_SIZE_ASKED === "1";
const askedSizes = new WeakSet<HostNode>();

const saidBad = new Set<string>();
/** A size that a `<Window>` gives in its prop `prop`, when it is one; what is not is said once, and
 *  counts as none. */
function goodSize<T extends WindowSize>(prop: string, size: T | undefined, instead: string): T | undefined {
  if (!size || [size.width, size.height].every((side) => Number.isFinite(side) && side > 0)) return size;
  if (!saidBad.has(prop)) log(`[react] <Window ${prop}>: ${size.width} by ${size.height} is not a size in points; ${instead}`);
  saidBad.add(prop);
  return undefined;
}

/** What the app says of a window, as its element has it on the wire: only what differs from a window
 *  of which nothing is said. */
function wireWindow(w: Props): Props {
  const first = goodSize("initialSize", w.initialSize, "it is not used");
  const content = goodSize("initialContentSize", w.initialContentSize, "the window opens at the size in the package file");
  const min = goodSize("minSize", w.minSize, "it is not used");
  const byContent = (w.size as ContentHeightSize | undefined)?.height === "content" ? (w.size as ContentHeightSize).width : undefined;
  // Its width is checked like any other; the height stands in for one.
  const width = byContent === undefined ? undefined : goodSize("size", { width: byContent, height: 1 }, "it is not used")?.width;
  const size = byContent === undefined ? goodSize("size", w.size as WindowSize | undefined, "it is not used") : undefined;
  if (w.id != null) knowWindow(w.id);
  return {
    ...(w.id != null && { id: w.id }),
    ...(w.title != null && { title: String(w.title) }),
    ...(w.isLoading && { loading: true }),
    ...(w.isClosable === false && { closable: false }),
    ...(w.isMinimizable === false && { minimizable: false }),
    ...(first && { first_size: [first.width, first.height] }),
    ...(size && { size: [size.width, size.height] }),
    ...(width !== undefined && { size_content: width }),
    ...((size || width !== undefined) && w.shouldAnimateResize && { should_animate_resize: true }),
    ...(content && { content_size: { width: content.width, height: content.height, ...(content.isProportional && { is_proportional: true }) } }),
    // In development, one that comes after the window is shown is said by the backend, which knows.
    ...((content || width !== undefined) && process.env.NODE_ENV !== "production" && { tells_late_size: true }),
    ...(min && { min_size: [min.width, min.height] }),
    // Without a parent it holds nothing.
    ...(w.parent && { parent: w.parent.handle, ...(w.isModal && { modal: true }) }),
    ...(w.isRestorable === false && { restorable: false }),
    ...(w.isHiddenFromCaptures && { hidden_from_captures: true }),
  };
}

/** The start's own size goes over the app's for `node`, a window's element, and over the one that the
 *  desktop has of it. */
function withAskedSize(node: HostNode, wire: Props): Props {
  if (!askedSizes.has(node) || !wire.window) return wire;
  const { first_size: _first, size: _size, size_content: _byContent, should_animate_resize: _motion, content_size: _content, tells_late_size: _tells, ...rest } = wire.window;
  return { ...wire, window: { ...rest, restorable: false } };
}

let saidFragmentRef = false;
/** The window closed since the last collection at rest (release.ts): one is asked once its tree
 *  is released. */
let releaseDue = false;
/** The elements at the top of the tree that are in no `<Window>`: the first one draws them. */
const loose = new Set<number>();
let saidLoose = false;
const addLoose = (child: Instance) => {
  if (!(child instanceof HostNode && (child.type === "window" || child.type === "shell_surface"))) loose.add(child.id);
};

/** With KIT_TRACE_WINDOW, a line on the app's log for each step of the window's state here
 *  (docs/environment.md); the backend writes its own. */
const traceWindow = process.env.KIT_TRACE_WINDOW
  ? (what: string, fields: object = {}) => log(JSON.stringify({ event: "trace-window", side: "app", what, at: wall(), ...fields }))
  : () => {};

/**
 * The rule of an early close (T569). The person closed the window the process started with
 * before any `<Window>` had it: the launches after that close wait until the app has been told.
 * The telling is done by the first `<Window>` that stays mounted (its onClose, then the commit
 * that follows). The wait ends when that commit is made, or at once when the commit after the
 * close has no `<Window>`, or when the one that was to be told is removed before it was.
 *
 * Kept on the thread's object with the rest of the window's state, so that two copies of this
 * module (a dev reload) agree on it.
 */
function endCloseHold(told: boolean) {
  thread.closeHold = "none";
  thread.teller = undefined;
  // Not told: a launch that shows the app asks for a window again, so the next `<Window>` is
  // not given the close; with none, the next one is.
  if (!told && waitingShows() > 0) thread.closedUnclaimed = false;
  traceWindow("released", { told });
  releaseLaunches();
}

/** Whether another `<Window>` open now has this `id`, or none as this one: said, as it is not drawn. */
function isSecond(id: string | undefined, self?: WindowClaim): boolean {
  if (![...thread.windows].some((c) => c !== self && c.isOpen && c.id === id)) return false;
  log(`[react] a <Window> is not drawn: another ${id === undefined ? "without an id" : `with the id ${JSON.stringify(id)}`} is open (docs/app-structure.md, "Several windows")`);
  return true;
}

/**
 * A `<Window>` is mounted: its claim, or undefined when it is not drawn (isSecond). After an early
 * close (above), the first one mounted is that window, and is told it was closed, after its mount, as at any close:
 * until then no batch goes, so that it opens nothing. The close stays the thread's until a claim has
 * really told it: one removed before it did leaves it to the next.
 *
 * `wasClosed`: this `<Window>` was told of its close, and React runs its effects again (strict
 * mode's second mount). It stays closed: its new claim asks for no window and tells nothing (T731).
 */
export function claimWindow(of: Pick<WindowClaim, "id" | "element" | "isShown" | "gone" | "told" | "resized">, wasClosed = false): WindowClaim | undefined {
  if (of.isShown && !wasClosed && isSecond(of.id)) return undefined;
  const isToTell = thread.closedUnclaimed && thread.teller === undefined && !wasClosed;
  const isClosed = isToTell || wasClosed;
  thread.hasClaimed = true;
  const claim: WindowClaim = { ...of, isOpen: of.isShown && !isClosed, isClosed, isTold: isClosed };
  thread.windows.add(claim);
  // A claim that opens nothing (closed, or not shown) holds no collection due.
  if (claim.isOpen) holdRelease();
  traceWindow("claim", { windowShown: thread.windowShown, closedBefore: isClosed, isShown: of.isShown, id: of.id });
  if (isToTell) {
    holdLaunches();
    thread.closeHold = "told";
    thread.teller = claim;
    queueMicrotask(() => tellEarlyClose(claim));
  }
  scheduleFlush();
  return claim;
}

/** What `claim` was mounted into was closed before: it goes, and the app is told, in one commit. The
 *  batch held for it (flush) goes after that. */
function tellEarlyClose(claim: WindowClaim) {
  if (thread.teller !== claim) return scheduleFlush();
  thread.closedUnclaimed = false;
  thread.afterCommit.push(() => endCloseHold(true));
  const prev = currentPriority;
  currentPriority = DiscreteEventPriority;
  try {
    claim.gone();
    claim.told(thread.closedReason);
  } finally {
    currentPriority = prev;
  }
  reconciler.flushSyncWork();
  scheduleFlush();
}

/** A `<Window>`'s `isShown` changed: its window opens or closes with its element, unless the person has
 *  closed it (the app removes that `<Window>` and renders a new one). */
export function showWindow(claim: WindowClaim, isShown: boolean) {
  claim.isShown = isShown;
  const isOpen = isShown && !claim.isClosed;
  if (isOpen && isSecond(claim.id, claim)) return claim.gone();
  claim.isOpen = isOpen;
  scheduleFlush();
}

/** The window whose element an event names. One that names none is about the window that had no
 *  element yet when it was sent: the first `<Window>` has it by now, if any has. */
function claimOf(root: number | undefined): WindowClaim | undefined {
  return [...thread.windows].find((c) => c.isOpen && (root === undefined || c.element.current?.id === root));
}

const isThere = (claim: WindowClaim) => claim.isOpen && thread.windows.has(claim);
const windowCalled = (id: string) => [...thread.windows].find((c) => c.isOpen && c.id === id);

/** What the app answers the launch `ask` with (launch.ts) is sent as the window that comes forward for it:
 *  the one it names, or else the last one it has opened since that belongs to no other window (`parent`).
 *  It is looked for once what the handlers changed is drawn: React's own task is due before the second
 *  turn from here.
 *
 *  The one it names is the window that has the `id` as it answers. Once that one has gone, none comes
 *  forward: another that has taken the `id` since is another window (T1715). */
function launchAnswerer(ask: number) {
  const before = new Set(thread.windows);
  return (said: string | false | undefined) => {
    const meant = typeof said === "string" ? windowCalled(said) : undefined;
    nextTurn(() => nextTurn(() => {
      const isOpenedForIt = (c: WindowClaim) => isThere(c) && !before.has(c) && !c.element.current?.props.window.parent;
      const named = said === undefined ? [...thread.windows].filter(isOpenedForIt).at(-1) : said === false ? undefined : meant ?? windowCalled(said);
      const window = named ? { root: named.element.current?.id } : typeof said === "string" ? { window: said } : {};
      const isRefused = said === false || (meant !== undefined && !isThere(meant));
      host.request(JSON.stringify({ op: "launched", ask, ...(isRefused ? { refused: true } : window) }));
    }));
  };
}

/** Brings the open window with this `id` to the front, with the keyboard; one that is minimized is shown
 *  again. False when none has that `id`: the app then renders it, which opens it in front.
 *
 *  Call it for what the person just did. When they are at another app by then, the window asks for
 *  attention instead. Called for several windows one after the other, the last is the one in front. */
export function bringForward(id: string): boolean {
  const claim = [...thread.windows].find((c) => c.isOpen && c.id === id);
  if (!claim) return false;
  // After the batch that may only now open it.
  queueMicrotask(() => {
    const root = claim.element.current?.id;
    if (claim.isOpen && root !== undefined) host.request(JSON.stringify({ op: "bringForward", root }));
  });
  return true;
}

/** The person has let go of the edge of the window they resized: its size now. */
function windowResizedByPerson(root: number | undefined, size: WindowSize) {
  const prev = currentPriority;
  currentPriority = DiscreteEventPriority;
  try {
    claimOf(root)?.resized(size);
  } catch (e) {
    log("[react] onResizeEnd handler error", (e as Error)?.stack ?? e);
  } finally {
    currentPriority = prev;
  }
}

/** A `<Window>` is removed: its window closes. The one that was to be told of an early close, removed
 *  before it was: the next claimed in this commit tells it, or the wait ends (endCloseHold). */
export function releaseWindow(claim: WindowClaim) {
  thread.windows.delete(claim);
  if (thread.teller === claim) {
    thread.teller = undefined;
    queueMicrotask(() => {
      if (thread.closeHold === "told" && thread.teller === undefined && thread.closedUnclaimed) endCloseHold(false);
    });
  }
  scheduleFlush();
}

/** The windows that are open, for a crash of this run (runs.ts): one the person has pressed to close
 *  is not, even while the app is still asked about it. */
function noteOpenWindows() {
  noteWindows([...thread.windows].flatMap((c) => (c.isOpen && !c.isTold && c.id != null ? [c.id] : [])));
}

function syncWindow() {
  noteOpenWindows();
  if (process.env.NODE_ENV !== "production" && !saidLoose && loose.size && [...thread.windows].filter((c) => c.isOpen).length > 1) {
    log("[react] an element at the top of the tree is in no <Window>, and the app has several: it is drawn in the first (docs/app-structure.md, \"Several windows\")");
    saidLoose = true;
  }
  if (!keepsProcess) return;
  // The window a visible start opened waits for the app's first `<Window>`: a commit before it
  // (a first render of nothing, while the app reads its data) neither hides it nor gives away a
  // close the person makes meanwhile, which that `<Window>` is told (T569).
  if (!thread.hasClaimed) return;
  const isAnyOpen = [...thread.windows].some((c) => c.isOpen);
  if (isAnyOpen === thread.windowShown) return;
  thread.windowShown = isAnyOpen;
  if (isAnyOpen) return void holdRelease();
  // Every window that had an element went with it. What this closes is the start's, if none had it.
  traceWindow("request", { open: false });
  host.request(JSON.stringify({ op: "window", open: false }));
  releaseDue = true;
}

/** The person closed the window whose element is `root` (`windowclosed`): the window is gone, the
 *  process stays. While the app has work under way the close is held first (`asked`): the window is
 *  still there, with its content, until the app has answered, with a commit that takes this `<Window>`
 *  away, or was too late (`over`). */
function windowClosedByPerson(root: number | undefined, reason: CloseReason, hold?: "asked" | "over") {
  const claim = claimOf(root);
  traceWindow("windowclosed", { root, id: claim?.id, claims: thread.windows.size, windowShown: thread.windowShown, hold });
  // The app took that one away meanwhile, or answered just as it was over: what it answered comes to
  // the backend after this.
  if (hold === "over" ? !claim?.isTold : !claim && root !== undefined) return;
  // The window shown, and no `<Window>` has it yet: the one the process started with, closed
  // before the app drew into it. The next `<Window>` mounted is told (claimWindow; the rule is
  // above endCloseHold).
  // The launches after it wait until that `<Window>` has been told (a handler registered before
  // the first commit, as Files registers its own, would otherwise take them first); none is
  // waited for once the app has committed without one. The start window waits for the first
  // `<Window>` (syncWindow), so this close can come after commits of nothing: the close is owed
  // to that `<Window>` all the same, and a launch after it, which asks for a window, takes it.
  if (!claim && thread.windowShown) {
    thread.closedUnclaimed = true;
    thread.closedReason = reason;
    if (!thread.hasCommitted) {
      holdLaunches();
      thread.closeHold = "commit";
    }
  }
  // A launch still waiting for the app's first handler (it is starting), that asked to show it,
  // came before this close and was answered by the window just closed: the close stands over it.
  const dropped = dropWaitingShows();
  if (dropped) traceWindow("dropped", { launches: dropped });
  if (hold === "asked" && claim) {
    claim.isTold = true;
    noteOpenWindows();
    claim.told(reason);
    return;
  }
  // Held for no `<Window>`: nothing answers it, so the window goes now.
  if (hold === "asked") host.request(JSON.stringify({ op: "window", open: false }));
  if (claim) {
    claim.isOpen = false;
    claim.isClosed = true;
    // Before the app's code hears of the close.
    noteOpenWindows();
  }
  if (keepsProcess && ![...thread.windows].some((c) => c.isOpen)) {
    thread.windowShown = false;
    // Before the content is taken down: the commit that releases its tree may come at once.
    releaseDue = true;
  }
  if (!claim) return;
  claim.gone();
  if (!claim.isTold) claim.told(reason);
  claim.isTold = true;
}

/** No window open nor wanted. */
function hasNoWindow() {
  return !thread.windowShown && ![...thread.windows].some((c) => c.isOpen);
}

/** No window, and no host node left: the window's tree is released. React forgets a removed
 *  subtree's nodes in the passive effects after the commit that removed it, so this holds by the
 *  collection's time, not at that commit's end. With no window but nodes still there (a closed
 *  `<Window>` not yet removed, or passive effects that a busy machine has not run yet), the
 *  collection is due again when the last of them is forgotten (T731). */
function isAtRest() {
  if (!hasNoWindow()) return false;
  if (nodes.size === 0) return true;
  releaseDue = true;
  return false;
}

/** After the commit that took a closed window's content down: the collection at rest is due
 *  (release.ts), asked if the tree is released by then. */
function armRelease() {
  if (!keepsProcess || !releaseDue || !hasNoWindow()) return;
  releaseDue = false;
  stats.releaseArmedAt = Date.now();
  releaseSoon(isAtRest, (ms) => {
    stats.releases++;
    stats.lastReleaseMs = ms;
    stats.maxReleaseMs = Math.max(stats.maxReleaseMs, ms);
    stats.lastReleaseAt = Date.now();
  });
}

/** A launch, a window or the process's end comes first: no collection at rest until the next
 *  close. Says whether one was due. */
function holdRelease(): boolean {
  const wasDue = releaseDue;
  releaseDue = false;
  if (!cancelRelease()) return wasDue;
  stats.releasesCancelled++;
  return true;
}

// ------------------------------------------------------------------ props -> wire

const EV: [string, number][] = [
  ["onPress", 1], ["onChangeText", 2], ["onChange", 2], ["onSubmit", 4], ["onFocus", 8], ["onBlur", 8], ["onUnusedKey", 8],
  ["onHoverChange", 16], ["onHoverIn", 16], ["onHoverOut", 16], ["onScroll", 32], ["onDoublePress", 64], ["onZoom", 256],
  ["onKeyDown", 512], ["onDismiss", 1024], ["onContextMenu", 2048], ["onAdjust", 4096], ["onTrack", 8192], ["onPointerMove", 16384],
  ["onLoad", 32768], ["onLoadFailed", 65536], ["onFocusWithin", 131072],
  ["onSelectionChange", 262144], ["onLongPress", 524288], ["onDrop", 1048576], ["onAltKey", 2097152], ["onDragOver", 4194304], ["onSwipe", 8388608], ["onTextTopChange", 16777216], ["onOfferStart", 33554432], ["onOfferEnd", 33554432],
];

/** `share`: send the style and an icon's glyph as shared ids (`tws`, `gls`, below); templates keep them inline. */
export function toWire(type: string, p: Props, share = false): Props {
  const w: Props = {};
  let ev = 0;
  for (const [k, bit] of EV) if (typeof p[k] === "function") ev |= bit;
  if (ev) w.ev = ev;
  if (p.tw) {
    if (share && isSharing && typeof p.tw === "object") w.tws = styleId(p.tw);
    else w.tw = p.tw;
  }
  if (p.style) w.style = p.style;
  const id = p.testID ?? p.id;
  if (process.env.NODE_ENV !== "production" && p.style) sayUnknownStyleKeys(type, p.style, id);
  if (id != null) w.id = String(id);
  if (p.role) w.role = p.role;
  const label = p["aria-label"] ?? p.accessibilityLabel;
  if (label != null) w.label = String(label);
  if (p["aria-description"] != null) w.description = String(p["aria-description"]);
  if (p.assistiveRefusal != null) w.assistive_refusal = { with_keyboard: String(p.assistiveRefusal.withKeyboard), without: String(p.assistiveRefusal.without) };
  const checked = p["aria-checked"] ?? p.checked;
  if (checked === "mixed") { w.checked = true; w.mixed = true; }
  else if (checked != null) w.checked = !!checked;
  if (p.disabled || p["aria-disabled"]) w.disabled = true;
  if (p.focusable != null) w.focusable = !!p.focusable;
  // Component states: they select the style's state variants and are reported to assistive
  // technology. A toggle button's pressed state is its checked state.
  if (p["aria-pressed"] != null && w.checked == null) w.checked = !!p["aria-pressed"];
  // Three-valued, as ARIA's: absent for an element that does not expand, false when collapsed.
  const expanded = p["aria-expanded"] ?? p.expanded;
  if (expanded != null) w.expanded = !!expanded;
  if (p["aria-selected"] ?? p.selected) w.selected = true;
  if (p.highlighted) w.highlighted = true;
  if (p["aria-invalid"] ?? p.invalid) w.invalid = true;
  if (p["aria-sort"] === "ascending" || p["aria-sort"] === "descending") w.sort = p["aria-sort"];
  if (p["aria-multiselectable"]) w.multiselectable = true;
  if (p["aria-hidden"]) w.assistive_hidden = true;
  if (p.accessibleActions?.length) w.actions = p.accessibleActions.map((a: AccessibleAction) => (a.isDisabled ? null : String(a.name)));
  if (p.pressSelects) w.press_selects = true;
  if (p.inactive) w.inactive = true;
  if (p.appearance === "dark" || p.appearance === "light") w.appearance = p.appearance;
  if (p.reveal === "hover" || p.reveal === "rest") w.reveal = p.reveal;
  if (p["aria-haspopup"]) w.popup = p["aria-haspopup"] === true ? "menu" : String(p["aria-haspopup"]);
  if (p["aria-activedescendant"]) w.active_descendant = String(p["aria-activedescendant"]);
  if (p.readerFocus) w.reader_focus = true;
  if (p.focusGroup) w.focus_group = true;
  if (p.focusFollows) w.focus_follows = true;
  if (p.defaultAction) w.default_action = true;
  if (p.cancelAction) w.cancel_action = true;
  if (p.keys?.length) w.keys = p.keys;
  if (p.forceState?.length) w.force = p.forceState;
  if (p.pressHold) w.press_hold = p.pressHold;
  if (p.overlay) w.overlay = p.overlay;
  if (p.range) w.range = p.range;
  if (p.movesWindow) w.moves_window = true;
  if (p.claimsDrag) w.claims_drag = p.claimsDrag;
  if (p.takesPointer) w.takes_pointer = true;
  if (p.isFloatingPanel) w.floating_panel = true;
  if (p.ignoresAutoFocus) w.ignores_autofocus = true;
  if (p.windowControls) w.window_controls = p.windowControls;
  if (p.needsWindowControls) w.needs_window_controls = true;
  if (p.windowRadius !== undefined) w.window_radius = p.windowRadius;
  if (p.isWindowMaterial) w.is_window_material = true;
  // (`WindowPicturePlace`'s alone, windowPicture.ts: no app's type has it.)
  if (p.windowPicture) w.window_picture = p.windowPicture;
  if (p.isWindowContent) w.is_window_content = true;
  if (p.isWindowFit) w.is_window_fit = true;
  if (p.isWindowFitRoom) w.is_window_fit_room = true;
  if (p.isDestructive) w.is_destructive = true;
  // A text whose children are strings and numbers only carries them as one string; one with
  // elements inside is a paragraph, whose children are its runs (docs/proposals/inline-text.md).
  if (type === "text" && isTextContent(p.children)) {
    const c = p.children;
    w.text = Array.isArray(c) ? c.filter((x) => x != null && x !== false).join("") : c == null || c === false ? "" : String(c);
  }
  if (type === "text" && p.recoveryKey) Object.assign(w, p.recoveryKey.wire());
  if (p.slot != null) w.slot = String(p.slot);
  if (type === "input") {
    if (p.placeholder != null) w.placeholder = String(p.placeholder);
    if (p.secure) w.secure = true;
    if (p.password) {
      w.password = wirePassword(p.password);
      w.secure = true;
    }
    if (p.revealed) w.revealed = true;
    if (p.multiline) w.multiline = true;
    if (p.document) w.document = true;
    if (p.returnSubmits) w.return_submits = true;
    if (p.insertsTab) w.inserts_tab = true;
    if (p.spelling === "check" || p.spelling === "correct") w.spelling = p.spelling;
    if (p.initialSelection) w.initial_selection = [p.initialSelection.start, p.initialSelection.end];
  }
  if (p.autoFocus) w.autofocus = true;
  if (type === "icon") {
    if (p.glyph) {
      if (share && isSharing && typeof p.glyph === "object") w.gls = glyphId(p.glyph);
      else w.glyph = p.glyph;
    }
    if (p.stroke != null) w.stroke = p.stroke;
    if (p.filled) w.filled = true;
  }
  if (type === "terminal" && p.textSize != null) w.text_size = p.textSize;
  if (p.window) w.window = wireWindow(p.window);
  for (const k of ["spring", "matched", "count", "estimate", "index", "bind", "drag", "measure", "source", "scene", "params", "shape", "shell"]) if (p[k] != null) w[k] = p[k];
  // Its handle is another element's prop (`handle_of`), sent by `syncHandles`.
  if (p.draggable) w.draggable = { grab: p.draggable.grab, constraints: p.draggable.constraints, drives: p.draggable.drives };
  if (p.offer) w.offer = p.offer;
  if (p.takes) w.takes = p.takes;
  if (p.image) w.image = wireImage(p.image);
  if (type === "tlist") {
    if (p.template) w.template = p.template;
    if (p.keyField) w.key = String(p.keyField);
    if (p.countedField) w.counted = String(p.countedField);
    if (p.itemWidth) w.item_width = p.itemWidth;
    if (p.keptKey != null) w.kept_key = p.keptKey;
    if (p.reorder) w.reorder = p.reorder;
  }
  if (p.layout) w.layout = true;
  if (p.horizontal) w.horizontal = true;
  if (p.vertical) w.vertical = true;
  if (p.panning === "free") w.panning = "free";
  if (p.zoomable) w.zoomable = p.zoomable;
  if (p.backSwipe) w.back_swipe = p.backSwipe;
  if (p.scrollBar === false) w.no_scroll_bar = true;
  if (p.scrollValue) w.scroll_value = p.scrollValue;
  if (p.endStrips != null) w.end_strips = p.endStrips;
  if (p.inert) w.inert = true;
  if (p.initialScroll != null) w.scroll_start = wirePlace(p.initialScroll);
  if (p.followEnd) w.follow_end = true;
  // Dev mode: where the element was written, and where the component that rendered it was used
  // (jsx-dev-runtime.ts); the core keeps it for review tools. A production build defines
  // NODE_ENV, so this line is not in its bundle.
  if (process.env.NODE_ENV !== "production" && (p.__kitSrc || p.__kitUse)) w.src = srcOf(p.__kitSrc ?? null, p.__kitUse ?? null);
  return w;
}

// Shared styles (docs/protocol.md, "Shared styles and glyphs"): each distinct resolved style is sent once,
// as ["st", id, tw], in the batch that first uses it and ahead of that element; elements carry
// `tws: id`. An id names one content for the life of this thread: a style whose content changes
// (a theme saved, a hot update) is new content and gets a new id. Templates keep their styles
// inline (they are sent once per list anyway).
// Icon glyphs (path data) are shared the same way: ["gl", id, glyph], and `gls: id` on the icon, or
// in the field of a template list's record that its rows draw as an icon (withSharedIcons).
// The ids are the thread's (above): a load of this module after another sends its styles again,
// under new ids, rather than give an id the host holds a second content.
function sharer(op: string): (value: object) => number {
  const byObject = new WeakMap<object, number>();
  const byJson = new Map<string, number>();
  return (value) => {
    let id = byObject.get(value);
    if (id === undefined) {
      const json = JSON.stringify(value);
      id = byJson.get(json);
      if (id === undefined) {
        id = thread.shared[op] ??= 1;
        thread.shared[op]++;
        byJson.set(json, id);
        ops.push([op, id, value]);
      }
      byObject.set(value, id);
    }
    return id;
  };
}
const styleId = sharer("st");
const glyphId = sharer("gl");

/** False while a batch that is read and never sent is made (batchOf's `isRead`): its styles and
 *  glyphs stay inline, so that no id is given out that the backend never learns. */
let isSharing = true;

// One `src` object per pair of places, so an update compares it by identity, not as JSON.
const srcs = new Map<unknown, Map<unknown, Props>>();
function srcOf(at: unknown, use: unknown): Props {
  let m = srcs.get(at);
  if (!m) srcs.set(at, (m = new Map()));
  let s = m.get(use);
  if (!s) m.set(use, (s = { at, use }));
  return s;
}

function same(a: unknown, b: unknown) {
  if (a === b) return true;
  if (typeof a !== "object" || typeof b !== "object" || !a || !b) return false;
  return JSON.stringify(a) === JSON.stringify(b); // inline style objects and bindings are small
}

function diffWire(prev: Props, next: Props): Props | null {
  let patch: Props | null = null;
  for (const k in prev) if (!(k in next)) (patch ??= {})[k] = null;
  for (const k in next) if (!same(prev[k], next[k])) (patch ??= {})[k] = next[k];
  return patch;
}

// A message value (@rouge-kit/intl, D217) is text: it formats itself when made a string. It is
// known by its shared symbol, so that this package does not import that one.
const MESSAGE = Symbol.for("rouge-kit.message");
const isText = (x: unknown) => typeof x === "string" || typeof x === "number" || (typeof x === "object" && x !== null && (x as Record<symbol, unknown>)[MESSAGE] === true && !(x as { elements?: unknown }).elements);

function isTextContent(c: unknown) {
  return isText(c) || (Array.isArray(c) && c.every((x) => isText(x) || x == null || x === false));
}

// ------------------------------------------------------------------ controlled inputs
// The classic cross-thread problem: the user types "ab" quickly; JavaScript renders value "a"
// after the first key while the field already holds "ab", and sending "a" would eat the "b".
// Each native edit carries a sequence number; the script echoes the number of the last edit it
// had seen when it rendered, and the host drops any value older than the field's latest edit.
// The backend owns the text, caret and composition, so nothing flickers while JavaScript catches up.

const pendingInputs = new Set<HostNode>();

function syncInput(node: HostNode, value: unknown) {
  if (value === undefined || node.passwordField) return;
  const v = value == null ? "" : String(value);
  if (v === node.nativeValue) return;
  node.nativeValue = v;
  ops.push(["v", node.id, v, node.seq]);
}

/** An input keeps the first password it is given, for good: what comes from the host is that one's. */
function syncPassword(node: HostNode, password: Password | undefined) {
  if (!password || node.passwordField) return;
  node.passwordField = {
    id: node.id,
    password,
    clear: () => { ops.push(["cp", node.id]); scheduleFlush(); },
    focus: () => native.focus(node),
    isMounted: () => isMounted(node),
  };
  setPasswordField(node.passwordField);
}

// ------------------------------------------------------------------ events

let currentPriority: number = NoEventPriority;

/** A key that no focused element used: a window-level shortcut (docs/protocol.md, `key`). */
export interface KeyPress {
  /** The character typed, or a named key (`ArrowUp`, `Enter`, `Escape`, …). */
  key: string;
  shift: boolean;
  /** The platform's shortcut modifier: Command on macOS, Control elsewhere. */
  cmd: boolean;
  alt: boolean;
  ctrl: boolean;
  /** The key was held down and came again by itself. */
  repeat: boolean;
}
interface KeyListener {
  readonly hear: (e: KeyPress) => boolean | void;
  readonly surface: Surface | undefined;
  readonly decidesQuit: boolean;
}
const keyListeners = new Set<KeyListener>();

/** Whether a listener for `own` hears what came to `surface`: one for none hears everything, and what
 *  came to none is everyone's. */
const isFor = (own: Surface | undefined, surface: Surface | undefined) => !surface || !own || own === surface;

/** Listen to window-level keys; returns the function that stops listening. `surface`: the window or
 *  the surface that the listener is for (`SurfaceContext`): it hears a key only when that one has the
 *  keyboard. A listener for none hears every key. `decidesQuit`: it says itself what Command-Q does
 *  there (a window's commands); where no listener does, a Command-Q that none takes quits the app. */
export function addKeyListener(hear: (e: KeyPress) => boolean | void, surface?: Surface, decidesQuit = false): () => void {
  const listener = { hear, surface, decidesQuit };
  keyListeners.add(listener);
  return () => {
    keyListeners.delete(listener);
  };
}

/** A key that nothing took, asked of the element of `surface` that has the keyboard, before the
 *  window's listeners (`onUnusedKey`). From a popup's surface, only of one inside the popup's node:
 *  what is behind it may not have been told of losing the keyboard. Returns whether it was used. */
function askFocused(e: KeyPress, surface: Surface | undefined, popup: number | undefined): boolean {
  for (const node of focused) {
    let top = node;
    let isInPopup = node.id === popup;
    while (top.parent) {
      top = top.parent;
      isInPopup ||= top.id === popup;
    }
    if (surfaceOf(top.id) === surface && (popup === undefined || isInPopup) && node.props.onUnusedKey?.(e)) return true;
  }
  return false;
}

/** A key that no element of `surface` used. Returns whether a listener says it did something. */
function hearKey(e: KeyPress, surface: Surface | undefined): boolean {
  const heard = [...keyListeners].filter(l => isFor(l.surface, surface));
  return heard.map(l => l.hear(e)).includes(true) || (!heard.some(l => l.decidesQuit) && (quitByKey(e, surface) || settingsByKey(e, surface)));
}

/** Hands a key that an element took on to the window, or to the surface the element is in, as if
 *  the element had not taken it: for a key it wants only at times (a list's Space, which is
 *  type-select's while a name is typed). Returns whether it did something there: if not, the element
 *  can still use it. */
export function passKey(e: KeyPress, element?: HostNode | null): boolean {
  let top = element ?? undefined;
  while (top?.parent) top = top.parent;
  return hearKey(e, surfaceOf(top?.id));
}

/** Where a mouse's back or forward button asks to go. */
export type NavigateTo = "back" | "forward";
interface NavigateListener {
  readonly hear: (to: NavigateTo) => void;
  readonly surface: Surface | undefined;
}
const navigateListeners = new Set<NavigateListener>();

/** Listen to the mouse's back and forward buttons, each as it goes down; returns the function that
 *  stops listening. `surface`: as `addKeyListener`'s, the one the pointer is over. An app handles the
 *  Back and Forward commands instead (@rouge-kit/commands). */
export function addNavigateListener(hear: (to: NavigateTo) => void, surface?: Surface): () => void {
  const listener = { hear, surface };
  navigateListeners.add(listener);
  return () => {
    navigateListeners.delete(listener);
  };
}

interface MenuItemListener {
  readonly hear: (number: number) => void;
  readonly surface: Surface | undefined;
}
const menuItemListeners = new Set<MenuItemListener>();

/** Listen to the items of the menu bar that are run from outside the app, each by the number that it
 *  was published with; returns the function that stops listening. `surface`: as `addKeyListener`'s, the
 *  one whose menus they are. `CommandWindow` hears them (@rouge-kit/commands). */
export function addMenuItemListener(hear: (number: number) => void, surface?: Surface): () => void {
  const listener = { hear, surface };
  menuItemListeners.add(listener);
  return () => {
    menuItemListeners.delete(listener);
  };
}

/** What a window tells of itself. */
export interface WindowSignal {
  /** Its first frame with content is on the screen, or it has the keyboard, or has it no more. */
  readonly kind: "shown" | "focus" | "blur";
  /** Since when, in milliseconds on the wall clock (`Date.now()`). */
  readonly ms: number;
  /** The display said so. Without it `ms` is when the event was made, a little after the frame. */
  readonly isConfirmed: boolean;
}
interface WindowSignalListener {
  readonly hear: (signal: WindowSignal) => void;
  readonly surface: Surface;
}
const windowSignalListeners = new Set<WindowSignalListener>();
/** What each open window told last, by its element, for a listener that comes later. */
const windowSignals = new Map<number, { shown?: WindowSignal; focus?: WindowSignal }>();

/** Listen to what the window of `surface` (`SurfaceContext`) tells of itself; returns the function that
 *  stops listening. A shell surface tells of the keyboard alone (`focus`, `blur`), after the letters
 *  that came before it. One that comes late hears at once how things are. An app has `<Window onShown>` and
 *  `mayConfirm()`. */
export function addWindowSignalListener(hear: (signal: WindowSignal) => void, surface: Surface): () => void {
  const listener = { hear, surface };
  windowSignalListeners.add(listener);
  for (const [root, { shown, focus }] of windowSignals) {
    if (surfaceOf(root) !== surface) continue;
    if (shown) hear(shown);
    if (focus?.kind === "focus") hear(focus);
  }
  return () => {
    windowSignalListeners.delete(listener);
  };
}

function hearWindowSignal(root: number, signal: WindowSignal) {
  const surface = surfaceOf(root);
  if (!surface) return;
  for (const gone of [...windowSignals.keys()].filter((id) => !surfaceOf(id))) windowSignals.delete(gone);
  const said = windowSignals.get(root) ?? {};
  windowSignals.set(root, signal.kind === "shown" ? { ...said, shown: signal } : { ...said, focus: signal });
  const prev = currentPriority;
  currentPriority = DiscreteEventPriority;
  try {
    for (const l of [...windowSignalListeners]) if (l.surface === surface) l.hear(signal);
  } catch (e) {
    log(`[react] ${signal.kind} handler error`, (e as Error)?.stack ?? e);
  } finally {
    currentPriority = prev;
  }
}

// Events where only the latest value counts, merged while the app is behind (T119; docs/
// protocol.md, "Merged events"): a drag's moves (`track` with phase `move`; the press, the
// release and a cancel are never merged), the pointer over a node (`pointer`) and a scroll
// position (`scroll`) and an element's size (`size`), each per node; a dragged element's moves (`drag`) as `track`'s. One that arrives is held until the event loop's next turn
// (`setImmediate`): the events the host queued meanwhile arrive in the same turn, so a later one
// of the same kind and node replaces it in its place, and the handler sees the latest only. Any
// other event that reaches a handler delivers what is held first, so the order between a merged stream and everything
// else is kept, and nothing is lost but the values in between. Both ways an event reaches this
// thread (a worker's queued calls, or the interface thread's queue in the single-thread variant)
// deliver what is queued in one turn, so this covers both.
const held = new Map<string, any>();
let heldTurn = false;

/** What waits for the next frame drawn (`native.afterDrawn`). */
let waiting: (() => void) | undefined;
const DRAWN_WITHIN_MS = 50;
/** A ping that came while something waited: answered once that is done, so that the input it came
 *  from is unanswered until then, and what is pressed or typed meanwhile stays held (busy.rs, the
 *  input hold), then arrives after it. */
let owedPong: number | undefined;

function runWaiting() {
  const run = waiting;
  waiting = undefined;
  try {
    run?.();
  } finally {
    // Once, whatever came of it: an input never answered stays held.
    const seq = owedPong;
    owedPong = undefined;
    // After the batch of what ran, which is queued by now (scheduleFlush).
    if (seq !== undefined) queueMicrotask(() => host.pong?.(seq));
  }
}

function mergeKey(m: any): string | null {
  if (m.t === "track" || m.t === "drag" || m.t === "swipe") return m.phase === "move" ? `${m.t}:${m.id}` : null;
  if (m.t === "pointer" || m.t === "scroll" || m.t === "size") return `${m.t}:${m.id}`;
  return null;
}

/** A ping that came while events were held: it says that they are handled, so it is answered once
 *  what their handlers set is committed. */
let heldPing: any;
/** What the held events' handlers set is not committed yet: React does that in a turn it has asked
 *  for, which what is asked for after it follows. */
let isCommitting = false;

function deliverHeld() {
  if (!held.size) return;
  const ms = [...held.values()];
  held.clear();
  const ping = heldPing;
  heldPing = undefined;
  for (const m of ms) handle(m);
  isCommitting = true;
  // Asked from a microtask: React asks for its turn from one that the handlers queued.
  queueMicrotask(() => nextTurn(() => {
    isCommitting = false;
    if (ping) handle(ping);
  }));
}

function dispatch(json: string) {
  const m = JSON.parse(json);
  // When a drag's input reached this thread, for the drags' delay (docs/protocol.md, "Drag
  // delay").
  if (m.t === "track" || m.t === "drag" || m.t === "reorder") m.received = clock();
  const k = mergeKey(m);
  if (k) {
    if (tracing) log(JSON.stringify({ event: "trace-in", t: m.t, id: m.id, at: wall() }));
    if (held.has(k)) stats.merged++;
    held.set(k, m);
    if (!heldTurn) {
      heldTurn = true;
      nextTurn(() => { heldTurn = false; deliverHeld(); });
    }
    return;
  }
  // A ping does not deliver what is held: that would undo the merging for the pings that come
  // while the app is behind. It is answered with it, a turn later, and after the commit (T2448):
  // answered at once, `idle` took a window that had yet to draw at its size for one at rest. A
  // frame's presentation and an error concern no handler.
  if (m.t === "ping" && held.size) return void (heldPing = m);
  if (m.t === "ping" && isCommitting) return void queueMicrotask(() => nextTurn(() => handle(m)));
  if (m.t !== "ping" && m.t !== "presented" && m.t !== "error") deliverHeld();
  const input = inputOf(m);
  // What waits for a frame is done before what the person did next is heard.
  if (input || m.t === "dismiss" || (m.t === "track" && m.phase === "down")) runWaiting();
  handling(input, () => handle(m, true));
}

/** What a person presses, and so may confirm with. */
const PRESSES = new Set(["press", "dpress", "longpress", "row", "action", "submit", "key", "keydown", "system-menu-closed"]);

/** The press or the key that an event tells of, for `mayConfirm`; undefined for any other event. */
function inputOf(m: any): Input | undefined {
  // An item of the system's menu bar is a command the person chose, made in no window's node.
  if (m.t === "menuitem") return {};
  // A menu that is held open chooses as the button is let go.
  if (!PRESSES.has(m.t) && !(m.t === "track" && m.phase === "up" && !m.canceled)) return undefined;
  // The system shows its menus over a window alone.
  if (m.t === "system-menu-closed") return { early: m.early, window: "a menu of the system's" };
  let top = nodes.get(m.id ?? m.root);
  while (top?.parent) top = top.parent;
  const began = m.began === undefined ? undefined : { at: m.began, isRepeat: !!m.repeat };
  // A shell surface that takes the keyboard is judged as a window is; one that never does, never confirms.
  if (top?.type === "shell_surface") {
    const { name, keyboard = "never" } = top.props.shell;
    return { early: m.early, window: keyboard === "never" ? undefined : `the shell surface ${JSON.stringify(name)}`, began };
  }
  if (top?.type !== "window") return { early: m.early, began };
  const id = top.props.window?.id;
  return { early: m.early, window: id === undefined ? "the app's window" : `the window ${JSON.stringify(id)}`, began };
}

/** The app's handler for a numbered pointer input has run: the batch its commit goes out in, in
 *  this turn, names the input. A handler that changed nothing commits nothing: a batch of no ops
 *  then says the app has handled the input and placed nothing new, so what is dragged is drawn
 *  from the app's placement as it stands (docs/drags.md). */
function answerInput(m: any) {
  if (m.input === undefined) return;
  const a = (answeredInput = { n: m.input, received: m.received ?? clock(), handled: clock() });
  nextTurn(() => { if (answeredInput === a) flush(); });
}

function handle(m: any, traced = false) {
  if (m.t === "presented") {
    presentedWaiters.get(m.seq)?.(m.ms);
    presentedWaiters.delete(m.seq);
    return;
  }
  if (m.t === "focusedfirst") {
    focusAnswers.get(m.ask)?.(m.found);
    focusAnswers.delete(m.ask);
    return;
  }
  if (m.t === "handed") {
    handedAnswers.get(m.ask)?.(m.handed);
    handedAnswers.delete(m.ask);
    return;
  }
  if (m.t === "presentedin") return [...shownAsks].find((ask) => ask.sent?.number === m.ask)?.answer(m.shown);
  if (m.t === "focusplace") {
    focusPlaceAnswers.get(m.ask)?.(m.rect && { rect: m.rect, visible: m.visible });
    focusPlaceAnswers.delete(m.ask);
    return;
  }
  // Every event sent before this one has been handled (docs/threads.md, "Busy state").
  if (m.t === "ping") return waiting ? void (owedPong = m.seq) : host.pong?.(m.seq);
  if (m.t === "closed") { thread.windowClosed = true; process.exit(0); }
  if (m.t === "windowclosed") return windowClosedByPerson(m.root, m.isQuit ? "quit" : "closed", m.hold);
  if (m.t === "windowresized") return windowResizedByPerson(m.root, { width: m.width, height: m.height });
  if (m.t === "quitrequest") return runQuitRequest();
  // Before the trace below: what it carries is never written to a log (launch.ts).
  if (m.t === "activationtoken") return answerLaunchEnvironment(m.req, m.environment);
  if (m.t === "heldwindows") return answerHeldWindows(m.req, m.windows);
  if (m.t === "quitcopies") return answerQuitCopies(m.req, m.said, m.copy, m.answers);
  if (m.t === "copied") return answerCopy(m.req, m.taken);
  if (m.t === "clipboardread") return answerRead(m);
  if (m.t === "clipboard") return hearClipboard(m.hasFiles, m.hasText);
  if (m.t === "cuttext") return answerCutText(m.req, m.text === undefined ? undefined : { text: m.text, rect: m.rect });
  if (m.t === "displayscale") return setDisplayScale(m.scale, m.root);
  if (m.t === "commandkey") return commandLogoChanged();
  if (m.t === "accent") return accentChanged();
  if (m.t === "motionreduced") return setMotionReduced(m.on);
  if (m.t === "edits") {
    const node = nodes.get(m.id);
    return setFocusedField(node && { can: m.can ?? [], edit: (edit) => native.edit(node, edit) }, m.root);
  }
  if (m.t === "windowshown") return hearWindowSignal(m.root, { kind: "shown", ms: m.ms, isConfirmed: m.shown === "display" });
  if (m.t === "windowfocus") return hearWindowSignal(m.root, { kind: m.on ? "focus" : "blur", ms: m.ms, isConfirmed: true });
  if (m.t === "launch") {
    // A launch after such a close waits until the `<Window>` has been told (claimWindow). Once
    // the app has committed with no `<Window>`, one that shows the app asks for a window again:
    // the next one is not given the close.
    if (thread.closedUnclaimed && thread.closeHold === "none" && m.kind !== "action") thread.closedUnclaimed = false;
    // A launch may show the app after work of its own (Files prepares its cache first): the
    // collection at rest is not asked from its arrival on. An action asks no window: once it is
    // handled, the collection held is due again, unless the action claimed a window.
    const wasDue = holdRelease();
    const { t: _, ask, ...sent } = m;
    const launch = readLaunch(sent as SentLaunch);
    const answer = ask === undefined ? undefined : launchAnswerer(ask);
    // An app that takes no launches, or not yet: its window need not wait for it. But `restore` is not
    // answered before a handler has had it, which may register after the first commit: the launches
    // after it would not wait. The backend's own bound holds them where none ever does.
    if (!runLaunch(launch, answer) && thread.hasCommitted && launch.kind !== "restore") answer?.(undefined);
    if (wasDue && launch.kind === "action") {
      releaseDue = true;
      armRelease();
    }
    return;
  }
  // The process is about to end (closing.ts): the app's handlers, then the answer that ends it.
  if (m.t === "closing") {
    holdRelease();
    thread.windowClosed = true;
    traceWindow("closing", { reason: m.reason });
    endRun();
    return runClosing(m.reason, () => host.closingDone?.());
  }
  if (m.t === "error") {
    log("[react] host error:", m.message);
    if (OUT_OF_STEP.test(m.message ?? "")) outOfStep(m.message);
    return;
  }
  // Every event that reaches the JavaScript thread is in the trace, so a check can hold work
  // that must not reach it (scrolling) to none.
  // A field's edit carries its text's length, so a measurement can tell which key it was (T293).
  if (tracing && traced) log(JSON.stringify({ event: "trace-in", t: m.t, id: m.id, at: wall(), ...(m.t === "input" ? { n: String(m.v ?? "").length } : {}) }));
  if (m.t === "key" || m.t === "navigate" || m.t === "menuitem") {
    // Of a window that the app has taken away, and that is still on the screen for the next one's first
    // frame: no one's.
    if (m.root !== undefined && !surfaceOf(m.root)) return;
    const prev = currentPriority;
    currentPriority = DiscreteEventPriority;
    const at = wall();
    try {
      if (m.t === "key") {
        const e: KeyPress = { key: m.key, shift: !!m.shift, cmd: !!m.cmd, alt: !!m.alt, ctrl: !!m.ctrl, repeat: !!m.repeat };
        const surface = surfaceOf(m.root);
        // From a popup's surface only the focused element hears it (popups.rs).
        if (!askFocused(e, surface, m.popup) && m.popup === undefined) hearKey(e, surface);
      } else if (m.t === "navigate") {
        const surface = surfaceOf(m.root);
        for (const l of [...navigateListeners]) if (isFor(l.surface, surface)) l.hear(m.to);
      } else {
        const surface = surfaceOf(m.root);
        for (const l of [...menuItemListeners]) if (isFor(l.surface, surface)) l.hear(m.number);
      }
      if (timingInputs()) tracer().event = { t: m.t, at, handlerEnd: wall() };
    } catch (e) {
      log(`[react] ${m.t} handler error`, (e as Error)?.stack ?? e);
    } finally {
      currentPriority = prev;
    }
    return;
  }
  if (m.t === "system-menu-closed") {
    const closed = thread.systemMenus.get(m.id);
    thread.systemMenus.delete(m.id);
    const prev = currentPriority;
    currentPriority = DiscreteEventPriority;
    try {
      closed?.(m.value ?? undefined);
    } catch (e) {
      log("[react] handler error", (e as Error)?.stack ?? e);
    } finally {
      currentPriority = prev;
    }
    return;
  }
  // A drag's end is told though its element has gone from the tree meanwhile (a list that closed
  // while its row was dragged): to the handler the drag began with.
  if (m.t === "offer_end") {
    const kept = offerEnds.get(m.drag);
    offerEnds.delete(m.drag);
    const prev = currentPriority;
    currentPriority = DiscreteEventPriority;
    try {
      (nodes.get(m.id)?.props.onOfferEnd ?? kept)?.(m.is_dropped, m.drag);
    } catch (e) {
      log("[react] handler error", (e as Error)?.stack ?? e);
    } finally {
      currentPriority = prev;
    }
    return;
  }
  const node = nodes.get(m.id);
  if (!node) {
    if (m.t === "rows") { answering = Math.max(answering ?? 0, m.req); flush(true); }
    return;
  }
  const p = node.props;
  const prev = currentPriority;
  currentPriority = m.t === "scroll" || m.t === "hover" || m.t === "range" || m.t === "zoom" || m.t === "zoomed" || m.t === "moved" || m.t === "swipe" || m.t === "back_swipe" || m.t === "pointer" || m.t === "size" ? ContinuousEventPriority : DiscreteEventPriority;
  if (m.t === "rows" && !node.props.onRows && !node.props.onRange) {
    // Nobody renders rows for this list: answer so the frame stops waiting.
    answering = Math.max(answering ?? 0, m.req);
    flush(true);
    return;
  }
  const t0 = performance.now();
  try {
    switch (m.t) {
      case "press": p.onPress?.({ type: "press", target: node, shift: !!m.shift, cmd: !!m.cmd, alt: !!m.alt, count: m.count ?? 1, isByArrow: !!m.arrow, isActivating: !!m.activating }); break;
      case "dpress": p.onDoublePress?.({ type: "dpress", target: node }); break;
      case "action": p.accessibleActions?.[m.n]?.onInvoke(); break;
      case "longpress": p.onLongPress?.({ type: "press", target: node, shift: !!m.shift, cmd: !!m.cmd, alt: !!m.alt, count: 1, isByArrow: false, isActivating: !!m.activating }); break;
      case "input":
        node.nativeValue = m.v;
        node.seq = m.seq;
        try {
          p.onChangeText?.(m.v);
          p.onChange?.({ type: "change", target: { value: m.v }, nativeEvent: { text: m.v } });
        } finally {
          // Also after a handler that threw, which refuses the edit as much as one that keeps the
          // value does.
          if (p.value !== undefined) {
            pendingInputs.add(node);
            setTimeout(() => {
              // A controlled field whose value did not follow the edit (the app rejected it) is
              // reset to the app's value, as React DOM does.
              for (const n of pendingInputs) syncInput(n, n.props.value);
              pendingInputs.clear();
              flush();
            }, 0);
          }
        }
        break;
      case "password": if (node.passwordField) hearPassword(node.passwordField, m); break;
      case "submit": p.onSubmit?.(m.v); p.onSubmitEditing?.({ nativeEvent: { text: m.v } }); break;
      case "focus":
        if (m.on) focused.add(node);
        else focused.delete(node);
        (m.on ? p.onFocus : p.onBlur)?.({ type: m.on ? "focus" : "blur", target: node, isFromKeyboard: !!m.keyboard }); break;
      case "focuswithin": p.onFocusWithin?.(m.on); break;
      case "selection": p.onSelectionChange?.({ start: m.start, end: m.end }); break;
      case "hover": p.onHoverChange?.(m.on); (m.on ? p.onHoverIn : p.onHoverOut)?.(); break;
      case "size": sizeTold(node, { width: m.w, height: m.h }); break;
      case "scroll": p.onScroll?.({ x: m.x, y: m.y }); break;
      case "texttop": p.onTextTopChange?.(m.top); break;
      case "dismiss": p.onDismiss?.(); break;
      case "load": p.onLoad?.({ width: m.width, height: m.height }); break;
      case "loadfailed": p.onLoadFailed?.({ kind: m.kind, detail: m.detail }); break;
      case "context": p.onContextMenu?.({ x: m.x, y: m.y }); break;
      case "drag_over": p.onDragOver?.(m.is_over); break;
      case "offer_start":
        offerEnds.set(m.drag, p.onOfferEnd);
        p.onOfferStart?.({ files: m.files, text: m.text }, m.drag);
        break;
      case "drop": p.onDrop?.({ files: m.files && sentPaths(m.files), text: m.text }); break;
      case "adjust": p.onAdjust?.({ step: m.step, limit: m.limit, value: m.value }); break;
      case "pointer": p.onPointerMove?.({ x: m.x, y: m.y }); break;
      case "altkey": p.onAltKey?.(!!m.held); break;
      case "swipe": p.onSwipe?.({ phase: m.phase, dx: m.dx, w: m.w }); break;
      case "track":
        p.onTrack?.({ phase: m.phase, x: m.x, y: m.y, w: m.w, h: m.h, dx: m.dx ?? 0, dy: m.dy ?? 0, canceled: !!m.canceled, shift: !!m.shift, cmd: !!m.cmd, isActivating: !!m.activating });
        answerInput(m);
        break;
      case "drag":
        p.onDrag?.({ phase: m.phase, placed: m.placed, room: m.room, isCanceled: !!m.canceled });
        answerInput(m);
        break;
      case "reorder":
        p.onReorder?.(m.key, m.before ?? null);
        answerInput(m);
        break;
      case "row": p.onRowAction?.(m.key, m.action, { shift: !!m.shift, cmd: !!m.cmd, alt: !!m.alt, count: m.count ?? 1, isActivating: !!m.activating }, m.at && { x: m.at[0], y: m.at[1] }); break;
      case "range":
        if (tracing) tracer().ranges.push([m.first, m.last, wall()]);
        instantly(() => p.onRange?.(m.first, m.last, m.columns ?? 1));
        break;
      case "rows": {
        // A frame is waiting for these rows: render them now, synchronously and without
        // motion, ahead of anything scheduled, and answer even if nothing changed (the rows
        // may be in a batch in flight).
        if (tracing) tracer().rows.push([m.req, m.first, m.last, wall()]);
        answering = Math.max(answering ?? 0, m.req);
        instantly(() => (p.onRows ?? p.onRange)?.(m.first, m.last));
        flush(true);
        break;
      }
      case "zoomed": p.onZoomSettled?.({ zoom: m.zoom, scale: m.scale, visible: m.visible, center: m.center }); break;
      case "moved": p.onZoomMoved?.(m.visible); break;
      case "back_swipe": p.onBackSwipe?.({ phase: m.phase, x: m.x, y: m.y, speed: m.speed }); break;
      case "zoom": p.onZoom?.({ scale: m.scale, x: m.x, y: m.y, phase: m.phase, wheel: !!m.wheel }); break;
      case "keydown": p.onKeyDown?.({ key: m.key, shift: !!m.shift, cmd: !!m.cmd, alt: !!m.alt, ctrl: !!m.ctrl, repeat: !!m.repeat, target: node }); break;
    }
  } catch (e) {
    log("[react] handler error", (e as Error)?.stack ?? e);
  } finally {
    currentPriority = prev;
    const dt = performance.now() - t0;
    if (timingInputs() && (m.t === "press" || m.t === "keydown")) tracer().event = { t: m.t, at: performance.timeOrigin + t0, handlerEnd: wall() };
    stats.events++;
    stats.handlerMs += dt;
    stats.lastHandlerMs = dt;
  }
}

// ------------------------------------------------------------------ host config

// ------------------------------------------------------------------ an image's bytes

// An image's bytes cross to the native module once, beside the batches (`putBytes`), and are
// named by a number in its `image` prop; they are dropped once no element uses them and the batch
// that stopped using them has gone (docs/images.md).
const bytesHeld = new WeakMap<Uint8Array, { id: number; refs: number }>();
let bytesToDrop: number[] = [];

function bytesOf(p: Props): Uint8Array | undefined {
  const b = p.image?.source?.bytes;
  return b instanceof Uint8Array ? b : undefined;
}

function holdBytes(b: Uint8Array | undefined) {
  if (!b) return;
  let e = bytesHeld.get(b);
  if (!e) {
    e = { id: thread.nextBytes++, refs: 0 };
    bytesHeld.set(b, e);
    host.putBytes?.(e.id, b);
  }
  e.refs++;
}

function releaseBytes(b: Uint8Array | undefined) {
  const e = b && bytesHeld.get(b);
  if (!e || --e.refs > 0) return;
  bytesHeld.delete(b);
  bytesToDrop.push(e.id);
}

/** Only where no batch is still to go: it may name them. */
function dropBytes() {
  for (const id of bytesToDrop) host.dropBytes?.(id);
  bytesToDrop = [];
}

/** A place as the core reads it: one key says which kind it is (crates/core/src/props.rs). */
function wirePlace(place: ScrollPlace) {
  return typeof place === "object" && "top" in place ? { top: { key: place.top, inset: place.inset } } : place;
}

function wireImage(image: Props): Props {
  const b = image.source?.bytes;
  // Decoded pixels say their own number, 0 when they are released (decodedImage.ts).
  if (typeof image.source?.pixels === "object") return { ...image, source: image.source.pixels.toJSON() ?? { pixels: 0 } };
  if (!(b instanceof Uint8Array)) return image;
  return { ...image, source: { bytes: bytesHeld.get(b)?.id ?? 0 } };
}

/** An element of a render that React may still give up: a boundary that waits, a transition that a
 *  press interrupts, an error that is caught. React never says so (T736), so until the commit
 *  (`send`) nothing but React holds it: not `nodes`, not the host, not a picture's bytes. */
function create(type: string, props: Props): HostNode {
  if (!KINDS[type]) throw new Error(`<${type}> is not an element of ours (use view, text, input, scroll, vlist, tlist or icon)`);
  const node = new HostNode(thread.nextId++, type, props);
  node.wire = toWire(type, props, true);
  return node;
}

/** The fields of a row's record that its template draws as icons. */
function iconFields(row: TNodeWire, found = new Set<string>()): Set<string> {
  const glyph = row.bind?.glyph as { readonly f?: string } | undefined;
  if (glyph?.f) found.add(glyph.f);
  for (const child of row.children ?? []) iconFields(child, found);
  return found;
}

/** Records as they are sent: the drawing in each of `fields` as the shared id of an icon's glyph
 *  (above), so that a folder of thousands of files sends its few drawings once each. */
function withSharedIcons(records: readonly unknown[], fields: ReadonlySet<string>): readonly unknown[] {
  if (!isSharing || !fields.size) return records;
  return records.map((record) => {
    const sent = { ...(record as Record<string, unknown>) };
    for (const f of fields) {
      const drawing = sent[f];
      if (typeof drawing === "object" && drawing) sent[f] = { gls: glyphId(drawing) };
    }
    return sent;
  });
}

/** Makes an element and what is in it known, here and to the host, the first time a commit names
 *  it: where it is placed, or hidden (React hides before it places what is around). */
function send(n: Instance) {
  if (n.isSent) return;
  n.isSent = true;
  if (n instanceof HostText) {
    ops.push(["c", n.id, "raw", { text: n.text }]);
    return;
  }
  const { id, type, props, wire, firstChildren } = n;
  for (const child of firstChildren) send(child);
  nodes.set(id, n);
  stats.nodes = nodes.size;
  if (props.draggable) handles.set(n, undefined);
  if (type === "image" && props.image) {
    holdBytes(bytesOf(props));
    wire.image = wireImage(props.image); // its bytes have their number only now
  }
  if (type === "window" && isSizeAsked && ![...nodes.values()].some((other) => other.type === "window" && other !== n)) askedSizes.add(n);
  n.wire = withAskedSize(n, wire);
  ops.push(["c", id, KINDS[type], n.wire]);
  if (type === "input") {
    syncPassword(n, props.password);
    n.nativeValue = n.passwordField ? "" : (props.value ?? props.defaultValue ?? "");
    if (n.nativeValue) ops.push(["v", id, n.nativeValue, 0]);
  }
  if (type === "tlist") syncRecords(n, [], props.items ?? []);
  for (const child of firstChildren) ops.push(["a", id, child.id, 0]);
  n.firstChildren = [];
}

/** A template list's records go as a splice of what changed, compared by identity (rows of a
 *  live query keep theirs while unchanged), never as a prop. */
function syncRecords(node: HostNode, prev: readonly unknown[], next: readonly unknown[]) {
  if (prev === next) return;
  let a = 0;
  const n = Math.min(prev.length, next.length);
  while (a < n && prev[a] === next[a]) a++;
  let b = 0;
  while (b < n - a && prev[prev.length - 1 - b] === next[next.length - 1 - b]) b++;
  if (a === prev.length && a === next.length) return;
  const changed = next.slice(a, next.length - b);
  const template: TNodeWire | undefined = node.props.template;
  ops.push(["rd", node.id, a, prev.length - a - b, template ? withSharedIcons(changed, iconFields(template)) : changed]);
}

// ------------------------------------------------------------------ what drags an element
// A `draggable` element names its handle by ref, and a ref is filled only once React has committed:
// so the handle's prop (`handle_of`, the element it drags) is sent from here, by the batch of the
// commit that filled the ref.

/** Each `draggable` element, with the handle the host was told. */
const handles = new Map<HostNode, HostNode | undefined>();

/** Whether the host has the node still: React forgets a removed subtree's nodes after the commit
 *  that removed it, all but the subtree's root, which goes at once. */
function isMounted(n: HostNode) {
  for (let a: HostNode | null = n; a; a = a.parent) if (!nodes.has(a.id)) return false;
  return true;
}

function syncHandles() {
  const added: [handle: HostNode, dragged: HostNode][] = [];
  for (const [node, told] of handles) {
    const spec = isMounted(node) ? node.props.draggable : undefined;
    const handle: HostNode | undefined = spec && (spec.handle ? spec.handle.current ?? undefined : node);
    if (handle !== told) {
      if (told && isMounted(told)) ops.push(["u", told.id, { handle_of: null }]);
      if (handle) added.push([handle, node]);
    }
    if (spec) handles.set(node, handle);
    else handles.delete(node);
  }
  // After every handle let go of, so that two elements can exchange theirs.
  for (const [handle, dragged] of added) ops.push(["u", handle.id, { handle_of: dragged.id }]);
}

// ------------------------------------------------------------------ the sizes that are followed
// An element whose size a component follows (viewSize.ts) is named by ref too: the host is told to
// tell its size (`follows_size`) by the batch of the commit that filled the ref.

/** An element's laid-out size, in points. */
export interface ViewSize {
  readonly width: number;
  readonly height: number;
}

interface FollowedSize {
  /** The last one the host told. */
  size: ViewSize | undefined;
  readonly listeners: Set<() => void>;
  /** The host was told to tell it. */
  isTold: boolean;
}
const followedSizes = new WeakMap<HostNode, FollowedSize>();
/** Those whose listeners changed since the last batch. */
const sizesToSync = new Set<HostNode>();

/** The last size told of `node`, while it is or was followed. */
export const sizeOf = (node: HostNode): ViewSize | undefined => followedSizes.get(node)?.size;

/** Calls `listener` when a new size of `node` is told; returns the function that stops it. */
export function followSize(node: HostNode, listener: () => void): () => void {
  let followed = followedSizes.get(node);
  if (!followed) followedSizes.set(node, (followed = { size: undefined, listeners: new Set(), isTold: false }));
  const { listeners } = followed;
  const changed = () => {
    sizesToSync.add(node);
    scheduleFlush();
  };
  listeners.add(listener);
  changed();
  return () => {
    listeners.delete(listener);
    changed();
  };
}

function syncSizes() {
  for (const node of sizesToSync) {
    const followed = followedSizes.get(node)!;
    const isFollowed = followed.listeners.size > 0;
    if (isFollowed === followed.isTold || !isMounted(node)) continue;
    followed.isTold = isFollowed;
    ops.push(["u", node.id, { follows_size: isFollowed || null }]);
  }
  sizesToSync.clear();
}

function sizeTold(node: HostNode, size: ViewSize) {
  const followed = followedSizes.get(node);
  if (!followed) return;
  followed.size = size;
  for (const listener of [...followed.listeners]) listener();
}

/** The host nodes that events can reach, by id; `stats.nodes` is their count (T541). */
function forget(n: Instance) {
  if (n instanceof HostNode) nodes.delete(n.id);
  stats.nodes = nodes.size;
  // The collection at rest found nodes left at its time (isAtRest): no commit may follow this.
  if (nodes.size === 0) armRelease();
}

/** `node` shows the recovery key of `props`, in place of the one it had. */
function holdKey(node: HostNode, props: Props) {
  const release = node.releaseKey;
  node.releaseKey = (props.recoveryKey as RecoveryKey | undefined)?.hold();
  release?.();
}

/** What React's reconciler asks of a renderer. A function it calls and this does not have ends the
 *  app at that commit (T733): test/host-config.test.mjs holds this to the installed version's list. */
export const hostConfig: any = {
  rendererPackageName: "@rouge-kit/react",
  rendererVersion: "0.0.0",
  extraDevToolsConfig: null,
  supportsMutation: true,
  supportsPersistence: false,
  supportsHydration: false,
  supportsMicrotasks: true,
  scheduleMicrotask: queueMicrotask,
  scheduleTimeout: setTimeout,
  cancelTimeout: clearTimeout,
  noTimeout: -1,
  isPrimaryRenderer: true,
  warnsIfNotActing: false,

  createInstance: (type: string, props: Props) => create(type, props),
  createTextInstance: (text: string) => new HostText(thread.nextId++, text),
  appendInitialChild(parent: HostNode, child: Instance) {
    if (child instanceof HostNode) child.parent = parent;
    parent.firstChildren.push(child);
  },
  finalizeInitialChildren: (_node: Instance, type: string, props: Props) => type === "text" && props.recoveryKey !== undefined,
  commitMount: (node: HostNode, _type: string, props: Props) => holdKey(node, props),
  shouldSetTextContent: (type: string, props: Props) => type === "text" && isTextContent(props.children),
  getRootHostContext: () => ({}),
  getChildHostContext: (ctx: object) => ctx,
  getPublicInstance: (i: Instance) => i,
  prepareForCommit: () => {
    commitBegins();
    commitStart = performance.now();
    stats.lastCommitAt = commitStart;
    if (trace) trace.commitStart = performance.timeOrigin + commitStart;
    // React has rendered the drag input's update and starts committing it.
    if (answeredInput && answeredInput.committing === undefined) answeredInput.committing = clock();
    return null;
  },
  resetAfterCommit: () => {
    scheduleFlush();
    for (const f of thread.afterCommit.splice(0)) queueMicrotask(f);
    thread.hasCommitted = true;
    // After the commit's layout effects: a `<Window>` of this commit has claimed the close, or
    // none has and the wait ends.
    if (thread.closeHold === "commit") queueMicrotask(() => thread.closeHold === "commit" && endCloseHold(false));
    const dt = performance.now() - commitStart;
    stats.commitPhaseMs += dt;
    stats.lastCommitPhaseMs = dt;
  },
  preparePortalMount: () => {},
  clearContainer: () => {},
  appendChild(parent: HostNode, child: Instance) {
    if (child instanceof HostNode) child.parent = parent;
    send(child);
    ops.push(["a", parent.id, child.id, 0]);
  },
  appendChildToContainer(_c: unknown, child: Instance) {
    addLoose(child);
    send(child);
    ops.push(["a", 0, child.id, 0]);
  },
  insertBefore(parent: HostNode, child: Instance, before: Instance) {
    if (child instanceof HostNode) child.parent = parent;
    send(child);
    ops.push(["a", parent.id, child.id, before.id]);
  },
  insertInContainerBefore(_c: unknown, child: Instance, before: Instance) {
    addLoose(child);
    send(child);
    ops.push(["a", 0, child.id, before.id]);
  },
  removeChild(parent: HostNode, child: Instance) {
    forget(child);
    ops.push(["d", parent.id, child.id]);
  },
  removeChildFromContainer(_c: unknown, child: Instance) {
    loose.delete(child.id);
    forget(child);
    ops.push(["d", 0, child.id]);
  },
  // React calls this, after the commit, for every host node of a removed subtree, its root and
  // each descendant (react-reconciler 0.34: detachFiberAfterEffects, for each host component of
  // the deleted tree); removeChild sees only the root. So each is forgotten here, or a removed
  // window's descendants would stay reachable with their props (T541). It calls twice for a node
  // that rendered more than once, for each of the two fibers that share it: what the node held is
  // given up once, or a picture's bytes would go while another element shows them (T102).
  detachDeletedInstance(node: Instance) {
    if (!(node instanceof HostNode) || node.isGone) return;
    node.isGone = true;
    focused.delete(node);
    forget(node);
    if (node.type === "image") releaseBytes(bytesOf(node.props));
    if (node.passwordField) leavePasswordField(node.passwordField);
    // What showed a recovery key has left the tree.
    node.releaseKey?.();
    // As a rule its batch has gone, and an app whose last window has closed sends no other (T811).
    if (!flushQueued) dropBytes();
  },
  resetTextContent: () => {},
  commitTextUpdate(node: HostText, _old: string, text: string) {
    node.text = text;
    ops.push(["t", node.id, text]);
  },
  commitUpdate(node: HostNode, type: string, prev: Props, next: Props) {
    if (type === "image") holdBytes(bytesOf(next));
    if (type === "text" && prev.recoveryKey !== next.recoveryKey) holdKey(node, next);
    const wire = withAskedSize(node, toWire(type, next, true));
    const patch = diffWire(node.wire, wire);
    node.wire = wire;
    const prevItems = node.props.items;
    const prevImage = node.props.image;
    node.props = next;
    if (next.draggable && !handles.has(node)) handles.set(node, undefined);
    if (patch) ops.push(["u", node.id, patch]);
    if (type === "tlist") syncRecords(node, prevItems ?? [], next.items ?? []);
    if (type === "input") {
      syncPassword(node, next.password);
      syncInput(node, next.value);
    }
    if (type === "image") releaseBytes(bytesOf({ image: prevImage }));
  },
  hideInstance(node: HostNode) {
    send(node);
    ops.push(["u", node.id, { style: { ...(node.wire.style ?? {}), hidden: true } }]);
  },
  unhideInstance(node: HostNode) {
    ops.push(["u", node.id, { style: node.wire.style ?? null }]);
  },
  hideTextInstance(node: HostText) {
    send(node);
    ops.push(["t", node.id, ""]);
  },
  unhideTextInstance(node: HostText, text: string) {
    ops.push(["t", node.id, text]);
  },
  setCurrentUpdatePriority: (p: number) => { currentPriority = p; },
  getCurrentUpdatePriority: () => currentPriority,
  resolveUpdatePriority: () => (currentPriority !== NoEventPriority ? currentPriority : DefaultEventPriority),
  resolveEventType: () => null,
  resolveEventTimeStamp: () => -1.1,
  shouldAttemptEagerTransition: () => false,
  trackSchedulerEvent: () => {},
  requestPostPaintCallback: () => {},
  getInstanceFromNode: () => null,
  beforeActiveInstanceBlur: () => {},
  afterActiveInstanceBlur: () => {},
  prepareScopeUpdate: () => {},
  getInstanceFromScope: () => null,
  maySuspendCommit: () => false,
  maySuspendCommitOnUpdate: () => false,
  maySuspendCommitInSyncRender: () => false,
  preloadInstance: () => true,
  startSuspendingCommit: () => {},
  suspendInstance: () => {},
  waitForCommitToBeReady: () => null,
  getSuspendedCommitReason: () => null,

  // View transitions. React asks the first of these at every commit of a transition and of a
  // Suspense boundary's data. The others are for a `<ViewTransition>`: here it draws its children
  // and animates nothing (motion is the elements' classes, docs/motion.md), so the commit's steps
  // run at once, but the one that measures for the animation; the passive effects come after, as
  // at any commit. Its onEnter, onUpdate and the like are not called.
  suspendOnActiveViewTransition: () => {},
  startViewTransition(_state: unknown, _root: unknown, _types: unknown, mutate: () => void, layout: () => void, _measure: () => void, finish: () => void) {
    mutate();
    layout();
    finish();
    return null;
  },
  stopViewTransition: () => {},
  addViewTransitionFinishedListener: () => {},
  createViewTransitionInstance: (name: string) => ({ name }),
  applyViewTransitionName: () => {},
  restoreViewTransitionName: () => {},
  cancelViewTransitionName: () => {},
  cancelRootViewTransitionName: () => {},
  restoreRootViewTransitionName: () => {},
  measureInstance: () => null,
  measureClonedInstance: () => null,
  wasInstanceInViewport: () => true,
  hasInstanceChanged: () => false,
  hasInstanceAffectedParent: () => false,

  // A ref on a `<Fragment>` has nothing to name here: it stays null, said once.
  createFragmentInstance() {
    if (!saidFragmentRef) log("[react] a ref on a <Fragment> is not supported and stays null: put it on an element");
    saidFragmentRef = true;
    return null;
  },
  updateFragmentInstanceFiber: () => {},
  commitNewChildToFragmentInstance: () => {},
  deleteChildFromFragmentInstance: () => {},

  NotPendingTransition: null,
  HostTransitionContext: createContext(null),
  resetFormInstance: () => {},
  bindToConsole: (m: string, args: unknown[]) => Function.prototype.bind.call((console as any)[m], console, ...args),
};

const reconciler = (Reconciler as any)(hostConfig);

// ------------------------------------------------------------------ drawing everything again

/** The text engine's tag, and the words of a text field's own menu, which macOS shows and we do not
 *  draw: the same messages as the titles of the standard commands (packages/commands/src/standard.ts). */
function sendLanguage() {
  const words = {
    cut: t.string`Cut`, copy: t.string`Copy`, paste: t.string`Paste`,
    learnSpelling: t.string`Learn Spelling`, noGuesses: t.string`No Guesses Found`,
  };
  host.request(JSON.stringify({ op: "language", tag: textEngineTag(), words }));
}

/** Everything drawn follows a change of language, in one batch (T2957): after the turn that asked, so
 *  that two changes in one turn are one, and a change from a handler or an effect never renders inside
 *  a render. Once for each load of this module, which has its own @rouge-kit/intl. */
let isFollowing = false;
function followLanguage() {
  if (isFollowing) return;
  isFollowing = true;
  let isDue = false;
  onLanguageChange(() => {
    if (isDue) return;
    isDue = true;
    queueMicrotask(() => {
      isDue = false;
      sendLanguage();
      const app = thread.mounted;
      // An app that is down shows its error, which stays as it is.
      if (app && app.reconciler === reconciler && app.down === "no") redrawAll(app);
    });
  });
}

let redraws = 0;

/** The parts of React's own record of an element that drawing everything again touches. */
interface Fiber {
  memoizedProps: unknown;
  readonly child: Fiber | null;
  readonly sibling: Fiber | null;
}

/**
 * Renders every component again, at once and without motion, on the elements there are: what a
 * person typed, chose, focused and scrolled to stays, and so does each component's state. For a
 * change that no component asks React about, the language (T2957).
 *
 * React leaves out a part whose props are the ones it rendered with, `memo`'s by their fields. So
 * each element's record of those is replaced by a copy with one field more, which no part reads: then
 * every part is rendered. It is React's own record (`memoizedProps` of a fiber), so a new React is
 * held to this by test/live-language.test.mjs.
 */
function redrawAll(app: NonNullable<typeof thread.mounted>) {
  const redraw = ++redraws;
  const left: Fiber[] = [(app.root as { current: Fiber }).current];
  for (let fiber = left.pop(); fiber; fiber = left.pop()) {
    const props = fiber.memoizedProps;
    if (Array.isArray(props)) fiber.memoizedProps = [...props];
    else if (typeof props === "object" && props !== null) fiber.memoizedProps = { ...props, kitRedraw: redraw };
    if (fiber.child) left.push(fiber.child);
    if (fiber.sibling) left.push(fiber.sibling);
  }
  // The root leaves out an element that is the very one it has: a copy.
  const element = app.element;
  instantly(() => reconciler.updateContainer(isValidElement(element) ? cloneElement(element) : element, app.root, null, null));
}

// ------------------------------------------------------------------ public API

/** Render into the window (from the JavaScript thread). Re-rendering reuses the root. */
export function render(element: ReactNode) {
  host = loadHost();
  if (!thread.connected) {
    thread.connected = true;
    useSyncConsole();
    reportThreadEnd();
    // Events go to the load of this module that holds the window (the thread's, above).
    host.connect((json) => thread.dispatch?.(json));
  // A change that came before anything listened was not told.
  commandLogoChanged();
    // The text engine draws in the app's language (D217): Han's regional forms and the font a
    // script falls back to follow it. Sent before the first commit, and again with each change.
    sendLanguage();
    // Report when React's first tree is on screen (launch time comes from the launcher).
    const launched = Number(process.env.KIT_LAUNCHED_AT ?? 0);
    notifyOnNextCommit().then(({ ms }) => {
      thread.hasDrawn = true;
      const cpu = process.cpuUsage();
      log(JSON.stringify({ event: "first-frame", ms: Math.round(ms), sinceLaunchMs: launched ? Math.round(ms - launched) : null, processCpuMs: Math.round((cpu.user + cpu.system) / 1000) }));
    });
  }
  const before = thread.mounted;
  if (before && before.reconciler !== reconciler) {
    // This module was loaded again (dev mode's program reload): the earlier load takes its tree
    // down, and this one mounts the app from nothing, with ids the host has never held.
    thread.mounted = undefined;
    before.unmount();
    log(JSON.stringify({ event: "remount", reason: "the renderer was loaded again (a program reload)" }));
  }
  if (!thread.mounted) {
    thread.dispatch = dispatch;
    followLanguage();
    reconciler.injectIntoDevTools();
    const root = reconciler.createContainer({ id: 0 }, ConcurrentRoot, null, false, null, "",
      onUncaught, (e: unknown) => log("caught", e), (e: unknown) => log("recoverable", e), null);
    const unmount = () => {
      reconciler.updateContainerSync(null, root, null, null);
      reconciler.flushSyncWork();
      flush();
    };
    thread.mounted = {
      reconciler, root, element, unmount, down: "no", hasRetried: false,
      remount(why) {
        log(JSON.stringify({ event: "remount", reason: why }));
        unmount();
        instantly(() => reconciler.updateContainer(this.element, root, null, null));
      },
      reloading() {
        this.hasRetried = false;
        // A recovery key asked for by the code that is going is wiped.
        forgetRecoveryKeys();
        return () => {
          if (this.down !== "no") retry(this);
        };
      },
    };
  }
  thread.mounted.element = element;
  reconciler.updateContainer(element, thread.mounted.root, null, null);
}

// ------------------------------------------------------------------ out of step
// The host reports a node this renderer named and it does not hold (`unknown node`, `unknown
// parent`, `unknown child`): the two no longer agree on the tree, and every later batch is
// suspect. With the ids the thread's (above) nothing known reaches this (the program reload of
// T278 did). Each such report is counted (`stats.hostFaults`) and logged (`handle`). In dev mode
// (the dev worker sets `__kitDevMode`) the app is then mounted again from nothing, once: its tree
// taken down and mounted anew, with new ids, logged as {"event":"remount"}. A report again within
// 10 s of a remount is left as it is, logged once ({"event":"host-fault"}): a remount that does
// not cure it would loop. A built app only logs: mounting it again would lose what its user has
// in hand (a half-typed field, a scroll position, a selection), for a tree that may be mostly
// right.
const OUT_OF_STEP = /unknown (node|parent|child) \d+/;
let remountQueued = false;
let lastRemount = -Infinity;
let gaveUp = false;
function outOfStep(message: string) {
  stats.hostFaults++;
  if (!(globalThis as any).__kitDevMode || remountQueued) return;
  if (performance.now() - lastRemount < 10000) {
    if (!gaveUp) log(JSON.stringify({ event: "host-fault", remount: false, reason: "again within 10 s of a remount", message }));
    gaveUp = true;
    return;
  }
  // The reports of one batch come together: one remount for all of them, once they are in.
  remountQueued = true;
  setTimeout(() => {
    remountQueued = false;
    lastRemount = performance.now();
    gaveUp = false;
    thread.mounted?.remount(`the host and the renderer disagree on the tree (${message})`);
  }, 100);
}

// ------------------------------------------------------------------ an error nothing caught
// React takes the whole tree down when no boundary caught an error of a render or an effect, and
// the window is blank. A built app only logs it where its window is on screen, for the person to
// close. Where none is, as when the first render throws, it would go on as a process that nobody
// sees: the native module ends it with status 1 and the error (appFailed, T306), unless it is a
// program that goes on after errors (errors.ts). In dev mode the window is never left
// so (T823): the app is mounted again from nothing, once, since what threw is often only a
// component that kept its state from before a hot reload under code that has other hooks; and if it
// throws again, the window shows the error (uncaught.ts) until the next hot reload, which mounts the
// app anew. Once for each reload, so that an app that throws at every mount is not mounted for ever.
function onUncaught(e: unknown) {
  log("uncaught", (e as Error)?.stack ?? e);
  // The program that draws the locked screen: it has nothing on the screen any more, and says that to
  // nobody. The compositor starts it again.
  if (shellLock() !== undefined) host.exitNow?.(1);
  const mounted = thread.mounted;
  if (!(globalThis as any).__kitDevMode) {
    if (!goesOnAfterErrors()) host.appFailed?.(String(e), thread.hasDrawn);
    return;
  }
  if (!mounted) return;
  mounted.down = "blank";
  // After React is done with the tree that it takes down; a reload may have come first.
  setTimeout(() => {
    if (thread.mounted !== mounted || mounted.down !== "blank") return;
    if (!mounted.hasRetried) return retry(mounted);
    mounted.down = "error";
    instantly(() => reconciler.updateContainer(uncaughtView(e), mounted.root, null, null));
  }, 0);
}
function retry(mounted: Mounted) {
  mounted.down = "no";
  mounted.hasRetried = true;
  mounted.remount("an error that nothing caught");
}

/**
 * A tree rendered once, apart from the window, for an off-screen picture (picture.ts): its
 * operations as one batch (the tree's top-level elements appended to the root of its own),
 * then unmounted. Rendered and committed synchronously; the window's pending operations are set
 * aside meanwhile and are not part of it. `scale`: the picture's, which its components read
 * (displayScale.ts). `isRead`: the batch is only read, never sent to the backend (the painter's
 * shadow reach): its styles and glyphs are inline, not shared ids.
 */
export function batchOf(element: ReactNode, options: { readonly scale?: number; readonly accent?: string; readonly isRead?: boolean } = {}): string {
  // Inside another root's render or commit (an effect), React defers this root's work, and the
  // batch would come out empty: a blank picture, silently. renderPicture waits for that itself.
  if (reconciler.isAlreadyRendering()) {
    throw new Error("a picture's tree cannot be rendered while React is rendering or committing (in a render or an effect): ask after it");
  }
  const kept = ops;
  const keptHandles = [...handles];
  ops = [];
  isSharing = !options.isRead;
  try {
    const root = reconciler.createContainer({ id: 0 }, 0 /* LegacyRoot */, null, false, null, "picture",
      (e: unknown) => log("picture uncaught", (e as Error)?.stack ?? e), (e: unknown) => log("picture caught", e), (e: unknown) => log("picture recoverable", e), null);
    const tree = createElement(PictureAccent.Provider, { value: options.accent }, element);
    reconciler.updateContainerSync(createElement(PictureScale.Provider, { value: options.scale }, tree), root, null, null);
    reconciler.flushSyncWork();
    const batch = JSON.stringify({ seq: 0, notify: false, animate: false, ops });
    // Unmounted at once: its effects' cleanups run, and its nodes are forgotten here; the
    // operations of the unmount go nowhere (the picture's tree lives only for its render).
    ops = [];
    reconciler.updateContainerSync(null, root, null, null);
    reconciler.flushSyncWork();
    return batch;
  } finally {
    ops = kept;
    // Nothing is dragged in a picture.
    handles.clear();
    for (const [node, handle] of keptHandles) handles.set(node, handle);
    isSharing = true;
  }
}

/**
 * The app's thread ending while the window is open is never silent (docs/threads.md, "Busy
 * state"). In the worker model the launcher's thread is held drawing, so its `worker.on("error")`
 * never runs: the error and the exit are written here, from the app's own thread, as it ends.
 * The window itself is drawn busy by the backend when the thread is gone; with no window open,
 * the backend ends the process.
 */
function reportThreadEnd() {
  if (!inWorker) return;
  (globalThis as any).__kitReportsAppErrors = true; // dev mode's own handler then stays quiet
  process.on("uncaughtExceptionMonitor", (e, origin) => {
    if (goesOnAfterErrors()) return; // the thread does not end, and errors.ts writes the error
    log(JSON.stringify({ event: "app-error", origin, error: String((e as Error)?.stack ?? e) }));
  });
  process.on("exit", (code) => {
    if (!thread.windowClosed) log(JSON.stringify({ event: "app-exit", code }));
  });
}

export function request<T = unknown>(req: object): T {
  return JSON.parse(loadHost().request(JSON.stringify(req)));
}

/** A menu the system shows (docs/protocol.md, "A menu shown by the system"): where it opens, an
 *  element's key or a point in window points, and its lines. */
export interface SystemMenu {
  readonly anchor?: string;
  readonly at?: readonly [number, number];
  readonly entries: readonly SystemMenuEntry[];
  /** A select's chosen value: its item opens over the element. */
  readonly selected?: string;
  /** The narrowest it and its submenus may be. An element's menu is at least as wide as it is. */
  readonly minWidth?: number;
  /** The space between the element and the menu below it. */
  readonly gap?: number;
  /** How the entries' icons are drawn: their size in points, their stroke in the icon's units. */
  readonly iconSize?: number;
  readonly iconStroke?: number;
}

export type SystemMenuEntry =
  | {
    readonly value: string; readonly label: string; readonly icon?: Glyph; readonly shortcut?: string;
    readonly isDisabled?: boolean; readonly isChecked?: boolean; readonly isDestructive?: boolean;
  }
  | { readonly label: string; readonly icon?: Glyph; readonly isDisabled?: boolean; readonly entries: readonly SystemMenuEntry[] }
  | { readonly separator: true }
  | { readonly group: string };

let hasSystemMenus: boolean | undefined;

/** Synchronous reads published by the main thread (no round trip through the event queue). */
export const native = {
  stats: () => request<Record<string, number>>({ op: "stats" }),
  /** The recent drags' delay from input to frame (docs/protocol.md, "Drag delay"). */
  drags: () => request<Record<string, unknown>>({ op: "drags" }),
  rect: (n: HostNode) => request<[number, number, number, number] | null>({ op: "rect", id: n.id }),
  /** The size of the window `n` is in, as last drawn; `null` before that. */
  windowSize: (n: HostNode): ViewSize | null => {
    let top = n;
    while (top.parent) top = top.parent;
    const isRoot = top.type === "window" || top.type === "shell_surface";
    const r = request<[number, number, number, number] | null>({ op: "rect", id: isRoot ? top.id : 0 });
    return r && { width: r[2], height: r[3] };
  },
  scroll: (n: HostNode) => request<[number, number] | null>({ op: "scroll", id: n.id }),
  /** The text inside `n` that is drawn cut under the point `at` (window points), as the last
   *  frame shows it: the whole of it and its rectangle (cutText.ts). For a pointer at rest. */
  cutText: (n: HostNode, at: readonly [number, number]) => askCutText(n.id, at),
  /** A text field's caret (`start` equal to `end`) or selection, as last drawn, in the offsets
   *  `initialSelection` takes, and its place in the window. The place is the last frame's: asked
   *  for in `onSelectionChange`, it is the one before the move. A field in a popup that is
   *  drawn in a surface of its own has no place yet: its `rect` is `null`. The whole answer is
   *  `null` for a secure field, and before the field is drawn. */
  caret: (n: HostNode) => request<TextCaret | null>({ op: "caret", id: n.id }),
  /** Inserts text at a field's caret, over its selection if it has one, with the keyboard or
   *  without, and leaves the caret after it. The person can undo it in one step. `onChangeText` and
   *  then `onSelectionChange` tell of it, as of typing. A one-line field takes a line break as a
   *  space. While an input method composes in the field, the text waits and goes in after what is
   *  composed. A disabled field and a secure one ignore it. */
  insertText: (n: HostNode, text: string) => { ops.push(["it", n.id, text]); scheduleFlush(); },
  /** Does an edit in a text field as the edit's key does there: Copy fills the clipboard, Paste
   *  reads it, Undo takes back a step. The field tells of it as of typing. One it can do nothing
   *  with changes nothing, and a disabled field ignores them all. */
  edit: (n: HostNode, edit: FieldEdit) => { ops.push(["ed", n.id, edit]); scheduleFlush(); },
  /** Puts plain text, or files, on the clipboard. It is for the answer to a press or a key: the
   *  system may refuse it at any other time. Resolves with whether it was taken, so that "Copied" is
   *  said only then. Files are whole paths; `text` goes beside them, their names when not given. It
   *  rejects for a mistake of the caller: no file, a path that is not absolute or holds a NUL, or more
   *  than 1 MiB of names or of text. */
  copy: (what: string | FilesCopy): Promise<boolean> => (typeof what === "string" ? askCopy(what) : askCopyFiles(what)),
  /** The files and the text on the clipboard. Only in the handler of a press, a key or a command,
   *  before anything is awaited: at any other time it rejects. Rejects with a `ClipboardError`,
   *  whose `reason` says why. */
  readClipboard: () => askReadClipboard(),
  value: (name: string) => request<number | null>({ op: "value", name }),
  /** Sets a shared value, the source of `bind`s: what is bound to it follows in the frame that
   *  draws this update, with no element rendered again (a table's column widths, bound by its
   *  rows). Called from a layout effect, it travels with the commit. */
  setValue: (name: string, value: number) => { ops.push(["sv", name, value]); scheduleFlush(); },
  focus: (n: HostNode) => { ops.push(["f", n.id]); scheduleFlush(); },
  scrollTo: (n: HostNode, x: number, y: number) => { ops.push(["s", n.id, x, y]); scheduleFlush(); },
  /** Shows a place in a list, a scroll area or a multi-line input: its start, its end, so many
   *  points from its start, or a template list's row by key (`ScrollPlace` says how each lands).
   *  Called from a layout effect, it travels with the commit that changed the rows. A row
   *  (`{ row }`, `{ visible }`) is brought into view with movement; a start, an end or an offset is
   *  there at once, in that frame. `isAnimated` says otherwise, but for `{ top }`, which always
   *  jumps. After a press or a key, and in a list that has just got its rows, all are at once
   *  (docs/scrolling.md, "Bringing into view"). */
  show: (n: HostNode, place: ScrollPlace, isAnimated?: boolean) => {
    ops.push(isAnimated === undefined ? ["sh", n.id, wirePlace(place)] : ["sh", n.id, wirePlace(place), isAnimated]);
    scheduleFlush();
  },
  /** Zooms a `zoomable` scroll area, about a place of it (its own points) or its middle. */
  zoomTo: (n: HostNode, zoom: ZoomOrWidth, about?: readonly [number, number]) => { ops.push(["zt", n.id, zoom, about ?? null]); scheduleFlush(); },
  /** Brings a point of a `zoomable` scroll area's content (its points at 100%) to the top of the
   *  area at the zoom it has, held within the edges; `x`, where given, to the left edge. */
  zoomMove: (n: HostNode, to: { readonly x?: number; readonly y: number }, isAnimated: boolean) => { ops.push(["zm", n.id, to.x ?? null, to.y, isAnimated]); scheduleFlush(); },
  /** Where a `zoomable` scroll area is going, or stands; `fit` is the scale that shows all of the
   *  content, and `commands` how many `zoomTo` it has carried out. `null` before it is drawn. */
  zoom: (n: HostNode) => request<ZoomTarget | null>({ op: "zoom", id: n.id }),
  /** Brings an element into view by the smallest move, both ways: in the nearest area around it
   *  that scrolls up and down and the nearest that scrolls sideways. No move if it is already
   *  fully visible. With movement (at once after a press or a key, in an area that is new, and
   *  under Reduce Motion): called from a layout effect, it travels with the commit that added the
   *  element. (A template list's row: `show`.) */
  reveal: (n: HostNode) => { ops.push(["rv", n.id]); scheduleFlush(); },
  /** Says words to a screen reader, in the window of this element, whether or not anything there has the
   *  focus. For a surface that never has the keyboard; elsewhere the focus and a live region say it. */
  say: (n: HostNode, words: string) => { ops.push(["sa", n.id, words]); scheduleFlush(); },
  /** Scrolls a scroll area on by itself at this many points a second (positive: further from its
   *  start) until it reaches that end or something else moves it; 0 stops it where it is. */
  fling: (n: HostNode, speed: number) => { ops.push(["fl", n.id, speed]); scheduleFlush(); },
  /** Gives the keyboard's focus to an element, or to the first thing inside it that can take it,
   *  and brings the element you name into view, as `reveal` does. Resolves to whether there was
   *  one: with none, neither the focus nor any scroll moves. The focus ring shows if the last
   *  input was the keyboard. Called from a layout effect, or in an input's handler beside the
   *  state change that adds the element (then name it by its ref object, which is read once that
   *  change is made), it all happens in the frame that draws the change. It is the app asking, so it
   *  takes the focus inside `ignoresAutoFocus` too (a canvas entry), where `shouldAutoFocus` does
   *  not: a component that calls it just because it appeared takes the canvas's keys. */
  focusFirst: (target: HostNode | RefObject<HostNode | null>): Promise<boolean> =>
    new Promise((answer) => { focusAsks.push({ target, answer }); scheduleFlush(); }),
  /** Where what has the keyboard's focus inside an element is, in the frame now on screen: all of
   *  it, and the part in view. `undefined` when nothing in the element has the focus, and where
   *  nothing is drawn at all: a component's test with no renderer. */
  focusPlace: (n: HostNode): Promise<FocusPlace | undefined> =>
    !host ? Promise.resolve(undefined) : new Promise((answer) => { focusPlaceAnswers.set(++lastAsk, answer); ops.push(["fp", n.id, lastAsk]); scheduleFlush(); }),
  /** Runs `run` once the next frame is drawn (`n`: any element of it), for what is to be seen
   *  before it is done: a menu's chosen row. A window that draws nothing waits 50 ms at most, and a
   *  press or a key that comes meanwhile is held until it is done (on macOS, where nothing is held,
   *  it finds it done). Called in the handler of a press or a key, what
   *  `run` does is still that input's. One waits at a time: a second runs the first at once. */
  afterDrawn: (n: HostNode, run: () => void) => {
    runWaiting();
    const input = currentInput();
    const mine = () => handling(input, () => {
      const prev = currentPriority;
      currentPriority = DiscreteEventPriority;
      try {
        run();
      } catch (e) {
        log("[react] handler error", (e as Error)?.stack ?? e);
      } finally {
        currentPriority = prev;
      }
      reconciler.flushSyncWork();
    });
    waiting = mine;
    const due = () => { if (waiting === mine) runWaiting(); };
    void native.focusPlace(n).then(due);
    setTimeout(due, DRAWN_WITHIN_MS);
  },
  /** Publishes the app's commands to the core (docs/commands.md): `read` is called when the
   *  batch is sent, and what it returns goes with it unless it is what was sent last. The
   *  inspect interface reports it (`{"op":"commands"}`). */
  publishCommands: (read: () => unknown, surface?: Surface) => { commandsSource.set(surface, read); scheduleFlush(); },
  /** Whether the system shows this app's menus, for the life of the process: on macOS it does
   *  (docs/proposals/system-menus.md). Asked while a component renders, so a tree with no
   *  window behind it (a test's renderer) is answered no, and loads nothing. */
  hasSystemMenus: () => thread.connected && (hasSystemMenus ??= !!request<boolean>({ op: "system-menus" })),
  /** Opens a menu the system shows. `onClose` is called once, when it is gone, with the chosen
   *  item's value or undefined; never after the function returned is called, which does not close
   *  the menu (nothing can but the person). `surface` (`SurfaceContext`) is the window it opens in. */
  openSystemMenu: (menu: SystemMenu, onClose: (value: string | undefined) => void, surface?: Surface) => {
    const id = thread.nextSystemMenu++;
    thread.systemMenus.set(id, onClose);
    request({ op: "system-menu", id, root: surface && elementOf(surface), ...menu });
    return () => { thread.systemMenus.delete(id); };
  },
};
