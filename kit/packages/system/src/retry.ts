// Asking again after a pause that grows (1 s, doubling to 30 s), and waiting unless told to stop
// (T3119). The time is a `Clock`, so that a test can move it. No dependencies: an app imports it as
// `@rouge-kit/system/retry`.

export interface Clock {
  /** Milliseconds from any start, never back. */
  readonly now: () => number;
  /** Runs `run` after `ms`; the returned function calls it off. */
  readonly after: (ms: number, run: () => void) => () => void;
}

/** The computer's. It looks up `setTimeout` and `performance` at each use, so that mocked ones are
 *  seen. */
export const CLOCK: Clock = {
  now: () => performance.now(),
  after: (ms, run) => {
    const timer = setTimeout(run, ms);
    return () => clearTimeout(timer);
  },
};

/** What has run this long was not a failed try: whoever asks again starts with the first pause. */
export const STEADY_MS = 60_000;

/** Ends after `ms`, or at once when `signal` aborts or has aborted. It does not say which: look at
 *  the signal. */
export function pause(ms: number, signal?: AbortSignal, clock: Clock = CLOCK): Promise<void> {
  return new Promise((resolve) => {
    if (signal?.aborted) return resolve();
    const end = () => {
      callOff();
      signal?.removeEventListener("abort", end);
      resolve();
    };
    const callOff = clock.after(ms, end);
    signal?.addEventListener("abort", end);
  });
}

export interface RetriesOptions {
  /** The first pause. */
  readonly firstMs?: number;
  /** The longest. */
  readonly lastMs?: number;
  /** Once it aborts, what waits does not run and nothing more is taken. */
  readonly signal?: AbortSignal;
  readonly clock?: Clock;
}

export interface Retries {
  /** Runs `again` after the next pause, in place of one that still waits; the pause after it is twice
   *  as long. Returns this pause. */
  readonly later: (again: () => void) => number;
  /** The one that waits does not run. The next pause stays as it is. */
  readonly cancel: () => void;
  /** The next pause is the first again. It leaves what waits. */
  readonly reset: () => void;
  readonly isWaiting: () => boolean;
}

/** The pauses of one thing that is tried again. */
export function retries({ firstMs = 1000, lastMs = 30_000, signal, clock = CLOCK }: RetriesOptions = {}): Retries {
  let nextMs = firstMs;
  let callOff: (() => void) | undefined;
  const cancel = () => {
    callOff?.();
    callOff = undefined;
  };
  signal?.addEventListener("abort", cancel, { once: true });
  return {
    later: (again) => {
      const ms = nextMs;
      if (signal?.aborted) return ms;
      cancel();
      nextMs = Math.min(lastMs, ms * 2);
      callOff = clock.after(ms, () => {
        callOff = undefined;
        again();
      });
      return ms;
    },
    cancel,
    reset: () => {
      nextMs = firstMs;
    },
    isWaiting: () => callOff !== undefined,
  };
}
