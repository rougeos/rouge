// A subscription of a service of ours that is held for as long as somebody reads it: when it is lost it
// is asked for again after a pause (1 s, doubling to 30 s; back to 1 s once one has held a minute). A
// service that is not there is `noService`: found so at the start, or still so after that first pause,
// as one that starts again takes a moment.
import { CLOCK, retries, STEADY_MS, type Clock } from "./retry.ts";
import { followService, type ServiceMethod, type ServiceResult } from "./serviceCall.ts";

/** Why there is nothing to ask: no such service here, or none for this app. */
function isAway(result: ServiceResult<unknown>): boolean {
  if (result.kind === "notSent") return result.reason === "noService" || result.reason === "notAllowed";
  return result.kind === "failed" && /\.(NotAllowed|MethodNotFound|InterfaceNotFound)$/.test(result.error);
}

function reasonOf(result: ServiceResult<unknown>): string {
  return result.kind === "failed" ? result.error : result.kind === "done" ? "it ended the subscription" : result.reason;
}

export interface Follower<T> {
  /** For the log, where a lost subscription is said once for each reason. */
  readonly name: string;
  /** Each answer. */
  readonly onValue: (value: T) => void;
  /** The subscription is over: what it told may be so no longer. Then one of the two below. */
  readonly onLost: () => void;
  readonly onNoService: (result: ServiceResult<T>) => void;
  readonly onUnknown: (result: ServiceResult<T>) => void;
  /** An end after which it is not asked again; with none, every end is asked again. */
  readonly isFinal?: (result: ServiceResult<T>) => boolean;
  /** How a subscription is made: `followService`, or a stand-in's. */
  readonly follow?: typeof followService;
  /** Times the pauses. */
  readonly clock?: Clock;
}

/** Follows until the returned function is called. */
export function followAlways<T>(
  subscription: ServiceMethod<Record<string, never>, T>,
  { name, onValue, onLost, onNoService, onUnknown, isFinal, follow = followService, clock = CLOCK }: Follower<T>,
): () => void {
  const over = new AbortController();
  const pauses = retries({ signal: over.signal, clock });
  let lastReason: string | undefined;

  const ask = async () => {
    const startedAt = clock.now();
    const result = await follow(subscription, {}, { signal: over.signal, onProgress: onValue });
    if (over.signal.aborted) return;
    onLost();
    if (isAway(result)) {
      onNoService(result);
    } else {
      onUnknown(result);
      const reason = reasonOf(result);
      if (reason !== lastReason) process.stderr.write(`kit-system: ${name}: not told by its service (${reason}); asked for again\n`);
      lastReason = reason;
    }
    if (isFinal?.(result)) return;
    if (clock.now() - startedAt > STEADY_MS) pauses.reset();
    pauses.later(ask);
  };

  void ask();
  return () => over.abort();
}
