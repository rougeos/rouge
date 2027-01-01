// Reading the clipboard (`native.readClipboard`) and what it offers (`useClipboard`), as
// docs/protocol.md has them (`readClipboard`, `watchClipboard`).
import { useSyncExternalStore } from "react";
import { currentInput } from "./mayConfirm.ts";
import { loadHost, log } from "./platform.ts";

/** What was read: the local files, whole paths in their order, and the plain text. */
export interface ClipboardRead {
  readonly files: readonly string[];
  readonly text: string | undefined;
}

/** What the clipboard offers, by its kinds alone. */
export interface ClipboardKinds {
  readonly hasFiles: boolean;
  readonly hasText: boolean;
}

/** Why a read was refused: asked outside a press, a key or a command; more than 1 MiB of names or of
 *  text; a file whose name is not text; or the app that copied did not give what it offered in time. */
export type ClipboardRefusal = "notPressed" | "tooLarge" | "unreadableName" | "noAnswer";

const REFUSALS: Readonly<Record<ClipboardRefusal, string>> = {
  notPressed: "the clipboard is read for a press, a key or a command: ask in its handler, before anything is awaited",
  tooLarge: "what is on the clipboard is more than 1 MiB of names or of text",
  unreadableName: "a file on the clipboard has a name that is not text",
  noAnswer: "the app that copied did not give what is on the clipboard",
};

/** What `native.readClipboard` rejects with: `reason` says which, for a sentence of the app's. */
export class ClipboardError extends Error {
  readonly reason: ClipboardRefusal;

  constructor(reason: ClipboardRefusal) {
    super(REFUSALS[reason]);
    this.name = "ClipboardError";
    this.reason = reason;
  }
}

interface Asked {
  readonly resolve: (read: ClipboardRead) => void;
  readonly reject: (why: Error) => void;
}

interface Answer {
  readonly req: number;
  readonly files: readonly string[];
  readonly text?: string;
  readonly error?: ClipboardRefusal;
}


/** What is said while nobody listens: what was last heard is not what is there now. */
const NOTHING: ClipboardKinds = { hasFiles: false, hasText: false };

/** One for the process's JavaScript thread, whichever copy of this module reads it (as mayConfirm.ts
 *  has its state): the events come to the copy that draws, and a caller may be of another. */
const state: { asked: Map<number, Asked>; lastAsked: number; listeners: Set<() => void>; kinds: ClipboardKinds } =
  ((globalThis as any).__kitClipboard ??= { asked: new Map(), lastAsked: 0, listeners: new Set(), kinds: NOTHING });

/** Reads the clipboard for the press, key or command being handled. Call it in the handler, before
 *  anything is awaited: at any other time it rejects. */
export function askReadClipboard(): Promise<ClipboardRead> {
  if (!currentInput()) {
    return Promise.reject(new ClipboardError("notPressed"));
  }
  const req = ++state.lastAsked;
  return new Promise((resolve, reject) => {
    state.asked.set(req, { resolve, reject });
    try {
      loadHost().request(JSON.stringify({ op: "readClipboard", req }));
    } catch (e) {
      state.asked.delete(req);
      // The backend's own rule: the last press, key or command it told of was too long ago.
      reject((e as Error).message?.includes("notPressed") ? new ClipboardError("notPressed") : (e as Error));
    }
  });
}

/** The backend's `clipboardread`: the caller that asked has its answer, once. */
export function answerRead(answer: Answer): void {
  const caller = state.asked.get(answer.req);
  state.asked.delete(answer.req);
  if (answer.error !== undefined) {
    caller?.reject(new ClipboardError(answer.error));
  } else {
    caller?.resolve({ files: answer.files, text: answer.text });
  }
}


/** The backend's `clipboard`. */
export function hearClipboard(hasFiles: boolean, hasText: boolean): void {
  // (An answer that comes after the last listener left is not kept for the next one.)
  if (state.listeners.size === 0 || (hasFiles === state.kinds.hasFiles && hasText === state.kinds.hasText)) {
    return;
  }
  state.kinds = { hasFiles, hasText };
  for (const listener of [...state.listeners]) {
    listener();
  }
}

function watch(isOn: boolean) {
  try {
    loadHost().request(JSON.stringify({ op: "watchClipboard", on: isOn }));
  } catch (e) {
    log(`[react] the clipboard is not watched: ${(e as Error)?.message ?? e}`);
  }
}

function subscribe(listener: () => void) {
  state.listeners.add(listener);
  if (state.listeners.size === 1) {
    watch(true);
  }
  return () => {
    state.listeners.delete(listener);
    if (state.listeners.size === 0) {
      state.kinds = NOTHING;
      watch(false);
    }
  };
}

const read = () => state.kinds;

/** Whether the clipboard offers files or text, for what a menu's Paste asks. Nothing is read. It is
 *  kept up to date while a window of the app has the keyboard. */
export const useClipboard = (): ClipboardKinds => useSyncExternalStore(subscribe, read, read);
