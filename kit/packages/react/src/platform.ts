// The runtime seam: the one module that knows which JavaScript runtime it runs on. The
// reconciler, the style runtime and the data layer only call these. Only Node is built and
// tested (D59); the Bun branches are the proof's and are kept, untested, so the seam stays real.
//
// Another runtime must provide (kit/README.md, "The runtime seam"):
//   1. loading the native module (or an equivalent binding to the same calls: runHere, run,
//      connect, apply, request, quit), and a way to run its event loop from inside the drawing
//      loop on the main thread (the default model, docs/threads.md), or a thread for
//      JavaScript other than the main thread (the worker model);
//   2. a synchronous SQLite with prepared statements (openSqlite);
//   3. a file watcher (watchFile) for writes to the database from other processes;
//   4. a synchronous write to stderr (log), because a worker's console may be relayed through
//      the blocked main thread;
//   5. queueMicrotask, setTimeout and performance.now (React's scheduler needs nothing else).
import { createRequire } from "node:module";
import { writeSync, watch } from "node:fs";
import { pathToFileURL } from "node:url";
import { isMainThread, workerData } from "node:worker_threads";
import { useSyncExternalStore } from "react";
import { addonPath } from "../node/addon.mjs"; // shared with the launcher

export { addonPath };
export { inputBegan, type InputBegan } from "./mayConfirm.ts";
export const isBun = typeof (globalThis as any).Bun !== "undefined";
/** The app runs in a worker thread (the default model, docs/threads.md). */
export const inWorker = !isMainThread;
export const runtimeName = isBun ? "bun" : "node";

/** What the native module answers about a file and the apps for it (`@rouge-kit/apps`, which gives
 *  each `kind` its own shape: only the fields that kind has are set). */
export interface AppsAnswer {
  readonly kind:
    | "apps" | "activated" | "started" | "delivered" | "canceled" | "needsChoice" | "noApp" | "fileMissing" | "fileUnreadable"
    | "appMissing" | "kindNotOpened" | "nameNotCarried" | "refused" | "noAnswer" | "startFailed" | "closedBeforeDelivery";
  readonly fileKind?: string;
  readonly app?: { readonly id: string; readonly name: string };
  readonly apps?: readonly { readonly id: string; readonly name: string }[];
  readonly defaultId?: string;
  readonly defaultFrom?: string;
  readonly reason?: string;
  /** The system's own number, positive. */
  readonly errno?: number;
  readonly isTimedOut?: boolean;
}

/** What the native module answers about a kind of file, or about all of them. */
export interface KindsAnswer {
  /** Then there are no kinds. */
  readonly unavailable?: "sandboxed" | "timedOut";
  readonly kinds: readonly KindAnswer[];
}

export interface KindAnswer {
  readonly group: "file" | "web" | "mail";
  readonly name?: string;
  /** Absent from older modules. */
  readonly nameLanguage?: string;
  readonly extensions: readonly string[];
  /** As for a file of the kind. */
  readonly found: AppsAnswer;
}

/** What became of an app that was to be saved as a kind's default. */
export interface SaveAnswer {
  readonly kind: "saved" | "failed" | "unknownKind" | "appUnavailable" | "choicesUnreadable" | "sandboxed" | "timedOut";
  /** Of the first two: the choices for other kinds changed meanwhile. */
  readonly didOthersChange?: boolean;
}

/** One request to open files, or to start an app, to give it up: what became of each, in their order. */
export interface NativeOpenRequest {
  giveUp(): AppsAnswer[];
  /** For a press taken earlier (`takePress`), not the one the app answers now. Before what opens. */
  press?(press: NativePress): void;
  /** No press goes with it, not even the one the app answers now. Before what opens. */
  withoutPress?(): void;
  /** Of an open: in a new window. Before what opens. */
  inNewWindow?(): void;
  /** Of a start: the app runs already. Before what starts. */
  runsAlready?(): void;
}

/** A press of the person's, taken to be handed on later. Opaque: it is only given back. */
export interface NativePress {
  readonly __press?: never;
}

/** Gives up the match it was passed to. */
export interface NativeMatchCancel {
  cancel(): void;
}

/** What a dialog knew of an item: its identity, or that nothing had its name, or neither. */
export interface NativeShown {
  readonly identity?: Uint8Array;
  readonly isMissing?: boolean;
}

/** A file the native module opened: closed by `close`, or when the object is collected. */
export interface NativeOpenedFile {
  /** -1 once `close` was called. */
  readonly fd: number;
  readonly facts: { dev: bigint; ino: bigint; size: bigint; mtimeNs: bigint; ctimeNs: bigint };
  close(): Promise<void>;
}

/** The items of one hold, held open (`@rouge-kit/fs`, `holdEntries`). */
export interface NativeHold {
  isAt(index: number, directory: number, name?: Uint8Array): Promise<{ kind: "same" | "other" | "missing" | "released" | "failed"; errno?: number }>;
  release(): Promise<void>;
}

/** What a running copy shares with the thread that shows it. One that is collected cancels its copy. */
export interface NativeCopyControl {
  cancel(): void;
  progress(): { phase: "preparing" | "copying" | "finalizing"; completedBytes: number; totalBytes: number };
}

export interface NativeCancel {
  cancel(): void;
}

/** Decoded pixels held in the native module until released or collected. */
export interface HeldPixels {
  /** Their number; 0 once released. */
  readonly id: number;
  release(): void;
}

/** A password's field: its node, and the password's own key, which the native part compares. */
export interface PasswordFieldName {
  readonly id: number;
  readonly key: number;
}

/** What came of a call that takes passwords (`@rouge-kit/react/password-call`): a connection, or why there
 *  is none. */
