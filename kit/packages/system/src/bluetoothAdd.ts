// Adding a device (T2224): the one long call `Add`, as one object. While somebody reads its state the
// computer searches and takes a pairing that is asked for here; when the last reader leaves, the
// connection closes, which cancels the search, the pairing under way and its question, whether or not
// anybody called `close`. After an end nothing asks again by itself: only `searchAgain`, on a press.
//
// What a pairing did is in the state (`ended`), and told once to `onPairingEnd`. Whether a question
// has ended is the service's to say: nothing is counted here.
import { readAddAnswer, type AddAnswer, type FoundDevice, type Pairing, type PairingEnd } from "./bluetoothState.ts";
import { bluetoothFailureOf, CALL_MS, MAX_BYTES, NAME, type BluetoothResult } from "./bluetoothService.ts";
import { wordOf } from "./serviceEnd.ts";
import type { ServiceMethod, ServiceResult } from "./serviceCall.ts";
import type { BluetoothWire } from "./bluetooth.ts";

/** `gone`: the question is no longer asked. Nothing to tell the person: the state shows what is. */
export type AnswerResult = BluetoothResult | { readonly kind: "gone" };

/** Why nothing searches any more. `lost`: the connection ended. `closed`: by `close`. */
export type AddEndReason =
  | "locked" | "sleep" | "behind" | "off" | "noAdapter" | "notRunning" | "tooLong"
  | "busy" | "heldOff" | "notAllowed" | "noService" | "lost" | "closed" | "other";

export type AddState =
  /** Asked, and no answer yet. */
  | { readonly kind: "asking" }
  | {
      readonly kind: "open";
      /** False: the two minutes are over. */
      readonly isSearching: boolean;
      /** In the order in which they were found. */
      readonly found: readonly FoundDevice[];
      readonly pairing: Pairing | undefined;
      /** How the last pairing ended. */
      readonly ended: PairingEnd | undefined;
    }
  | { readonly kind: "ended"; readonly reason: AddEndReason; readonly ended: PairingEnd | undefined };

export interface BluetoothAdd {
  /** The call opens with the first reader and closes with the last. */
  readonly subscribe: (onChange: () => void) => () => void;
  readonly current: () => AddState;
  /** `listener` hears each end of a pairing once, from now on. */
  readonly onPairingEnd: (listener: (end: PairingEnd) => void) => () => void;
  /** The reply says that it has begun; the state tells the rest. */
  readonly pair: (found: string) => Promise<BluetoothResult>;
  /** `code` only for the two kinds that take one, and only with a yes. */
  readonly answer: (question: number, isYes: boolean, code?: string) => Promise<AnswerResult>;
  /** Gives up the pairing under way; the search goes on. */
  readonly cancel: () => Promise<BluetoothResult>;
  /** Two more minutes of searching. After an end: a new call, which ends at once where the reason
   *  still holds. */
  readonly searchAgain: () => Promise<BluetoothResult>;
  /** Cancels everything, for good. */
  readonly close: () => void;
}

/** The first answer to `Add` comes at once; the next ones when something changes. */
const FIRST_ADD_MS = 10_000;

const STOPPED: Readonly<Record<string, AddEndReason>> = {
  locked: "locked", sleep: "sleep", behind: "behind", off: "off", no_adapter: "noAdapter", not_running: "notRunning", too_long: "tooLong",
};

function endReasonOf(result: ServiceResult<unknown>): AddEndReason {
  // The call has no end of its own that is a success, so this too is a connection that is gone.
  if (result.kind === "done" || result.kind === "unknown") return "lost";
  if (result.kind === "failed" && result.error === `${NAME}.Stopped`) return wordOf(STOPPED, result.parameters.reason);
  const failure = bluetoothFailureOf(result);
  if (failure.kind === "notKnown") return "lost";
  switch (failure.reason) {
    case "notSent": return "lost";
    case "changed": case "value": case "failed": return "other";
    default: return failure.reason;
  }
}

const ASKING: AddState = { kind: "asking" };

