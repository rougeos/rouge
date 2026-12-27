// The system's accounts service, com.rougeos.Accounts (T1813), as Settings asks it to change something of
// an account with the person's own password. That is typed in a `PasswordInput`, and what is given here is
// its handle (`usePassword`): the text goes from the field into the call, and never through JavaScript
// (D248).
//
// What the accounts are is read from the service's own file, not here. Every change says which revision of
// the account the person was looking at, and does nothing once there is a newer one.
//
// A call waits for as long as the service works on it, and goes on when the page that asked has closed.
import type { Password } from "@rouge-kit/react";
import { passwordCalls } from "@rouge-kit/react/password-call";
import { callService, type CallOptions, type ServiceMethod, type ServiceResult } from "./serviceCall.ts";
import { countOf, fieldsOf } from "./serviceRead.ts";

/** Why nothing was done. `notAllowed`: not to this program, or not to this person (any more). `changed`: the
 *  account has changed since `revision`, or is gone: read again. `wrong`, `early`: the password is wrong, or
 *  the next try comes too early (`seconds`). `lastAdministrator`: the computer would have none. `signedIn`:
 *  they are signed in. `value`: `field` cannot be set to that. `taken`: the sign-in name is in use. `space`,
 *  `memory`: the computer has not enough. `busy`: it is somebody else's turn. `repair`: the account needs a
 *  repair first. `failed`: an error, with nothing left of the change.
 *
 *  These come from here: `noPassword`, a field is empty; `notSame`, a new password and its repetition are not
 *  the same; `noService`, there is no such service; `notSent`, it could not be asked; `other`, a refusal that
 *  this file does not know. */
export type AccountRefusal =
  | "notAllowed" | "changed" | "wrong" | "early" | "lastAdministrator" | "signedIn" | "value" | "taken" | "space" | "memory" | "busy"
  | "repair" | "failed" | "noPassword" | "notSame" | "noService" | "notSent" | "other";

export type AccountNotDone =
  | {
      readonly kind: "refused";
      readonly reason: AccountRefusal;
      /** The parameter it is about, by its name in the call here. */
      readonly field?: string;
      /** How long until the next try of a password. */
      readonly seconds?: number;
    }
  /** It may or may not have been done: read again. Never ask again by itself. */
  | { readonly kind: "notKnown" };

/** `revision` is the account's new one. */
export type AccountChange = { readonly kind: "done"; readonly revision: number } | AccountNotDone;

export type AccountRemoval = { readonly kind: "done" } | AccountNotDone;

export interface AccountsService {
  /** Changes one's own password. `password` is the one until now. */
  readonly setPassword: (
    change: { readonly revision: number; readonly password: Password; readonly newPassword: Password },
    options?: CallOptions,
  ) => Promise<AccountChange>;
  /** Removes one's own account. It is done once everything was checked, just before the session ends. */
  readonly removeOwn: (
    account: { readonly revision: number; readonly password: Password },
    options?: CallOptions,
  ) => Promise<AccountRemoval>;
}

const NAME = "com.rougeos.Accounts";
const service = { interface: NAME, socket: { path: "/run/rouge/accounts-ask" } };

const REASONS: Readonly<Record<string, AccountRefusal>> = {
  not_allowed: "notAllowed",
  changed: "changed",
  wrong: "wrong",
  early: "early",
  last_administrator: "lastAdministrator",
  signed_in: "signedIn",
  value: "value",
  taken: "taken",
  space: "space",
  memory: "memory",
  busy: "busy",
  repair: "repair",
  failed: "failed",
};

const setPassword: ServiceMethod<object, { readonly revision: number }> = {
  service, method: "SetPassword", passwords: passwordCalls, timeoutMs: "none", read: (answer) => ({ revision: countOf(fieldsOf(answer).revision) }),
};

const removeOwn: ServiceMethod<object, object> = { service, method: "RemoveOwn", passwords: passwordCalls, timeoutMs: "none", read: () => ({}) };

export const accountsService: AccountsService = {
  setPassword: async ({ revision, password, newPassword }, options) =>
    asEnd(await callService(setPassword, { revision, password, new_password: newPassword }, options), { new_password: "newPassword" }),
  removeOwn: async ({ revision, password }, options) => asEnd(await callService(removeOwn, { revision, password }, options)),
};

/** `names`: the parameters that the service calls otherwise than we do. */
function asEnd<R extends object>(
  result: ServiceResult<R>, names: Readonly<Record<string, string>> = {},
): ({ readonly kind: "done" } & R) | AccountNotDone {
  switch (result.kind) {
    case "done": return { ...result.value, kind: "done" };
    case "failed": {
      if (result.error === `${NAME}.NotKnown`) return { kind: "notKnown" };
      const { reason, field, seconds } = result.parameters;
      return {
        kind: "refused",
        reason: (result.error === `${NAME}.Refused` && typeof reason === "string" && REASONS[reason]) || "other",
        ...(typeof field === "string" && { field: names[field] ?? field }),
        ...(typeof seconds === "number" && { seconds }),
      };
    }
    case "notSent": {
      const { reason } = result;
      const isOurs = reason === "noPassword" || reason === "notSame" || reason === "noService" || reason === "notAllowed" || reason === "busy";
      return { kind: "refused", reason: isOurs ? reason : "notSent" };
    }
    default: return { kind: "notKnown" };
  }
}