export interface PasswordCallAnswer {
  /** Open, with the call sent: the caller's to read and to close. */
  readonly connection?: number;
  /** `noPassword`: a field is empty or gone. `notSame`: it does not hold the same as those that repeat it,
   *  or it is a new password with none that does. */
  readonly reason?: "noPassword" | "notSame" | "tooLong" | "noConnection";
  /** Of `noConnection`: the system's own number, positive. */
  readonly errno?: number;
  /** Of a call that makes a recovery key: its one answer, read by the native part, with the key's number in
   *  the key's place. Empty: it is not known what was done. */
  readonly answer?: string;
}

/** What a running removal from the Trash shares with its app. */
export interface NativeRemoveControl {
  cancel(): void;
  progress(): { removed: number; listed: number };
}

export interface NativeHost {
  run(title: string, width: number, height: number, args: string[]): void;
  runOnThread(title: string, width: number, height: number, args: string[]): void;
  connect(onEvent: (json: string) => void): void;
  apply(batch: string): number;
  request(json: string): string;
  quit(): void;
  /** The logo key is Command here (absent from older modules). */
  isCommandLogo?(): boolean;
  /** Whether the other end of the socket `fd` is the image's app `app`, or, with none, the desktop
   *  (`./socket-peer`). */
  isSocketPeer?(fd: number, app?: string): boolean;
  keepCompositor?(): void;
  /** The accent in light, `#rrggbb`, the person's or ours (accent.ts; absent from older modules). */
  accent?(): string;
  /** The app has finished what it does on `closing` (closing.ts; absent from older modules). */
  closingDone?(): void;
  /** A write of a database begins or is over: a process that is ending waits for it (absent from
   *  older modules). */
  writing?(begins: boolean): void;
  /** An error that nothing caught took the app's whole tree down. Ends the process, saying `error`,
   *  when no window of the app is on screen; else returns (absent from older modules). */
  appFailed?(error: string, hasDrawn: boolean): void;
  /** Ends the process at once, from any thread, with nothing run after it. */
  exitNow?(status: number): void;
  /** Marks a descriptor close-on-exec; false when it is not open (absent from older modules). */
  closeOnExec?(fd: number): boolean;
  /** The app has reached the backend's `ping` numbered `seq` (absent from older modules). */
  pong?(seq: number): void;
  /** The backend's wall clock in milliseconds (absent from older modules). */
  now?(): number;
  /** Bytes an image element draws from, named by `id` in its `image` prop (docs/images.md). */
  putBytes?(id: number, data: Uint8Array): void;
  /** No element uses the bytes under `id` any more. */
  dropBytes?(id: number): void;
  /** Copies decoded pixels, checked, for an image element or a record to name; or why they are
   *  refused (decodedImage.ts; absent from older modules). */
  putPixels?(width: number, height: number, rgba: Uint8Array): HeldPixels | "corrupt" | "tooLarge";
  /** Draws one of the interface's own drawings, `side` pixels a side, and holds its pixels; it throws
   *  for anything else (ownSvg.ts; absent from older modules). */
  drawOwnSvg?(svg: string, side: number): HeldPixels;
  /** Renders a tree's batch off screen (docs/pictures.md; absent from older modules). */
  renderPicture?(spec: string, batch: string): Promise<{ width: number; height: number; pixels: Uint8Array }>;
  /** The desktop's painter (docs/painter.md; Linux, absent from older modules): serve a set, each
   *  event as JSON to `onEvent`; name another set; answer a piece with a batch and two numbers in
   *  points, or with the reason it cannot be painted. */
  painterServe?(set: string, onEvent: (json: string) => void, display?: number): void;
  painterSet?(set: string): void;
  painterAnswer?(serial: number, batch: string | undefined, a: number, b: number, reason: string | undefined): void;
  /** Opening files in other apps (`@rouge-kit/apps`; absent from older modules). A request is made for as
   *  many files as are then opened with it. One answer for each file, in their order. */
  OpenRequest?: new (files: number) => NativeOpenRequest;
  openFiles?(paths: Uint8Array[], appId: string | undefined, request: NativeOpenRequest): Promise<AppsAnswer[]>;
  appsForFiles?(paths: Uint8Array[]): Promise<AppsAnswer[]>;
  /** One kind, or none when the system has no such kind; null, every kind that an app opens. */
  appsForKinds?(kind: string | null): Promise<KindsAnswer>;
  /** Saves an installed app as the one that opens a kind: the person's choice. */
  saveDefaultApp?(kind: string, appId: string): Promise<SaveAnswer>;
  /** Opens Settings with a link to one of its pages. One answer; the request is made for one. */
  openSettings?(link: string, request: NativeOpenRequest): Promise<AppsAnswer[]>;
  /** Opens Settings at this app's own page, at a row of it (empty: none). In a sandbox too. One answer;
   *  the request is made for one. */
  openOwnSettings?(row: string, request: NativeOpenRequest): Promise<AppsAnswer[]>;
  /** Starts an app, or has the one that runs come forward. One answer; the request is made for one. */
  startApp?(appId: string, request: NativeOpenRequest): Promise<AppsAnswer[]>;
  askApp?(appId: string, action: string, request: NativeOpenRequest): Promise<AppsAnswer[]>;
  /** Takes the press that the app is answering, for a request's `press`. */
  takePress?(): NativePress;
  /** Matches `count` names, each ended by a zero byte, against a file dialog's filters, off this thread
   *  (`@rouge-kit/apps`; absent from older modules). `floor(filters / 8) + 1` bytes for each name, the lowest
   *  bit of a byte first: whether its kind is unknown, then whether it passes each filter. Null: given up. */
  matchFilters?(
    names: Uint8Array, count: number, filters: { kinds: string[]; patterns: string[] }[], cancel: NativeMatchCancel,
  ): Promise<Uint8Array | null>;
  MatchCancel?: new () => NativeMatchCancel;
  /** Other apps' Open and Save dialogs (`@rouge-kit/apps`, serveFileRequests.ts; absent from older modules). Each
   *  event is JSON. The number is to stop with; null when this process serves them already. */
  serveFileRequests?(serves: readonly string[], onEvent: (event: string) => void): number | null;
  stopFileRequests?(number: number): void;
  /** Answers the event `request`: the request as JSON, or null when it ended meanwhile. */
  takeFileRequest?(number: number, id: string): string | null;
  /** Answers the event `alive`. Without the lists: the app's code could not say. */
  listFileRequests?(number: number, question: number, ids?: readonly string[], areWaiting?: readonly boolean[]): void;
  /** A text says what was wrong with the answer. */
  settleFileRequest?(
    id: string, outcome: "chosen" | "canceled" | "failed", attempt?: number, filter?: number, access?: string,
  ): string | null;
  releaseChoice?(id: string): void;
  /** The desktop's folder dialog (`chooseFolder` and `folderChooser` of `@rouge-kit/system`; absent from older
   *  modules). A request is made for one call. `folder` is where it starts. */
  FolderRequest?: new () => { giveUp(): void };
  chooseFolder?(title: string, folder: Uint8Array | undefined, request: { giveUp(): void }): Promise<{ readonly kind: string; readonly folder?: Uint8Array }>;
  /** Whether such a dialog can be had, told once and again when that changes, until `stop`. */
  followFolderChooser?(onValue: (isAvailable: boolean) => void): { stop(): void };
  /** "Show in Files" (`@rouge-kit/apps`; absent from older modules): asking Files, with its answer in
   *  the package's words. The folder is from Home; the request is made for one. */
  showInFiles?(
    folder: Uint8Array, name: Uint8Array, folderIdentity: Uint8Array, itemIdentity: Uint8Array, request: NativeOpenRequest,
  ): Promise<{ readonly kind: string; readonly reason: string }>;
  /** Files' side of it. Each event is JSON. The number is to stop with; null when this process serves
   *  them already. */
  serveShowRequests?(onEvent: (event: string) => void): number | null;
  stopShowRequests?(number: number): void;
  /** Answers the event `request`, or null when it ended meanwhile. */
  takeShowRequest?(number: number, id: number): {
    readonly folder: Uint8Array;
    readonly name: Uint8Array;
    readonly folderIdentity: Uint8Array;
    readonly itemIdentity: Uint8Array;
  } | null;
  /** False, and nothing comes forward, once the request has ended. */
  comeForwardToShow?(id: number, window: string | undefined): boolean;
  answerShowRequest?(id: number, kind: string, reason: string): void;
  /** Looks at a choice again, off this thread, and holds it. `items` are places in `names`. `holds` and `places`
   *  are what the dialog holds open: the folder first, then the items. */
  pinChoice?(id: string, picked: {
    readonly folder: Uint8Array;
    readonly folderShown: NativeShown;
    readonly names: readonly Uint8Array[];
    readonly shown: readonly NativeShown[];
    readonly areFolders: boolean;
    readonly mayBeNew: boolean;
  }, holds: readonly (NativeHold | undefined)[], places: readonly number[]): Promise<{
    readonly kind: "pinned" | "changed" | "noAnswer" | "folderUnavailable" | "notAllowed" | "notReadable" | "superseded" | "nameRefused" | "noRoom" | "roomUnknown";
    readonly items?: readonly number[];
    readonly attempt?: number;
  }>;
  /** Renames an entry of an open directory only if its new name is free (`@rouge-kit/fs`; absent
   *  from older modules). `errno` is the system's own number, positive. */
  renameWithoutReplacing?(directory: number, from: Uint8Array, to: Uint8Array): Promise<
    | { kind: "renamed" | "exists" | "missing" | "unsupported" }
    | { kind: "invalidName"; name: "from" | "to"; reason?: "fileSystem" }
    | { kind: "failed"; errno: number; leftAs?: string }
  >;
  /** Moves an entry of an open directory to another only if its name is free there (`@rouge-kit/fs`;
   *  absent from older modules). `errno` is the system's own number, positive. */
  moveWithoutReplacing?(
    fromDirectory: number, from: Uint8Array, item: Uint8Array | undefined, toDirectory: number, to: Uint8Array, hold?: NativeHold, index?: number,
  ): Promise<
    | { kind: "moved" | "exists" | "missing" | "otherItem" | "otherVolume" | "intoItself" | "unsupported" }
    | { kind: "invalidName"; name: "from" | "to"; reason?: "fileSystem" }
    | { kind: "failed"; errno: number }
  >;
  /** Opens an entry of an open directory for reading only if it is a regular file (`@rouge-kit/fs`;
   *  absent from older modules). */
  openRegularFile?(directory: number, name: Uint8Array): Promise<
    | NativeOpenedFile
    | { kind: "notRegular" | "missing" | "invalidName" }
    | { kind: "failed"; errno: number }
  >;
  /** Makes a folder in an open directory only if its name is free, and opens it (`@rouge-kit/fs`; absent
   *  from older modules). `unproven`: made, but another item has the name (no `errno`), or it could not
   *  be opened. */
  createFolder?(directory: number, name: Uint8Array, mode: number): Promise<
    | NativeOpenedFile
    | { kind: "exists" | "unsupported" | "noSpace" }
    | { kind: "invalidName"; reason?: "fileSystem" }
    | { kind: "unproven"; errno?: number }
    | { kind: "failed"; errno: number }
  >;
  /** Opens a folder below an open directory, never outside it or on another mount (`@rouge-kit/fs`;
   *  absent from older modules). `errno` is the system's own number, positive. */
  openFolder?(directory: number, path: Uint8Array): Promise<
    | NativeOpenedFile
    | { kind: "missing" | "notFolder" | "outside" | "invalidName" }
    | { kind: "failed"; errno: number }
  >;
  /** The lasting identities of an open directory and of entries of it (`@rouge-kit/fs`; absent from
   *  older modules): `names` one after the other, each as long as its number in `lengths` says. The
   *  answers' form is read by the package's `identifyEntries.ts`. */
  identifyEntries?(directory: number, names: Uint8Array, lengths: Uint32Array): Promise<{
    kinds: Uint8Array;
    values: Int32Array;
    identities: Uint8Array;
  }>;
  /** Holds an open directory and entries of it (`@rouge-kit/fs`; absent from older modules), with
   *  `names` as for `identifyEntries`. `hold` has the items of the answers that hold one, in order. */
  holdEntries?(directory: number, names: Uint8Array, lengths: Uint32Array): Promise<{
    kinds: Uint8Array;
    values: Int32Array;
    hold: NativeHold;
  }>;
  /** Lets go of every item held on the volume of an open directory (`@rouge-kit/fs`; absent from older
   *  modules). A number is the system's `errno`: the volume could not be told. */
  releaseHeld?(directory: number): Promise<number | null>;
  /** Where entries of an open directory lead, and whether that is a folder inside another one
   *  (`@rouge-kit/fs`; absent from older modules). */
  linkedFolders?(directory: number, names: readonly Uint8Array[], within: number, cancel: NativeCancel): Promise<
    ({ kind: "folder"; path: Uint8Array[] } | { kind: "other" | "missing" | "unknown" | "invalidName" })[]
  >;
  NativeCancel?: new () => NativeCancel;
  /** Moves an entry of an open directory to an open Trash folder, with its record (`@rouge-kit/fs`;
   *  absent from older modules). */
  moveToTrash?(
    directory: number, name: Uint8Array, item: Uint8Array | undefined, trash: number, path: Uint8Array, deletedAt: string, hold?: NativeHold, index?: number,
  ): Promise<
    | { kind: "trashed"; trashName: Uint8Array }
    | { kind: "missing" | "otherItem" | "otherVolume" | "intoItself" | "unsupported" | "invalidName" | "noTrash" }
    | { kind: "failed"; errno: number }
  >;
  /** Moves an item of an open Trash folder to an open directory only if its name is free there
   *  (`@rouge-kit/fs`; absent from older modules). */
  putBack?(trash: number, name: Uint8Array, item: Uint8Array | undefined, toDirectory: number, to: Uint8Array, hold?: NativeHold, index?: number): Promise<
    | { kind: "restored"; isRecordLeft: boolean }
    | { kind: "exists" | "missing" | "otherItem" | "otherVolume" | "intoItself" | "unsupported" | "noTrash" }
    | { kind: "invalidName"; name: "from" | "to"; reason?: "fileSystem" }
    | { kind: "failed"; errno: number }
  >;
  /** Copies a regular file of an open directory to another only if its name is free there, on a
   *  thread of its own (`@rouge-kit/fs`; absent from older modules). `control` is a new one. */
  copyWithoutReplacing?(
    fromDirectory: number, from: Uint8Array, item: Uint8Array | undefined, toDirectory: number, to: Uint8Array, control: NativeCopyControl,
    hold?: NativeHold, index?: number,
  ): Promise<
    | { kind: "copied"; completedBytes: number; isShared: boolean; notKept: ("attributes" | "accessList")[] }
    | { kind: "exists"; incoming?: number; existing?: number }
    | { kind: "missing" | "notRegular" | "otherItem" | "sourceChanged" | "canceled" | "unsupported" | "noSpace" }
    | { kind: "invalidName"; name: "from" | "to"; reason?: "fileSystem" }
    | { kind: "failed"; side: "from" | "to"; errno: number }
  >;
  /** As `copyWithoutReplacing`, of the regular file open as the descriptor `file`
   *  (`@rouge-kit/fs`; absent from older modules). */
  copyOpenFileWithoutReplacing?(
    file: number, item: Uint8Array | undefined, toDirectory: number, to: Uint8Array, control: NativeCopyControl, hold?: NativeHold, index?: number,
  ): Promise<
    | { kind: "copied"; completedBytes: number; isShared: boolean; notKept: ("attributes" | "accessList")[] }
    | { kind: "exists"; incoming?: number; existing?: number }
    | { kind: "missing" | "notRegular" | "otherItem" | "sourceChanged" | "canceled" | "unsupported" | "noSpace" }
    | { kind: "invalidName"; name: "from" | "to"; reason?: "fileSystem" }
    | { kind: "failed"; side: "from" | "to"; errno: number }
  >;
  NativeCopyControl?: new () => NativeCopyControl;
  /** Gives an open folder the attributes, permissions and access lists of another, on Node's thread pool
   *  (`@rouge-kit/fs`; absent from older modules). `errno` is the system's own number, positive. */
  copyAttributes?(from: number, to: number): Promise<
    | { kind: "copied"; notKept: ("attributes" | "accessList")[] }
    | { kind: "failed"; side: "from" | "to"; errno: number }
  >;
  /** The record of an item of an open Trash folder (`@rouge-kit/fs`; absent from older modules). */
  readTrashRecord?(trash: number, name: Uint8Array): Promise<
    | { kind: "read"; path?: Uint8Array; deletedAt?: string; parent?: Uint8Array; item?: Uint8Array; isPartial?: boolean }
    | { kind: "missing" | "unreadable" | "invalidName" | "noTrash" }
    | { kind: "failed"; errno: number }
  >;
  /** Removes an item of an open Trash folder for good, only if it and its record are the ones with
   *  these identities, on a thread of its own (`@rouge-kit/fs`; absent from older modules). */
  removeFromTrash?(trash: number, name: Uint8Array, item: Uint8Array, record: Uint8Array | undefined, control: NativeRemoveControl): Promise<
    | { kind: "removed"; entries: number; isRecordLeft: boolean }
    | { kind: "missing" }
    | { kind: "changed" }
    | { kind: "partial"; removed: number; listed: number; isMarked: boolean; reason: "kept" | "otherVolume" }
    | { kind: "partial"; removed: number; listed: number; isMarked: boolean; reason: "failed"; errno: number }
    | { kind: "stopped"; removed: number; listed: number; isMarked: boolean }
    | { kind: "failed"; reason: "noTrash" | "invalidName" | "otherVolume" | "unsupported" | "tooMany" }
    | { kind: "failed"; reason: "system"; errno: number }
  >;
  NativeRemoveControl?: new () => NativeRemoveControl;
  /** Sends a call of the system's services that takes passwords, with what `fields` hold: of each password its
   *  field, and after it all that have to hold the same. `others` is a JSON object (D248; absent from older
   *  modules). */
  callWithPasswords?(method: string, others: string, fields: Readonly<Record<string, readonly PasswordFieldName[]>>, wait: number): Promise<PasswordCallAnswer>;
  /** Ends the wait of the call that was given `wait`, and its connection (absent from older modules). */
  cancelPasswordCall?(wait: number): void;
  /** Whether a frame has been drawn with recovery key `key` (absent from older modules). */
  recoveryKeyDrawn?(key: number): boolean;
  /** A number for a call that is about to be made with `callWithPasswords` (absent from older modules,
   *  which cannot make one that keeps a recovery key from the app). */
  passwordCallWait?(): number;
  /** Wipes recovery key `key`, or with none all of them (absent from older modules). */
  forgetRecoveryKey?(key?: number): void;
  /** Dev setting (T343): the English word list stands in for the dictionary where the platform's checker
   *  cannot be asked (macOS; absent from older modules). Set by the canvas only. */
  devAutocorrectStandIn?(on: boolean): void;
}

