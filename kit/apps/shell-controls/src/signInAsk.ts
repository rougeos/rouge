// The way back to a sign-in window that was closed (T2161): the window's controller offers it while
// the network asks and the window is closed, and the Wi-Fi menu has a row for it while it is offered.
// Where no window is mounted, nothing is offered.
import { useSyncExternalStore } from "react";

let offered: (() => void) | undefined;
const followers = new Set<() => void>();

function set(open: (() => void) | undefined) {
  offered = open;
  for (const follower of followers) follower();
}

function follow(follower: () => void) {
  followers.add(follower);
  return () => void followers.delete(follower);
}

/** Offers `open` until the returned call. */
export function offerSignIn(open: () => void): () => void {
  set(open);
  return () => set(undefined);
}

const current = () => offered;

/** Opens the sign-in window again. Undefined: there is none to open. */
export const useOpenSignIn = (): (() => void) | undefined => useSyncExternalStore(follow, current, current);
