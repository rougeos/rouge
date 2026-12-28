// A call to one of the system's services that takes passwords (D248, docs/proposals/password-field.md,
// section 3), for `callService` of `@rouge-kit/system` and nobody else. The native part has the passwords'
// texts, so it writes the call and sends it, to the services on its own list only; the connection comes
// back here, for the answer.
import { Password, fieldsOf, nameOf, type PasswordField } from "./password.ts";
import { loadHost, type PasswordCallAnswer, type PasswordFieldName } from "./platform.ts";

export interface PasswordCallSent extends PasswordCallAnswer {
  /** The call is done: the fields it took are emptied, and those that repeat them. Another that has come for
   *  the same password since is not. After a refusal they keep what was typed, on purpose: the person corrects
   *  one letter. */
  readonly clear: () => void;
  /** Wipes the recovery key that came with the answer, if one did. Whoever has this result owns the key until
   *  it has handed it on: every other way out calls this. */
  readonly drop: () => void;
}

const nothing = () => {};

/** Sends the call `method`, its interface's name first. Each password among `parameters` is the text that its
 *  field holds once this turn's work is done. It rejects at a mistake in the app's code: a call that is not on
 *  the list, or one whose passwords are not all given so.
 *
 *  Of a call that makes a recovery key it resolves once the service has answered, unless `signal` aborts
 *  first: the connection is then ended. Aborted before it is sent, nothing is. */
async function send(method: string, parameters: object, signal?: AbortSignal): Promise<PasswordCallSent> {
  const host = loadHost();
  // Nothing is sent by a module that could not keep a key from the app.
  if (!host.callWithPasswords || !host.passwordCallWait) {
    throw new Error("a call with a password: the native module is older than @rouge-kit/react; build it again");
  }
  // Which passwords, as the caller has it now: the object is the caller's, to change.
  const given = Object.entries(parameters);
  // What was done to a field in this turn goes out first: a `clear()` just before.
  await undefined;
  const others: Record<string, unknown> = {};
  const names: Record<string, readonly PasswordFieldName[]> = {};
  const taken = new Set<PasswordField>();
  for (const [name, value] of given) {
    if (!(value instanceof Password)) {
      others[name] = value;
      continue;
    }
    const fields = fieldsOf(value);
    if (fields.length === 0) {
      return { reason: "noPassword", clear: nothing, drop: nothing };
    }
    names[name] = fields.map(nameOf);
    for (const field of fields) taken.add(field);
  }
  const json = JSON.stringify(others);
  if (signal?.aborted) return { reason: "noConnection", clear: nothing, drop: nothing };
  const wait = host.passwordCallWait();
  const cancel = () => host.cancelPasswordCall?.(wait);
  signal?.addEventListener("abort", cancel);
  try {
    const answer = await host.callWithPasswords(method, json, names, wait);
    const key = /^\{"parameters":\{"recovery_key":(\d+)\}\}$/.exec(answer.answer ?? "")?.[1];
    return {
      ...answer,
      clear: () => { for (const field of taken) field.clear(); },
      drop: key ? () => host.forgetRecoveryKey?.(Number(key)) : nothing,
    };
  } catch (error) {
    // The native part may not have taken the call: its wait ends here.
    cancel();
    throw error;
  } finally {
    signal?.removeEventListener("abort", cancel);
  }
}

/** What a `ServiceMethod` that takes passwords has them sent with. */
export const passwordCalls = { send };
export type PasswordCalls = typeof passwordCalls;
