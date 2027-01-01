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

interface Asked {
  readonly resolve: (read: ClipboardRead) => void;
  readonly reject: (why: Error) => void;
}

interface Answer {
  readonly req: number;
  readonly files: readonly string[];
  readonly text?: string;
  readonly error?: string;
}

const asked = new Map<number, Asked>();
let lastAsked = 0;

/** Reads the clipboard for the press, key or command being handled. Call it in the handler, before
 *  anything is awaited: at any other time it rejects. */
export function askReadClipboard(): Promise<ClipboardRead> {
  if (!currentInput()) {
    return Promise.reject(new Error("the clipboard is read for a press, a key or a command: ask in its handler, before anything is awaited"));
  }
  const req = ++lastAsked;
  return new Promise((resolve, reject) => {
    asked.set(req, { resolve, reject });
    try {
      loadHost().request(JSON.stringify({ op: "readClipboard", req }));
    } catch (e) {
      asked.delete(req);
      reject(e as Error);
    }
  });
}

/** The backend's `clipboardread`: the caller that asked has its answer, once. */
export function answerRead(answer: Answer): void {
  const caller = asked.get(answer.req);
  asked.delete(answer.req);
  if (answer.error !== undefined) {
    caller?.reject(new Error(answer.error));
  } else {
    caller?.resolve({ files: answer.files, text: answer.text });
  }
}

const listeners = new Set<() => void>();
let kinds: ClipboardKinds = { hasFiles: false, hasText: false };

/** The backend's `clipboard`. */
export function hearClipboard(hasFiles: boolean, hasText: boolean): void {
  if (hasFiles === kinds.hasFiles && hasText === kinds.hasText) {
    return;
  }
  kinds = { hasFiles, hasText };
  for (const listener of [...listeners]) {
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
  listeners.add(listener);
  if (listeners.size === 1) {
    watch(true);
  }
  return () => {
    listeners.delete(listener);
    if (listeners.size === 0) {
      watch(false);
    }
  };
}

const read = () => kinds;

/** Whether the clipboard offers files or text, for what a menu's Paste asks. Nothing is read. It is
 *  kept up to date while a window of the app has the keyboard. */
export const useClipboard = (): ClipboardKinds => useSyncExternalStore(subscribe, read, read);
