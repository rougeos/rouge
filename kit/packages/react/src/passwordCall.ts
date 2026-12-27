// A call to one of the system's services that takes passwords (D248, docs/proposals/password-field.md,
// section 3), for `callService` of `@rouge-kit/system` and nobody else. The native part has the passwords'
// texts, so it writes the call and sends it, to the services on its own list only; the connection comes
// back here, for the answer.
import { Password, fieldOf, type PasswordField } from "./password.ts";
import { loadHost, type PasswordCallAnswer, type PasswordFieldName } from "./platform.ts";

export interface PasswordCallSent extends PasswordCallAnswer {
  /** The call is done: the fields it took are emptied, and those that repeat them. Another that has come for
   *  the same password since is not. */
  readonly clear: () => void;
}

/** Sends the call `method`, its interface's name first. Each password among `parameters` is the text that its
 *  field holds then. It rejects at a mistake in the app's code: a call that is not on the list, or one
 *  whose passwords are not all given so. */
async function send(method: string, parameters: object): Promise<PasswordCallSent> {
  const host = loadHost();
  if (!host.callWithPasswords) {
    throw new Error("a call with a password: the native module is older than @rouge-kit/react; build it again");
  }
  // What was done to a field in this turn goes out first: a `clear()` just before.
  await undefined;
  const others: Record<string, unknown> = {};
  const names: Record<string, PasswordFieldName> = {};
  const taken = new Set<PasswordField>();
  for (const [name, value] of Object.entries(parameters)) {
    if (!(value instanceof Password)) {
      others[name] = value;
      continue;
    }
    const field = fieldOf(value);
    if (!field) {
      return { reason: "noPassword", clear: () => {} };
    }
    names[name] = field.name;
    for (const one of field.all) taken.add(one);
  }
  const answer = await host.callWithPasswords(method, JSON.stringify(others), names);
  return { ...answer, clear: () => { for (const field of taken) field.clear(); } };
}

/** What a `ServiceMethod` that takes passwords has them sent with. */
export const passwordCalls = { send };
export type PasswordCalls = typeof passwordCalls;