export function loadHost(): NativeHost {
  const g = globalThis as any;
  if (!g.__kitHost) g.__kitHost = createRequire(import.meta.url)(addonPath());
  return g.__kitHost;
}

/** A write of a database begins: a process that is told to end waits until the function this
 *  answers is called, which it must be however the write went (docs/app-structure.md, "When the
 *  process ends"). Where no module is loaded it loads none. */
export function writeBegins(): () => void {
  const host: NativeHost | undefined = (globalThis as any).__kitHost;
  host?.writing?.(true);
  return () => host?.writing?.(false);
}

/**
 * Whether the logo key is Command here, as on our desktop (docs/commands.md, "The platforms"): what
 * the native module says, which also told the renderer. The person may change it while the app
 * runs: follow it with `subscribeCommandLogo`. False where no module is loaded (a test under plain
 * Node), which it does not load.
 */
export function isCommandLogo(): boolean {
  return (globalThis as any).__kitHost?.isCommandLogo?.() === true;
}

const commandLogoListeners = new Set<() => void>();

/** Calls `listener` when `isCommandLogo` may have another answer; returns the unsubscriber. */
export function subscribeCommandLogo(listener: () => void): () => void {
  commandLogoListeners.add(listener);
  return () => commandLogoListeners.delete(listener);
}

