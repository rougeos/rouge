// Puts the computer to sleep (T2200). It locks nothing: the desktop locks first.
import { current, watch, write } from "./family.ts";
import { loginSession, type SessionWork } from "./sources.ts";

export type SleepResult =
  /** The login service has taken it. */
  | { readonly kind: "done" }
  /** It will not: the apps that hold it, and whether something else does. Both empty where it gives
   *  no line as its reason. */
  | ({ readonly kind: "refused" } & SessionWork)
  /** Nothing was asked: there is no service, or no helper. */
  | { readonly kind: "unavailable" }
  /** Asked, and no answer was heard. */
  | { readonly kind: "unknown" };

/** Asks the login service to sleep, with no question for a password. */
export async function suspendComputer(): Promise<SleepResult> {
  // The helper runs while its source is watched.
  const unwatch = watch(loginSession.sleep, () => {});
  try {
    const result = await write(loginSession.sleep, true);
    if (result.kind === "refused") {
      const holders = current(loginSession.sleep);
      return { kind: "refused", ...(holders.kind === "value" ? holders.value : { apps: [], hasOthers: false }) };
    }
    return { kind: result.kind === "done" || result.kind === "unavailable" ? result.kind : "unknown" };
  } finally {
    unwatch();
  }
}
