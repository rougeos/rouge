// A source fed by a service of ours (T1137; D237's second step): the service tells its whole state
// at once and again at each change, and a write is one call to it. An app reads and sets it as any
// other source, with useSystemValue and useSystemWrite.
//
// One subscription for the whole process, from the first watch to the last. When it is lost the
// value is unknown at once, since a change may have been missed, and it is asked for again after a
// pause (followAlways.ts), and a service that is not there is `noService`.
//
// Writes go one at a time, so that they cannot pass one another: of those that wait, the last goes
// and the others are superseded. A write is done once the source has a value that shows it, or an
// app would draw the old one between the two.
import { followAlways } from "./followAlways.ts";
import { callService, type ServiceMethod, type ServiceResult } from "./serviceCall.ts";
import type { WriteResult } from "./family.ts";
import type { WritableOwnSource } from "./sources.ts";

export interface ServiceSource<T, W, P extends object> {
  /** A family of its own, as of any source read in the app's process. */
  readonly family: string;
  readonly name: string;
  /** Each answer is the whole value; `undefined` while the service does not know it itself. */
  readonly subscription: ServiceMethod<Record<string, never>, T | undefined>;
  readonly change: ServiceMethod<P, unknown>;
  readonly parametersOf: (asked: W) => P;
  /** Whether `value` is what `asked` led to. */
  readonly isShown: (value: T, asked: W) => boolean;
}

/** How long a done write waits for the value that shows it: another's change may have come between. */
const SHOWN_MS = 1000;

export function serviceSource<T, W, P extends object>(source: ServiceSource<T, W, P>): WritableOwnSource<T, W> {
  const { family, name, subscription, change, parametersOf, isShown } = source;
  let value: T | undefined;
  /** `value` as a text: a service tells its state for changes that are not of this value too. */
  let text: string | undefined;
  /** Looks again whether a done write is shown. */
  let onChange = () => {};
  let isWriting = false;
  let next: { readonly asked: W; readonly resolve: (result: WriteResult) => void } | undefined;

  const observe: WritableOwnSource<T, W>["observe"] = (onValue, onNoService, onUnknown) => {
    const take = (told: T | undefined) => {
      const toldText = JSON.stringify(told);
      if (told !== undefined && toldText === text) return;
      value = told;
      text = toldText;
      if (told === undefined) onUnknown();
      else onValue(told);
      onChange();
    };

    const forget = () => {
      value = undefined;
      text = undefined;
      onChange();
    };

    const end = followAlways(subscription, { name, onValue: take, onLost: forget, onNoService, onUnknown });
    return () => {
      end();
      forget();
    };
  };

  /** Resolves once the value shows `asked`; or when it cannot be waited for: too long, not known any
   *  more, or a write that waits to go. */
  const shown = (asked: W) => new Promise<void>((resolve) => {
    const end = () => {
      clearTimeout(wait);
      onChange = () => {};
      resolve();
    };
    const wait = setTimeout(end, SHOWN_MS);
    onChange = () => {
      if (value === undefined || next !== undefined || isShown(value, asked)) end();
    };
    onChange();
  });

  const ask = async (asked: W): Promise<WriteResult> => {
    const result = await callService(change, parametersOf(asked));
    switch (result.kind) {
      case "done":
        await shown(asked);
        return { kind: "done" };
      case "failed":
        return result.error.endsWith(".InvalidParameter") ? { kind: "invalid" } : { kind: "refused", detail: result.error };
      case "notSent":
        return { kind: "unavailable", detail: result.reason };
      // Sent, and its end not seen.
      default:
        return { kind: "unknown" };
    }
  };

  const request = (asked: W) => new Promise<WriteResult>((resolve) => {
    next?.resolve({ kind: "superseded" });
    next = { asked, resolve };
    onChange();
    if (!isWriting) void writeAll();
  });

  const writeAll = async () => {
    isWriting = true;
    while (next !== undefined) {
      const { asked, resolve } = next;
      next = undefined;
      resolve(await ask(asked));
    }
    isWriting = false;
  };

  return { family, name, observe, request };
}