export function commandLogoChanged(): void {
  for (const listener of [...commandLogoListeners]) listener();
}

/** `isCommandLogo`, and the caller is drawn again when it changes: for what shows a shortcut. */
export function useIsCommandLogo(): boolean {
  return useSyncExternalStore(subscribeCommandLogo, isCommandLogo);
}

/**
 * Whether this process was started with no window (`kit-react start --windowless`), for an app
 * that runs without one (docs/app-structure.md, "An app that runs without a window"): its first
 * tree then renders no `<Window>`, until something asks for one. False for every other start.
 */
export function isWindowlessStart(): boolean {
  return process.env.KIT_WINDOWLESS === "1";
}

/**
 * The descriptor of the compositor's feed to the shell's pieces (docs/shell-surfaces.md, "The
 * compositor's feed"), for an app that declares `readsShellFeed`; undefined otherwise, and
 * wherever there is no feed (another compositor, macOS, the canvas). The launcher takes it from
 * the environment in the main thread, marks it close-on-exec and removes the variable, so that no
 * child holds or names it; the app gets the number here, from the worker's start data or, where
 * the app runs in the main thread, from the launcher directly. Read it once, and keep what is
 * opened on it for the life of the process.
 */
export function shellFeed(): number | undefined {
  const given = isMainThread ? (globalThis as any).__kitShellFeed : (workerData as { shellFeed?: unknown } | null)?.shellFeed;
  return typeof given === "number" ? given : undefined;
}

