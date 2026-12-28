// The networks near by that the computer has saved, and the one that it is on, while the bar's menu of them is
// open and no longer (T2219). Their names are shown to whoever pressed on the sign, and are kept nowhere. One
// that would need a password is not there.
import { useRef } from "react";
import { controller } from "@rouge-kit/react";
import { wifiRows, type WifiRow } from "@rouge-kit/shell-controls/wifiModel";
import { network, useNearbyNetworks, useSystemValue } from "@rouge-kit/system";

//
// Types.
//

export interface KnownNetworksController {
  readonly rows: readonly WifiRow[];
  /** The first look around is not over: an empty list says nothing yet. */
  readonly isLooking: boolean;
}

//
// Controller.
//

export const useKnownNetworks = controller(function useKnownNetworks(isOpen: boolean): KnownNetworksController {
  const read = useSystemValue(network.state);
  const { nearby } = useNearbyNetworks(network, isOpen);
  const shown = useRef<readonly WifiRow[]>([]);
  const seen = nearby.kind === "list" ? nearby.networks.filter(n => n.savedId !== undefined && !n.hasWrongPassword) : [];
  shown.current = isOpen ? wifiRows(shown.current, seen, read.kind === "value" ? read.value.wifi?.joined : undefined) : [];

  return { rows: shown.current, isLooking: nearby.kind === "asking" || (nearby.kind === "list" && nearby.isLooking) };
});
