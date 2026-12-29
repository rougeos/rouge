// The computer's networks, as the desktop and Settings ask for them (T1897): the base's network
// service (T898, com.rougeos.Network in os/services/network), which alone knows what manages the
// networks underneath. `network.state` is how things are (useSystemValue), `useNearbyNetworks` the
// networks near by while somebody shows them, and `join`, `joinWithPassword`, `leave`, `setWifi` and `checkInternet` what
// can be asked.
//
// A screen shows the state, never what a call said: the service writes the file before it answers,
// and a call here reads that file again before it resolves. It waits two seconds for that and no
// longer (stateFile.ts), so a call can resolve while the state still shows what was before it.
//
// No password passes through here: `join` ends as `needsPassword` where one is needed, and sends nothing.
// `joinWithPassword` takes the handle of a native field (`usePassword`, D248), whose text the framework's
// native part alone has and sends.
//
// The names of networks say where the computer is: they are in no log line and no error.
import type { Password } from "@rouge-kit/react";
import { passwordCalls, type PasswordCalls } from "@rouge-kit/react/password-call";
import {
  connectionOf, followNetworkState, readBars, readName, readNetworkStateOnce, readSecurity,
  type FollowedState, type NetworkBars, type NetworkConnection, type NetworkName, type NetworkSecurity, type NetworkState,
} from "./networkState.ts";
import { reread } from "./stateFile.ts";
import { callService, followService, type CallOptions, type ServiceMethod, type ServiceResult } from "./serviceCall.ts";
import { callFailureOf, wordOf } from "./serviceEnd.ts";
import { fieldsOf, listOf, textOf, truthOf } from "./serviceRead.ts";
import type { OwnSource } from "./sources.ts";

export interface SeenNetwork {
  readonly name: NetworkName;
  readonly security: NetworkSecurity;
  /** Of the nearest of its base stations. */
  readonly bars: NetworkBars;
  /** Of a saved one, as in `NetworkState`. */
  readonly savedId: string | undefined;
  /** The password that is kept did not work at the last try. */
  readonly hasWrongPassword: boolean;
}

export type NearbyEndReason =
  | "off" | "noDevice" | "heldOff" | "notRunning" | "busy" | "failed" | "notAllowed" | "noService"
  /** The connection ended, or what came on it was not an answer. */
  | "lost"
  | "other";

export type NearbyNetworks =
  /** Asked, and no answer yet. */
  | { readonly kind: "asking" }
  | {
      readonly kind: "list";
      /** The strongest first. */
      readonly networks: readonly SeenNetwork[];
      /** The first look around is not over: a missing network, or an empty list, says nothing yet. */
      readonly isLooking: boolean;
      /** False: there are more than are shown. */
      readonly isComplete: boolean;
    }
  /** Nothing looks around any more, and nothing asks again until somebody does. */
  | { readonly kind: "ended"; readonly reason: NearbyEndReason };

/** One look around for all who show the list, from the first to the last. The list goes with the
 *  last. */
export interface NearbySource {
  readonly subscribe: (onChange: () => void) => () => void;
  readonly current: () => NearbyNetworks;
  /** After an end: looks once more. */
  readonly askAgain: () => void;
}

/** What to join: a `SeenNetwork`, or an open one by a name that was typed. */
export interface JoinTarget {
  readonly name: Pick<NetworkName, "bytes">;
  readonly security: NetworkSecurity;
  readonly savedId: string | undefined;
  readonly hasWrongPassword: boolean;
}

export type RefusedReason =
  | "notAllowed"
  /** Another person saved the network, and this one is no administrator (D465). */
  | "notAdministrator"
  | "changed" | "value" | "unsupported" | "full" | "other";
export type UnavailableReason =
  | "noDevice" | "off" | "heldOff" | "notRunning" | "busy" | "failed" | "noService"
  /** The call did not go out. */
  | "notSent"
  | "other";
export type NotJoinedReason =
  | "wrongPassword" | "outOfReach" | "refused" | "noAddress" | "timedOut" | "interrupted" | "other"
  /** Another join, or `leave`, took its place. The one that took it may itself have been turned
   *  down. */
  | "replaced";