/** The descriptor of the compositor's line to the piece that draws the locked screen (T2218), for an
 *  app that declares `drawsLock`: as `shellFeed`, and undefined in every other. */
export function shellLock(): number | undefined {
  const given = isMainThread ? (globalThis as any).__kitShellLock : (workerData as { shellLock?: unknown } | null)?.shellLock;
  return typeof given === "number" ? given : undefined;
}

/** The descriptor of the compositor's line to the program of personal setup (T2964), for an app that
 *  declares `drawsPersonalSetup`: as `shellFeed`, and undefined in every other. */
export function shellSetup(): number | undefined {
  const given = isMainThread ? (globalThis as any).__kitShellSetup : (workerData as { shellSetup?: unknown } | null)?.shellSetup;
  return typeof given === "number" ? given : undefined;
}

/**
 * The descriptor of the display connection the shell handed a piece that draws nothing (the
 * painter, `hasSurfaces: false`), as the launcher took it, once: the caller owns it from here on,
 * and a second call gets undefined. Undefined elsewhere (the renderer takes its own connection
 * from the environment), and from an older launcher.
 */
export function takeShellDisplay(): number | undefined {
  const g = globalThis as any;
  const given = g.__kitShellDisplay;
  g.__kitShellDisplay = undefined;
  return typeof given === "number" ? given : undefined;
}

/** Synchronous log to stderr (safe in a worker whose parent thread is blocked drawing). */
export function log(...args: unknown[]) {
  const s = args.map((a) => (typeof a === "string" ? a : JSON.stringify(a))).join(" ") + "\n";
  try {
    writeSync(2, s);
  } catch {}
}

