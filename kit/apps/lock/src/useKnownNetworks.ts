// The networks near by that the computer has saved, and the one that it is on, while the bar's menu of them is
// open and no longer (T2219). Their names are shown to whoever pressed on the sign, and are read and kept only for
// that long. One that would need a password is not there, and one that has none only while the computer is on no
// network: joinAtLock.ts of the desktop's program has the reason, and the last word.
import { useRef } from "react";
import { controller } from "@rouge-kit/react";
import { wifiRows, type WifiRow } from "@rouge-kit/shell-controls/wifiModel";
import { isUnconnected, network, useNearbyNetworks, useSystemValue } from "@rouge-kit/system";

//
// Types.
//

export interface KnownNetworksController {
  /** What is not to be joined any more stays, and is gone: no row moves under the pointer. */
  readonly rows: readonly WifiRow[];
  /** `looking`: the first look around is not over, and an empty list says nothing yet. */
  readonly look: "looking" | "done" | "failed";
}

//
// Controller.
//

export const useKnownNetworks = controller(function useKnownNetworks(isOpen: boolean): KnownNetworksController {
  const read = useSystemValue(isOpen ? network.state : undefined);
  const { nearby } = useNearbyNetworks(network, isOpen);
  const shown = useRef<readonly WifiRow[]>([]);
  // (Before it is read none is shown: the one that it is on is the first.)
  const state = read.kind === "value" ? read.value : undefined;
  const isOpenToo = state !== undefined && isUnconnected(state);
  const seen = state && nearby.kind === "list" ? nearby.networks : [];
  const offered = seen.filter(n => n.savedId !== undefined && !n.hasWrongPassword && (n.security !== "open" || isOpenToo));
  shown.current = isOpen ? wifiRows(shown.current, offered, state?.wifi?.joined) : [];
  const isLooking = state === undefined || nearby.kind === "asking" || (nearby.kind === "list" && nearby.isLooking);

  return { rows: shown.current, look: nearby.kind === "ended" ? "failed" : isLooking ? "looking" : "done" };
});
