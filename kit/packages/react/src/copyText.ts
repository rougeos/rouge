// Putting text and files on the clipboard (`native.copy`, docs/protocol.md): the request goes to the
// drawing thread, which answers with one `copied` event of the same number.
import { loadHost, log } from "./platform.ts";

/** Files for the clipboard: whole paths, and the text that goes beside them (their names when it is
 *  not given). */
export interface FilesCopy {
  readonly files: readonly string[];
  readonly text?: string;
}

/** One for the process's JavaScript thread, as clipboard.ts has its state. */
const state: { asked: Map<number, (isTaken: boolean) => void>; lastAsked: number } = ((globalThis as any).__kitCopies ??= { asked: new Map(), lastAsked: 0 });

/** Sends one `copy`. Resolves with whether the clipboard took it; rejects when it is refused before
 *  that, and the reason says why. */
function send(what: FilesCopy | { readonly text: string }): Promise<boolean> {
  const req = ++state.lastAsked;
  return new Promise((resolve, reject) => {
    state.asked.set(req, resolve);
    try {
      loadHost().request(JSON.stringify({ op: "copy", req, ...what }));
    } catch (e) {
      state.asked.delete(req);
      reject(e as Error);
    }
  });
}

export const askCopy = (text: string): Promise<boolean> =>
  send({ text }).catch((e: Error) => {
    // (Nothing of what was to be copied is said.)
    log(`[react] text could not be copied: ${e?.message ?? e}`);
    return false;
  });

/** Resolves with whether the clipboard took the files; rejects for a mistake of the caller. */
export const askCopyFiles = (copy: FilesCopy): Promise<boolean> => send({ files: copy.files, text: copy.text });

/** The backend's `copied`: the caller that asked has its answer, once. */
export function answerCopy(req: number, isTaken: boolean): void {
  const answer = state.asked.get(req);
  state.asked.delete(req);
  answer?.(isTaken);
}