/** Route console output of this thread through `log`. */
export function useSyncConsole() {
  for (const k of ["log", "info", "warn", "error", "debug"] as const) (console as any)[k] = (...a: unknown[]) => log(...a.map((x) => (x instanceof Error ? x.stack : x)));
}

export type Param = string | number | bigint | null | Uint8Array;
export interface SyncDb {
  all<T = Record<string, unknown>>(sql: string, params?: Param[]): T[];
  get<T = Record<string, unknown>>(sql: string, params?: Param[]): T | undefined;
  run(sql: string, params?: Param[]): { changes: number };
  exec(sql: string): void;
  close(): void;
}

export interface OpenOptions {
  /** Other processes open the database too. Without it the database is this process's alone, on any
   *  number of connections and threads: another process is refused with "database is locked". */
  readonly isShared?: boolean;
  /** The log stays when the last connection closes, with the room it has (`LiveDb.openState`). SQLite
   *  deletes it otherwise, and on a full disk could not make it again. */
  readonly keepsLog?: boolean;
  /** How long the opening tries while another process has the file; without it, five seconds. */
  readonly openWaitMs?: number;
}

/** How a connection is made, beyond what an app says to `LiveDb.open`. */
export interface SqliteOptions extends OpenOptions {
  /** A small database that two processes write (`LiveDb.open`): SQLite's rollback journal, which maps
   *  no file, so that a full disk is an error of the one write and ends nobody (T1694). */
  readonly isSmallShared?: boolean;
}

/** How long a connection to a small shared database waits for another's commit, or for its reading to
 *  end, before a write (or a read) is told "database is locked". The caller's thread stands still. */
export const SHARED_WAIT_MS = 1000;

/** node:sqlite on Node, bun:sqlite on Bun; statements are cached by SQL text. */
export async function openSqlite(path: string, options?: SqliteOptions): Promise<SyncDb> {
  return wrapSqlite(isBun ? await import("bun:sqlite" as string) : await import("node:sqlite"), path, options);
}

/** The same, opened in the caller's pass: the module is a runtime built-in, loaded without an
 *  await (a canvas entry's fixture database is built in the same pass as the switch to it). */
export function openSqliteSync(path: string, options?: SqliteOptions): SyncDb {
  return wrapSqlite(createRequire(import.meta.url)(isBun ? "bun:sqlite" : "node:sqlite"), path, options);
}

/** How long the opening waits for an earlier start of the app that is still ending to let the file go. */
const LAST_START_MS = 5000;

/** The file for this process alone: SQLite then keeps the index of the log in memory. The ordinary way
 *  maps it from a file beside the database, and a write to such a file on a full disk ends the whole
 *  app, where this is an error of the one write (T1694). */
function forOneProcess(path: string): string {
  return `${pathToFileURL(path).href}?vfs=unix-excl`;
}

function wrapSqlite(mod: any, path: string, options?: SqliteOptions): SyncDb {
  const Ctor = isBun ? mod.Database : (mod.DatabaseSync ?? mod.Database);
  const isFile = path !== ":memory:" && path !== "";
  const nodeOptions = options?.keepsLog ? { allowExtension: true } : {};
  const raw = isBun ? new Ctor(path, { create: true }) : new Ctor(isFile && !options?.isShared && !options?.isSmallShared ? forOneProcess(path) : path, nodeOptions);
  const cache = new Map<string, any>();
  const stmt = (sql: string) => {
    let s = cache.get(sql);
    if (!s) cache.set(sql, (s = raw.prepare(sql)));
    return s;
  };
  const db: SyncDb = {
    all: (sql, p = []) => stmt(sql).all(...p),
    get: (sql, p = []) => stmt(sql).get(...p) ?? undefined,
    run: (sql, p = []) => ({ changes: Number(stmt(sql).run(...p).changes) }),
    exec: (sql) => raw.exec(sql),
    close: () => raw.close(),
  };
  try {
    if (options?.isSmallShared) {
      useRollbackJournal(db, path, options.openWaitMs ?? SHARED_WAIT_MS);
      return db;
    }
    if (options?.keepsLog) keepLog(mod, raw);
    db.exec(`PRAGMA busy_timeout = ${options?.openWaitMs ?? LAST_START_MS}; PRAGMA journal_mode = WAL`);
    db.exec("PRAGMA busy_timeout = 0; PRAGMA synchronous = NORMAL; PRAGMA foreign_keys = ON");
  } catch (error) {
    // Left open it would hold the file until the collector finds it.
    raw.close();
    throw error;
  }
  return db;
}

/** A small shared database keeps SQLite's rollback journal, the mode of a new file. One that is in the
 *  other mode is refused and left as it is: it is some other database, opened this way by mistake. */
function useRollbackJournal(db: SyncDb, path: string, waitMs: number) {
  db.exec(`PRAGMA busy_timeout = ${waitMs}`);
  // The mode stands in the file's header, which is read with the list of tables.
  db.get("SELECT 1 FROM sqlite_schema LIMIT 1");
  const { journal_mode } = db.get<{ journal_mode: string }>("PRAGMA journal_mode")!;
  if (journal_mode === "wal") {
    throw new Error(`${path} keeps a write-ahead log: it is not a small shared database`);
  }
  // FULL: a power cut loses the last change at most, and never damages the file.
  db.exec("PRAGMA synchronous = FULL; PRAGMA mmap_size = 0; PRAGMA foreign_keys = ON");
}

/** SQLite's own switch for keeping the log (SQLITE_FCNTL_PERSIST_WAL). node:sqlite cannot set it, so
 *  our native module does, loaded into this one connection as SQLite's extension
 *  (crates/node-host/src/sqlite_keep_log.rs). Loading is off again before anyone has the database.
 *  Throws if the switch could not be set. */