/** How a request ended that was not done. */
export type NetworkFailure =
  /** Not accepted: what was asked was not done. A join asked for before it may still be under way,
   *  or may have been ended by it (one that is turned down only after the computer has looked
   *  around): the state says which. The same holds for `unavailable`. */
  | { readonly kind: "refused"; readonly reason: RefusedReason }
  /** It cannot be done now: what was asked was not done. */
  | { readonly kind: "unavailable"; readonly reason: UnavailableReason }
  /** It may or may not have happened. The state says what is so; nothing is sent again. */
  | { readonly kind: "notKnown" };

export type NetworkResult = { readonly kind: "done" } | NetworkFailure;

export type JoinResult =
  /** `isSaved` false: joined, and it could not be saved. */
  | { readonly kind: "done"; readonly isSaved: boolean }
  /** Nothing was sent. */
  | { readonly kind: "needsPassword" }
  /** It was tried: nothing was saved or changed. */
  | { readonly kind: "notJoined"; readonly reason: NotJoinedReason }
  | NetworkFailure;

/** A network that the computer has saved, near by or not. */
export interface SavedNetwork {
  readonly savedId: string;
  readonly security: NetworkSecurity;
  /** The computer joins it with nobody asking, where it is on no other. */
  readonly isJoinedByItself: boolean;
}

export interface Network {
  readonly state: OwnSource<NetworkState>;
  /** What of the state names no network, for a screen that anybody can read. */
  readonly connection: OwnSource<NetworkConnection>;
  /** The state read now, for an answer that hangs on it. Undefined: not known. */
  readonly stateNow: () => Promise<NetworkState | undefined>;
  /** Undefined: the service does not say. */
  readonly saved: () => Promise<readonly SavedNetwork[] | undefined>;
  readonly nearby: NearbySource;
  /** May take 75 seconds; a new one ends the one before. */
  readonly join: (target: JoinTarget) => Promise<JoinResult>;
  /** The same of a saved one, by its `savedId` alone, with the password that is kept. */
  readonly joinSaved: (savedId: string) => Promise<JoinResult>;
  /** Joins with what was typed in the password's field: a network that is not saved, or a saved one with a
   *  new password. With an empty field, or none, it ends as `needsPassword` and nothing is sent: never the
   *  saved password in its place. For an open network nothing is sent either. */
  readonly joinWithPassword: (target: JoinTarget, password: Password) => Promise<JoinResult>;
  /** Leaves the Wi-Fi network, or gives up the join under way. */
  readonly leave: () => Promise<NetworkResult>;
  /** Wi-Fi on or off, for the whole computer. */
  readonly setWifi: (isOn: boolean) => Promise<NetworkResult>;
  /** Has the network asked now whether it wants a sign-in page; the answer is in `state`. When to call
   *  it is in the service's interface file. */
  readonly checkInternet: () => Promise<NetworkResult>;
}

export interface NetworkPlaces {
  /** The state file. */
  readonly file: string;
  readonly socket: string;
}

const NAME = "com.rougeos.Network";
/** The service ends a join within 75 s, and the other two within 15. */
const JOIN_MS = 90_000;
const CALL_MS = 20_000;
/** The first answer to `Look` comes at once; the next ones when something changes, which may be never. */
const FIRST_LOOK_MS = 10_000;
/** Of `Look` and of `ListSaved`. */
const MAX_LIST_BYTES = 256 * 1024;

const REFUSED: Readonly<Record<string, RefusedReason>> = {
  not_allowed: "notAllowed", not_administrator: "notAdministrator", changed: "changed", value: "value",
  unsupported: "unsupported", full: "full",
};
const UNAVAILABLE: Readonly<Record<string, UnavailableReason>> = {
  no_device: "noDevice", off: "off", held_off: "heldOff", not_running: "notRunning", busy: "busy", failed: "failed",
};
const NOT_JOINED: Readonly<Record<string, NotJoinedReason>> = {
  wrong_password: "wrongPassword", out_of_reach: "outOfReach", refused: "refused", no_address: "noAddress",
  timed_out: "timedOut", replaced: "replaced", interrupted: "interrupted",
};

function failureOf(result: Exclude<ServiceResult<unknown>, { readonly kind: "done" }>): NetworkFailure | Extract<JoinResult, { kind: "notJoined" }> {
  if (result.kind === "failed" && result.error === `${NAME}.NotJoined`) return { kind: "notJoined", reason: wordOf(NOT_JOINED, result.parameters.reason) };
  return callFailureOf(result, NAME, REFUSED, UNAVAILABLE);
}

