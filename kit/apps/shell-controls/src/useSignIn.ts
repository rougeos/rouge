// The sign-in window's controller (kit/docs/app-structure.md): when the window is there and what it
// opens, and the calls that have the network asked, as the network service's interface file says:
// once after each join and wake, and every 5 seconds while the window is open, never while the screen
// is locked. Nothing here is kept on disk.
import { useCallback, useEffect, useState } from "react";
import { controller } from "@rouge-kit/react";
import { watchLocked } from "@rouge-kit/shell-feed";
import { network, networkSettings, useSystemValue } from "@rouge-kit/system";
import { offerSignIn } from "./signInAsk.ts";
import { followSignIn, NO_SIGN_IN, reopenSignIn } from "./signInModel.ts";

//
// Types.
//

export interface SignInController {
  /** What the window opens. Undefined: there is no window. */
  readonly page: string | undefined;
  /** The Wi-Fi network's name as its owner wrote it, not fit to show as it is. Undefined: a cable. */
  readonly name: string | undefined;
  readonly close: () => void;
}

//
// Constants.
//

const WHILE_OPEN_MS = 5000;
/** A network that asked and is "not known" for this long no longer asks: two more checks fit in it. */
const DOUBT_MS = 2 * WHILE_OPEN_MS;

//
// Controller.
//

export const useSignIn = controller(function useSignIn(): SignInController {
  const read = useSystemValue(network.state);
  const settings = useSystemValue(networkSettings);
  const isCheckOn = settings.kind === "value" && settings.value.isSignInCheckOn;

  const [life, setLife] = useState(NO_SIGN_IN);
  // A reading that is not known leaves all as it is.
  const next = read.kind === "value" ? followSignIn(life, read.value, isCheckOn) : read.kind === "noService" ? NO_SIGN_IN : life;
  if (next !== life) setLife(next);

  // Without the desktop's feed there is no lock, and that is said at once.
  const [isLocked, setIsLocked] = useState(true);
  useEffect(() => {
    const lock = watchLocked(setIsLocked);
    setIsLocked(lock.now !== false);
    return lock.stop;
  }, []);

  const isAsking = isCheckOn && !isLocked && read.kind === "value";
  const isDue = isAsking && next.join !== undefined && !read.value.isChecked;
  useEffect(() => {
    if (isDue) void network.checkInternet();
  }, [isDue, next.join]);

  const isWatched = isAsking && next.page !== undefined;
  useEffect(() => {
    if (!isWatched) return undefined;
    const timer = setInterval(() => void network.checkInternet(), WHILE_OPEN_MS);
    return () => clearInterval(timer);
  }, [isWatched]);

  const close = useCallback(() => setLife((now) => ({ ...now, page: undefined })), []);
  const isDoubted = isWatched && read.value.internet === "unknown";
  useEffect(() => {
    if (!isDoubted) return undefined;
    const timer = setTimeout(close, DOUBT_MS);
    return () => clearTimeout(timer);
  }, [isDoubted, close]);

  // While the window is closed and the network asks, the Wi-Fi menu can open it again.
  const state = isAsking && next.page === undefined && read.value.isChecked && read.value.internet === "signIn" ? read.value : undefined;
  useEffect(() => (state === undefined ? undefined : offerSignIn(() => setLife((now) => reopenSignIn(now, state)))), [state]);

  const wifi = read.kind === "value" && read.value.cable !== "joined" ? read.value.wifi : undefined;

  return { page: next.page, name: wifi?.joined?.name.text, close };
});