function keepLog(mod: any, raw: any) {
  if (isBun) {
    raw.fileControl(mod.constants.SQLITE_FCNTL_PERSIST_WAL, 1);
    return;
  }
  loadOwn(raw, "sqlite3_extension_init");
}

/** Sets what node:sqlite cannot: our native module, loaded into this one connection as SQLite's
 *  extension, does at `entry`. Loading is off again after. Throws if it could not be set. */
function loadOwn(raw: any, entry: string) {
  try {
    raw.loadExtension(addonPath(), entry);
  } finally {
    raw.enableLoadExtension(false);
  }
}

/** The `user_version` of the database at `path`, what its log holds included, with the file, its log
 *  and their folder left as they are. Undefined where there is no file. */
export async function readUserVersion(path: string, options?: OpenOptions): Promise<number | undefined> {
  const { existsSync } = process.getBuiltinModule("node:fs");
  if (!existsSync(path)) return undefined;
  return readAndLeave(isBun ? await import("bun:sqlite" as string) : await import("node:sqlite"), path, userVersion, options);
}

/** What `read` takes from the database at `path` in the caller's pass, for what a first picture needs
 *  before the app opens the file: as `readUserVersion` leaves it, and undefined where there is no file.
 *  Throws where it cannot be read, at once with `openWaitMs: 0` where another process has it. Never
 *  while this process has the file open: as this closes it, the system takes away the lock that keeps
 *  other processes out. */
export function peekSqlite<T>(path: string, read: (all: SyncDb["all"]) => T, options?: OpenOptions): T | undefined {
  const { existsSync } = process.getBuiltinModule("node:fs");
  if (!existsSync(path)) return undefined;
  const mod = createRequire(import.meta.url)(isBun ? "bun:sqlite" : "node:sqlite");
  return readAndLeave(mod, path, raw => read((sql, params = []) => raw.prepare(sql).all(...params)), options);
}

/** What `read` takes from the database at `path`, with the file, its log and their folder left as they are. */
function readAndLeave<T>(mod: any, path: string, read: (raw: any) => T, options?: OpenOptions): T {
  const { existsSync } = process.getBuiltinModule("node:fs");
  const raw = isBun ? new mod.Database(path) : new mod.DatabaseSync(options?.isShared ? path : forOneProcess(path), { allowExtension: true });
  try {
    // A log that is there is left: the close would write it into the file.
    if (!isBun && existsSync(`${path}-wal`)) loadOwn(raw, "sqlite3_kit_leave_log");
    raw.exec(`PRAGMA busy_timeout = ${options?.openWaitMs ?? LAST_START_MS}`);
    return read(raw);
  } finally {
    raw.close();
  }
}

/** Where the database of `path` is kept as it was before the last change of its shape. */
export function keptPath(path: string): string {
  return `${path}.before-change`;
}

/** A copy of the database, whole and on the disk, that has not taken the kept one's place yet. */
export interface KeptCopy {
  /** Puts it at `keptPath`, over the copy of the change before. */
  readonly keep: () => void;
  /** Removes it, where it has not been kept. */
  readonly drop: () => void;
}

/** Keeps the database at `path` at `keptPath`, if its `user_version` is below `shapeVersion` and it has
 *  a table: the copy of the change before is replaced by one that is whole and on the disk, or not at
 *  all. A damaged database is not kept. False where there is no room. Called before this process opens
 *  the database: as the copy is closed, the system takes this process's lock on the file away. */
export async function keepBeforeChange(path: string, shapeVersion: number, options?: OpenOptions): Promise<boolean> {
  const copy = await copyBeforeChange(path, shapeVersion, options);
  if (copy === "noRoom") return false;
  try {
    copy?.keep();
    return true;
  } catch (error: any) {
    if (!isNoRoom(error)) throw error;
    console.error(`[database] no room to keep ${path} before its shape changes:`, error);
    return false;
  } finally {
    copy?.drop();
  }
}

/** The copy that `keepBeforeChange` would keep, for a caller that keeps it once the change has gone
 *  through, so that a change that fails leaves the copy of the one before. Undefined where there is
 *  nothing to keep. It notes in the copy when it was made. Called as `keepBeforeChange` is. */
export async function copyBeforeChange(path: string, shapeVersion: number, options?: OpenOptions): Promise<KeptCopy | "noRoom" | undefined> {
  const mod: any = isBun ? await import("bun:sqlite" as string) : await import("node:sqlite");
  const fs = process.getBuiltinModule("node:fs");
  const { basename, dirname, join } = process.getBuiltinModule("node:path");
  const kept = keptPath(path);
  // What a kill left of an earlier try, and the room it takes.
  for (const name of fs.readdirSync(dirname(path))) {
    if (name.startsWith(`${basename(kept)}.part-`)) fs.rmSync(join(dirname(path), name), { force: true });
  }
  // A name of its own: another start of the app may be at the same.
  const part = `${kept}.part-${process.getBuiltinModule("node:crypto").randomUUID()}`;
  let isWhole = false;
  const raw = isBun ? new mod.Database(path) : new mod.DatabaseSync(options?.isShared ? path : forOneProcess(path), { allowExtension: true });
  try {
    // The close would otherwise delete the log, which by then may be another process's.
    if (!isBun) loadOwn(raw, "sqlite3_kit_leave_log");
    const wait = options?.openWaitMs ?? LAST_START_MS;
    raw.exec(`PRAGMA busy_timeout = ${wait}`);
    // The copy is of the one file, so all of the log is written into it first, and the writer's lock
    // holds it that way. A commit that comes between the two sends it round again.
    const until = performance.now() + wait;
    for (;;) {
      raw.prepare("PRAGMA wal_checkpoint(TRUNCATE)").get();
      raw.exec("BEGIN IMMEDIATE");
      if ((fs.statSync(`${path}-wal`, { throwIfNoEntry: false })?.size ?? 0) === 0) break;
      raw.exec("ROLLBACK");
      if (performance.now() >= until) {
        throw Object.assign(new Error("database is locked"), { code: "ERR_SQLITE_ERROR", errcode: 5 });
      }
    }
    // Asked under the lock: another start of the app may have changed the database by now.
    if (userVersion(raw) >= shapeVersion || !raw.prepare("SELECT 1 FROM sqlite_schema LIMIT 1").get()) return undefined;
    if (!isSound(raw)) {
      console.error(`[database] ${path} is damaged and is not kept; an earlier copy stays`);
      return undefined;
    }
    // Shares the blocks where the file system can, and copies them where it cannot.
    fs.copyFileSync(path, part, fs.constants.COPYFILE_FICLONE);
    noteWhen(mod, part, options);
    flush(part);
    isWhole = true;
    return {
      keep: () => {
        fs.renameSync(part, kept);
        flush(dirname(path));
      },
      drop: () => fs.rmSync(part, { force: true }),
    };
  } catch (error: any) {
    if (!isNoRoom(error)) throw error;
    console.error(`[database] no room to keep ${path} before its shape changes:`, error);
    return "noRoom";
  } finally {
    if (!isWhole) fs.rmSync(part, { force: true });
    raw.close();
  }
}