function readSeen(v: unknown): SeenNetwork {
  const o = fieldsOf(v);
  return {
    name: readName(o.name),
    security: readSecurity(o.security),
    bars: readBars(o.bars),
    savedId: o.network === undefined ? undefined : textOf(o.network),
    hasWrongPassword: o.wrong_password === undefined ? false : truthOf(o.wrong_password),
  };
}

function readSaved(v: unknown): SavedNetwork {
  const o = fieldsOf(v);
  return { savedId: textOf(o.network), security: readSecurity(o.security), isJoinedByItself: truthOf(o.join_by_itself) };
}

function readLook(v: unknown): NearbyNetworks {
  const o = fieldsOf(v);
  return { kind: "list", networks: listOf(o.networks, readSeen), isLooking: truthOf(o.is_looking), isComplete: truthOf(o.is_complete) };
}

function endReasonOf(result: ServiceResult<unknown>): NearbyEndReason {
  if (result.kind === "done" || result.kind === "unknown") return "lost";
  const failure = failureOf(result);
  if (failure.kind === "notKnown" || failure.kind === "notJoined") return "other";
  return failure.reason === "notSent" ? "lost"
    : failure.reason === "notAdministrator" || failure.reason === "changed" || failure.reason === "value" || failure.reason === "unsupported" || failure.reason === "full" ? "other"
    : failure.reason;
}

const ASKING: NearbyNetworks = { kind: "asking" };

function nearbyOver(look: ServiceMethod<Record<string, never>, NearbyNetworks>): NearbySource {
  const listeners = new Set<() => void>();
  let value = ASKING;
  let over: AbortController | undefined;

  const tell = (told: NearbyNetworks) => {
    value = told;
    for (const onChange of [...listeners]) onChange();
  };

  const ask = async () => {
    if (over !== undefined) return;
    const mine = new AbortController();
    over = mine;
    if (value !== ASKING) tell(ASKING);
    const result = await followService(look, {}, { signal: mine.signal, onProgress: tell });
    if (mine.signal.aborted) return;
    over = undefined;
    tell({ kind: "ended", reason: endReasonOf(result) });
  };

  return {
    current: () => value,
    askAgain: () => {
      if (listeners.size > 0) void ask();
    },
    subscribe: (onChange) => {
      // Its own function each time, so that two who pass one and the same are two.
      const listener = () => onChange();
      listeners.add(listener);
      void ask();
      return () => {
        if (!listeners.delete(listener) || listeners.size > 0) return;
        over?.abort();
        over = undefined;
        value = ASKING;
      };
    },
  };
}

/** The service at `places`: for a test, those of a stand-in (`startFakeNetwork`). An app takes
 *  `network`. `passwords` sends the calls that take one, and only the service's own address is on its
 *  list; a stand-in has none, and is sent the handle, which says no more than whether something was typed. */
