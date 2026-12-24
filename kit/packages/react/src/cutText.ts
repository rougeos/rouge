// Asking whether a text is drawn cut (`cutText`, docs/protocol.md): the request goes to the
// drawing thread, which answers with one `cuttext` event of the same number.
import { loadHost, log } from "./platform.ts";

/** A text drawn cut: the whole of it, and its rectangle in window points. */
export interface CutText {
  readonly text: string;
  readonly rect: readonly [x: number, y: number, width: number, height: number];
}

const asked = new Map<number, (cut: CutText | undefined) => void>();
let lastAsked = 0;

export function askCutText(id: number, at: readonly [number, number]): Promise<CutText | undefined> {
  const req = ++lastAsked;
  return new Promise(resolve => {
    asked.set(req, resolve);
    try {
      loadHost().request(JSON.stringify({ op: "cutText", req, id, at }));
    } catch (e) {
      log(`[react] whether a text is cut could not be asked: ${(e as Error)?.message ?? e}`);
      answerCutText(req, undefined);
    }
  });
}

/** The backend's `cuttext`: the caller that asked has its answer, once. */
export function answerCutText(req: number, cut: CutText | undefined): void {
  const answer = asked.get(req);
  asked.delete(req);
  answer?.(cut);
}