/** SQLITE_FULL, and the system's own words for it. */
function isNoRoom(error: any): boolean {
  return ["ENOSPC", "EDQUOT", "EFBIG"].includes(error.code) || error.errcode % 256 === 13;
}

/** Notes in the copy at `part` when it was made: a file's own time does not say (a copy, a restored backup). */
function noteWhen(mod: any, part: string, options?: OpenOptions) {
  const copy = isBun ? new mod.Database(part) : new mod.DatabaseSync(options?.isShared ? part : forOneProcess(part));
  try {
    copy.exec(`BEGIN; CREATE TABLE IF NOT EXISTS kit_kept (saved TEXT NOT NULL); DELETE FROM kit_kept;
      INSERT INTO kit_kept VALUES ('${new Date().toISOString()}'); COMMIT`);
  } finally {
    copy.close();
  }
}

/** Waits until the file or folder at `path` is on the disk. */
function flush(path: string) {
  const fs = process.getBuiltinModule("node:fs");
  const file = fs.openSync(path, "r");
  try {
    fs.fsyncSync(file);
  } finally {
    fs.closeSync(file);
  }
}

/** It stands in the file's header, and is read where the list of tables cannot be. */
function userVersion(raw: any): number {
  return Number(raw.prepare("PRAGMA user_version").get().user_version);
}

/** Empties the database at `path` if it is damaged, in the file it is in: no file is removed or
 *  renamed, so a program that has the database, or has just made it, keeps the same one. SQLite does it
 *  under its own locks, all of it or nothing. One whose `user_version` is above `newest` is never emptied:
 *  a newer SQLite may have written what this one cannot read, and calls damage. Throws SQLite's "busy"
 *  where anyone else is at it. Does nothing under Bun, which has no way to it. */
export async function emptyIfDamaged(path: string, waitMs: number, newest?: number): Promise<void> {
  if (isBun) return;
  const { DatabaseSync } = await import("node:sqlite");
  // One at a time: two that had each looked would each keep the other from emptying, and go on doing
  // so. The lock is a file's beside the database, made only here, and the system frees it for a
  // program that dies.
  const lock = new DatabaseSync(forOneProcess(`${path}.lock`));
  try {
    lock.exec(`PRAGMA busy_timeout = ${waitMs}; BEGIN EXCLUSIVE`);
    const raw = new DatabaseSync(forOneProcess(path), { allowExtension: true });
    try {
      // The close would delete the log otherwise, and the room that is in it.
      keepLog(undefined, raw);
      // The locking mode keeps what the look takes until the close, of a file that is no database too:
      // nobody can write it between the look and the emptying, one that did not ask for the lock either.
      raw.exec(`PRAGMA busy_timeout = ${waitMs}; PRAGMA locking_mode = EXCLUSIVE`);
      if (isSound(raw) || isNewer(raw, newest)) return;
      raw.enableLoadExtension(true);
      loadOwn(raw, "sqlite3_kit_reset");
      raw.exec("VACUUM");
    } finally {
      raw.close();
    }
  } finally {
    lock.close();
  }
}

/** Whether a damaged one's `user_version` is above `newest`; one that is no database has none. */
function isNewer(raw: any, newest: number | undefined): boolean {
  if (newest === undefined) return false;
  try {
    return userVersion(raw) > newest;
  } catch (error: any) {
    if (error.errcode % 256 !== 11 && error.errcode % 256 !== 26) throw error;
    return false;
  }
}

/** SQLite's quick check. Throws for any fault but damage (SQLITE_CORRUPT, SQLITE_NOTADB). */
function isSound(raw: any): boolean {
  try {
    return raw.prepare("PRAGMA quick_check(1)").get().quick_check === "ok";
  } catch (error: any) {
    if (error.errcode % 256 !== 11 && error.errcode % 256 !== 26) throw error;
    return false;
  }
}

/** Calls `onWrite` at each write to the file at `path`, also while its writer keeps it open; and
 *  `onError` if the watch ends by itself. Throws if the file cannot be watched. A watch on its folder
 *  would not do: on macOS that one tells of a file only once its writer has closed it. */
export function watchFile(path: string, onWrite: () => void, onError: (error: Error) => void): () => void {
  const w = watch(path, () => onWrite());
  w.on("error", onError);
  return () => w.close();
}

/** JavaScript heap in use, for measurements (V8 on Node, JavaScriptCore on Bun). */
export async function heapBytes(): Promise<number> {
  if (isBun) {
    const jsc: any = await import("bun:jsc" as string);
    return jsc.heapStats().heapSize;
  }
  return process.memoryUsage().heapUsed;
}
