// Putting text on the clipboard (`native.copy`, docs/protocol.md): the request goes to the drawing
// thread, which answers with one `copied` event of the same number.
import { loadHost, log } from "./platform.ts";

const asked = new Map<number, (isTaken: boolean) => void>();
let lastAsked = 0;

export function askCopy(text: string): Promise<boolean> {
  const req = ++lastAsked;
  return new Promise(resolve => {
    asked.set(req, resolve);
    try {
      loadHost().request(JSON.stringify({ op: "copy", req, text }));
    } catch (e) {
      // (Nothing of what was to be copied is said.)
      log(`[react] text could not be copied: ${(e as Error)?.message ?? e}`);
      answerCopy(req, false);
    }
  });
}

/** The backend's `copied`: the caller that asked has its answer, once. */
export function answerCopy(req: number, isTaken: boolean): void {
  const answer = asked.get(req);
  asked.delete(req);
  answer?.(isTaken);
}