export function networkAt({ file, socket }: NetworkPlaces, passwords?: PasswordCalls): Network {
  const service = { interface: NAME, socket: { path: socket } };
  const join: ServiceMethod<{ readonly name: string; readonly security: "open" }, boolean> = {
    service, method: "Join", timeoutMs: JOIN_MS, read: (v) => fieldsOf(v).network !== undefined,
  };
  const joinKept: ServiceMethod<{ readonly network: string }, boolean> = {
    service, method: "JoinSaved", timeoutMs: JOIN_MS, read: (v) => fieldsOf(v) !== undefined,
  };
  // `password_saved`, since a network that is saved already can be joined and its new password not be kept.
  const isKept = (v: unknown) => truthOf(fieldsOf(v).password_saved);
  const joinNew: ServiceMethod<{ readonly name: string; readonly security: "password"; readonly password: Password }, boolean> = {
    service, method: "Join", read: isKept, passwords,
  };
  const joinAnew: ServiceMethod<{ readonly network: string; readonly password: Password }, boolean> = {
    service, method: "JoinSaved", read: isKept, passwords,
  };
  const leave: ServiceMethod<Record<string, never>, unknown> = { service, method: "Leave", timeoutMs: CALL_MS, read: fieldsOf };
  const setWifi: ServiceMethod<{ readonly on: boolean }, unknown> = { service, method: "SetWifi", timeoutMs: CALL_MS, read: fieldsOf };
  const check: ServiceMethod<Record<string, never>, unknown> = { service, method: "CheckInternet", timeoutMs: CALL_MS, read: fieldsOf };
  const look: ServiceMethod<Record<string, never>, NearbyNetworks> = {
    service, method: "Look", read: readLook, isSubscription: true, timeoutMs: FIRST_LOOK_MS, maxBytes: MAX_LIST_BYTES,
  };

  const listSaved: ServiceMethod<Record<string, never>, readonly SavedNetwork[]> = {
    service, method: "ListSaved", timeoutMs: CALL_MS, maxBytes: MAX_LIST_BYTES, read: (v) => listOf(fieldsOf(v).networks, readSaved),
  };

  const following = new Set<FollowedState>();
  const sourceOf = <T>(name: string, of: (state: NetworkState) => T): OwnSource<T> => ({
    family: `${name} ${file}`,
    name,
    observe: (onValue, onNoService, onUnknown) => {
      const followed = followNetworkState(file, of, onValue, onNoService, onUnknown);
      following.add(followed);
      return () => {
        following.delete(followed);
        followed.end();
      };
    },
  });

  /** One call, once: its end is told when the state shows what it did. */
  const call = async <P extends object, R>(method: ServiceMethod<P, R>, parameters: P, options?: CallOptions) => {
    const result = await callService(method, parameters, options);
    // Nothing reached the service, so there is nothing new to read.
    if (result.kind !== "notSent") {
      // So a call can say done while the screen still shows the state before it, until that reading comes.
      await reread(following);
    }
    return result;
  };

  const plain = async <P extends object>(method: ServiceMethod<P, unknown>, parameters: P): Promise<NetworkResult> => {
    const result = await call(method, parameters);
    if (result.kind === "done") return { kind: "done" };
    const failure = failureOf(result);
    // Only a join ends so.
    return failure.kind === "notJoined" ? { kind: "notKnown" } : failure;
  };

  const joinSaved = async (savedId: string): Promise<JoinResult> => {
    const result = await call(joinKept, { network: savedId });
    return result.kind === "done" ? { kind: "done", isSaved: result.value } : failureOf(result);
  };

  return {
    state: sourceOf("network.state", (state) => state),
    connection: sourceOf("network.connection", connectionOf),
    stateNow: async () => {
      const read = await readNetworkStateOnce(file);
      return read.kind === "value" ? read.value : undefined;
    },
    saved: async () => {
      const result = await callService(listSaved, {});
      return result.kind === "done" ? result.value : undefined;
    },
    nearby: nearbyOver(look),
    joinSaved,
    join: async ({ name, security, savedId, hasWrongPassword }) => {
      if (hasWrongPassword || (savedId === undefined && security === "password")) return { kind: "needsPassword" };
      if (savedId === undefined && security !== "open") return { kind: "refused", reason: "unsupported" };
      if (savedId !== undefined) return joinSaved(savedId);
      const result = await call(join, { name: name.bytes, security: "open" });
      return result.kind === "done" ? { kind: "done", isSaved: result.value } : failureOf(result);
    },
    joinWithPassword: async ({ name, security, savedId }, password) => {
      if (security !== "password") return { kind: "refused", reason: security === "open" ? "value" : "unsupported" };
      // A call with a password has no time limit of its own.
      const late = new AbortController();
      const timer = setTimeout(() => late.abort(), JOIN_MS);
      try {
        const result = savedId === undefined
          ? await call(joinNew, { name: name.bytes, security: "password", password }, { signal: late.signal })
          : await call(joinAnew, { network: savedId, password }, { signal: late.signal });
        if (result.kind === "done") return { kind: "done", isSaved: result.value };
        if (result.kind === "notSent" && result.reason === "noPassword") return { kind: "needsPassword" };
        return failureOf(result);
      } finally {
        clearTimeout(timer);
      }
    },
    leave: () => plain(leave, {}),
    checkInternet: () => plain(check, {}),
    setWifi: (isOn) => plain(setWifi, { on: isOn }),
  };
}

/** Where the service is. */
export const network: Network = networkAt({ file: "/run/rouge/network/state.json", socket: "/run/rouge-network/socket" }, passwordCalls);
