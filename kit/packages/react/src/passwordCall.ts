// A call to one of the system's services that takes passwords (D248, docs/proposals/password-field.md,
// section 3), for `callService` of `@rouge-kit/system` and nobody else. The native part has the passwords'
// texts, so it writes the call and sends it, to the services on its own list only; the connection comes
// back here, for the answer.
import { Password, clearWithRepetitions, keyOf } from "./password.ts";
import { loadHost, type PasswordCallAnswer } from "./platform.ts";

/** Sends the call `method`, its interface's name first. Each password among `parameters` is the text that its
 *  field holds then. It rejects at a mistake in the app's code: a call that is not on the list, or one
 *  whose passwords are not all given so. */
async function send(method: string, parameters: object): Promise<PasswordCallAnswer> {
  const host = loadHost();
  if (!host.callWithPasswords) {
    throw new Error("a call with a password: the native module is older than @rouge-kit/react; build it again");
  }
  const others: Record<string, unknown> = {};
  const keys: Record<string, number> = {};
  for (const [name, value] of Object.entries(parameters)) {
    if (value instanceof Password) {
      keys[name] = keyOf(value);
    } else {
      others[name] = value;
    }
  }
  // What was done to a field in this turn goes out first: a `clear()` just before.
  await undefined;
  return host.callWithPasswords(method, JSON.stringify(others), keys);
}

/** The call is done: the fields it took are emptied, and those that repeat them. */
function clear(parameters: object): void {
  for (const value of Object.values(parameters)) {
    if (value instanceof Password) {
      clearWithRepetitions(value);
    }
  }
}

/** What a `ServiceMethod` that takes passwords has them sent with. */
export const passwordCalls = { send, clear };
export type PasswordCalls = typeof passwordCalls;
