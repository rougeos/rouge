// The sign-in window's life (T2161): it opens by itself once for each join when the network asks for a
// sign-in, and closes when the network no longer asks. No words here.
import type { NetworkState } from "@rouge-kit/system";
import { signInAddress } from "./signInAddress.ts";

export interface SignInLife {
  /** What the computer is joined to; undefined: nothing. */
  readonly join: string | undefined;
  /** The window has opened for this join, and does not open for it again. */
  readonly isSpent: boolean;
  /** What the window opens, kept as it was when it opened. Undefined: it is closed. */
  readonly page: string | undefined;
}

export const NO_SIGN_IN: SignInLife = { join: undefined, isSpent: false, page: undefined };

export function joinOf({ cable, wifi }: NetworkState): string | undefined {
  const joined = wifi?.joined;
  if (cable !== "joined" && joined === undefined) return undefined;
  return `${cable === "joined"}:${joined ? `${joined.security}:${joined.name.bytes}` : ""}`;
}

/** The life after the state as it is now; `before` itself where nothing changed. A join is new where the
 *  computer is joined to something else, or where the service has taken away what it had found: after a
 *  join, also of the same network again, and after a sleep. */
export function followSignIn(before: SignInLife, state: NetworkState, isCheckOn: boolean): SignInLife {
  const join = joinOf(state);
  const isNew = join !== before.join || !state.isChecked;
  // "Not known" from a network that asked can be one check that failed: the window stays, and the
  // controller closes it where the answer stays (useSignIn.ts).
  if (!isNew && isCheckOn && before.page !== undefined && state.internet === "unknown") return before;
  const wasSpent = !isNew && before.isSpent;
  const isWanted = isCheckOn && join !== undefined && state.isChecked && state.internet === "signIn";
  const page = !isWanted ? undefined : wasSpent ? before.page : signInAddress(state.signInPage);
  const isSpent = wasSpent || isWanted;
  return join === before.join && isSpent === before.isSpent && page === before.page ? before : { join, isSpent, page };
}

/** The window again for the same join, at the person's word, while the network still asks. */
export function reopenSignIn(before: SignInLife, state: NetworkState): SignInLife {
  const isWanted = state.isChecked && state.internet === "signIn" && joinOf(state) === before.join;
  return isWanted && before.page === undefined ? { ...before, page: signInAddress(state.signInPage) } : before;
}
