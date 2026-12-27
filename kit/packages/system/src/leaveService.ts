// Sign out, restart and shut down: the base's service (os/services/leave/README.md), for the
// desktop's one program. It refuses a sandboxed app and whoever is not the person at the screen.
//
// The first answer can be the last. After "begun" the call stays open and, when all goes well, nothing
// more comes: the program ends with its session. So a call that is lost after "begun" is not a
// failure, only an end that was not seen (`closedAfterBegun`). Nothing is ever asked again from here.
//
// The names and texts in an answer are other people's words: plain text, and in no log.
import { followService, type CallOptions, type NotSentReason, type ServiceMethod, type ServiceResult, type UnknownReason } from "./serviceCall.ts";
import { countOf, fieldsOf, listOf, oneOf, textOf } from "./serviceRead.ts";

const service = { interface: "com.rougeos.Leave", socket: { path: "/run/rouge-leave/socket" } } as const;

/** Longer than the 25 s a first answer may take, and than the 45 s after "begun" in which a last one
 *  may still come. */
const TIMEOUT_MS = 60_000;

/** `begun`: the computer is on its way down, or the person out. Any other state is one to wait through. */
export interface LeaveState {
  readonly state: string;
}

function method(name: "SignOut" | "Restart" | "ShutDown"): ServiceMethod<Record<string, never>, LeaveState> {
  return { service, method: name, timeoutMs: TIMEOUT_MS, read: (parameters) => ({ state: textOf(fieldsOf(parameters).state) }) };
}

export const leaveService = { signOut: method("SignOut"), restart: method("Restart"), shutDown: method("ShutDown") } as const;

/** How long after "begun" the desktop takes its cover away by itself, when the call has said no more
 *  (the service's page). */
export const LEAVE_COVER_MS = { signOut: 45_000, restart: 35_000, shutDown: 35_000 } as const;

/** What holds a restart: the holder's own words. */
export interface LeaveHolder {
  readonly who: string;
  readonly why: string;
}

/** `unknown`: nothing was begun, and it may be tried again. `refused`: nothing was begun, and trying
 *  again will not help. `notYet`: it may still happen. `signOutFailed`, `stillSignedIn` and
 *  `takenBack` come after "begun". `not-known`: a reason that is newer than this. */
export type LeaveFailure = "unknown" | "refused" | "notYet" | "signOutFailed" | "stillSignedIn" | "takenBack" | "not-known";

const FAILURES = ["unknown", "refused", "notYet", "signOutFailed", "stillSignedIn", "takenBack"] as const;

/** How a call ended, when the caller is still there to hear it. */
export type LeaveEnd =
  | { readonly kind: "held"; readonly holders: readonly LeaveHolder[] }
  /** Others are signed in: their account names, and how many more there are beside those. Nothing
   *  was begun. */
  | { readonly kind: "administratorNeeded"; readonly people: readonly string[]; readonly more: number }
  | { readonly kind: "notAllowed" }
  | { readonly kind: "badRequest" }
  | { readonly kind: "failed"; readonly reason: LeaveFailure }
  /** An error that is newer than this: it does not happen. */
  | { readonly kind: "otherError" }
  /** Nothing reached the service. */
  | { readonly kind: "notSent"; readonly reason: NotSentReason }
  /** The call went out and no answer says what came of it, and none said "begun". A connection closed
   *  without a word is `closed`: it may be tried again. */
  | { readonly kind: "noAnswer"; readonly reason: UnknownReason }
  /** Lost after "begun": the restart is going on, or the service has ended. */
  | { readonly kind: "closedAfterBegun" };

export interface LeaveOptions extends CallOptions {
  /** The service said "begun": cover the screen now, and at nothing else. */
  readonly onBegun: () => void;
}

/** Signs out, restarts or shuts down (`leaveService.restart`). It resolves only if the caller is still
 *  there to be told how it ended. */
export async function leave(call: ServiceMethod<Record<string, never>, LeaveState>, options: LeaveOptions): Promise<LeaveEnd> {
  let isBegun = false;
  const state = ({ state }: LeaveState) => {
    if (state !== "begun" || isBegun) return;
    isBegun = true;
    options.onBegun();
  };
  const result = await followService(call, {}, { signal: options.signal, onProgress: state });
  return endOf(result, isBegun, state);
}

function endOf(result: ServiceResult<LeaveState>, isBegun: boolean, onState: (state: LeaveState) => void): LeaveEnd {
  if (result.kind === "failed") return errorOf(result.error, result.parameters);
  if (isBegun) return { kind: "closedAfterBegun" };
  switch (result.kind) {
    case "notSent":
      return { kind: "notSent", reason: result.reason };
    case "unknown":
      return { kind: "noAnswer", reason: result.reason };
    case "done":
      // A last answer that is no error. Only "begun" says anything.
      if (result.value.state !== "begun") return { kind: "noAnswer", reason: "unreadable" };
      onState(result.value);
      return { kind: "closedAfterBegun" };
  }
}

function errorOf(error: string, parameters: Readonly<Record<string, unknown>>): LeaveEnd {
  const name = error.startsWith(`${service.interface}.`) ? error.slice(service.interface.length + 1) : "";
  try {
    switch (name) {
      case "Held":
        return {
          kind: "held",
          holders: listOf(parameters.lines, (line) => {
            const { who, why } = fieldsOf(line);
            return { who: textOf(who), why: textOf(why) };
          }),
        };
      case "AdministratorNeeded":
        return { kind: "administratorNeeded", people: listOf(parameters.people, textOf), more: countOf(parameters.more) };
      case "NotAllowed":
        return { kind: "notAllowed" };
      case "BadRequest":
        return { kind: "badRequest" };
      case "Failed":
        return { kind: "failed", reason: oneOf(parameters.reason, FAILURES) };
    }
  } catch {
    return { kind: "noAnswer", reason: "unreadable" };
  }
  return { kind: "otherError" };
}