export function bluetoothAdd(wire: BluetoothWire): BluetoothAdd {
  const service = wire.service;
  const add: ServiceMethod<Record<string, never>, AddAnswer> = {
    service, method: "Add", read: readAddAnswer, isSubscription: true, timeoutMs: FIRST_ADD_MS, maxBytes: MAX_BYTES,
  };
  const method = <P extends object>(name: string): ServiceMethod<P, unknown> => ({ service, method: name, timeoutMs: CALL_MS, read: (v) => v });
  const pair = method<{ readonly session: string; readonly found: string }>("Pair");
  const answer = method<{ readonly session: string; readonly question: number; readonly is_yes: boolean; readonly code?: string }>("Answer");
  const cancel = method<{ readonly session: string }>("Cancel");
  const search = method<{ readonly session: string }>("Search");

  const readers = new Set<() => void>();
  const hearers = new Set<(end: PairingEnd) => void>();
  let state = ASKING;
  let session: string | undefined;
  let over: AbortController | undefined;
  let lastEnd = 0;
  let isClosed = false;

  const tell = (told: AddState) => {
    state = told;
    for (const onChange of [...readers]) onChange();
  };

  const take = (told: AddAnswer) => {
    session = told.session;
    const { ended } = told;
    const isNew = ended !== undefined && ended.number > lastEnd;
    if (isNew) lastEnd = ended.number;
    tell({ kind: "open", isSearching: told.isSearching, found: told.found, pairing: told.pairing, ended });
    if (isNew) for (const hear of [...hearers]) hear(ended);
  };

  const hangUp = () => {
    over?.abort();
    over = undefined;
    session = undefined;
    lastEnd = 0;
  };

  const open = async () => {
    const mine = new AbortController();
    over = mine;
    if (state !== ASKING) tell(ASKING);
    const result = await wire.follow(add, {}, { signal: mine.signal, onProgress: take });
    if (mine.signal.aborted) return;
    // A last answer that is no error is read like any other.
    if (result.kind === "done") take(result.value);
    const ended = state.kind === "open" ? state.ended : undefined;
    hangUp();
    tell({ kind: "ended", reason: endReasonOf(result), ended });
  };

  /** One call on the session, once. */
  const ask = async <P extends object>(of: ServiceMethod<P, unknown>, parameters: (session: string) => P): Promise<BluetoothResult> => {
    if (session === undefined) {
      return state.kind === "asking" ? { kind: "unavailable", reason: "notSent" } : { kind: "refused", reason: "changed" };
    }
    const result = await wire.call(of, parameters(session));
    return result.kind === "done" ? { kind: "done" } : bluetoothFailureOf(result);
  };

  return {
    current: () => state,
    subscribe: (onChange) => {
      // Its own function each time, so that two who pass one and the same are two.
      const reader = () => onChange();
      readers.add(reader);
      if (!isClosed && over === undefined && state === ASKING) void open();
      return () => {
        if (!readers.delete(reader) || readers.size > 0) return;
        // A moment later, as React may take a subscription back and make it again at once.
        queueMicrotask(() => {
          if (readers.size > 0 || isClosed) return;
          hangUp();
          state = ASKING;
        });
      };
    },
    onPairingEnd: (listener) => {
      const hearer = (end: PairingEnd) => listener(end);
      hearers.add(hearer);
      return () => void hearers.delete(hearer);
    },
    pair: (found) => ask(pair, (session) => ({ session, found })),
    answer: async (question, isYes, code) => {
      const result = await ask(answer, (session) => ({ session, question, is_yes: isYes, ...(code !== undefined && { code }) }));
      return result.kind === "refused" && result.reason === "changed" ? { kind: "gone" } : result;
    },
    cancel: () => ask(cancel, (session) => ({ session })),
    searchAgain: async () => {
      if (state.kind !== "ended" || isClosed) return ask(search, (session) => ({ session }));
      if (readers.size === 0) return { kind: "unavailable", reason: "notSent" };
      void open();
      return { kind: "done" };
    },
    close: () => {
      if (isClosed) return;
      isClosed = true;
      const ended = state.kind === "asking" ? undefined : state.ended;
      hangUp();
      tell({ kind: "ended", reason: "closed", ended });
    },
  };
}
