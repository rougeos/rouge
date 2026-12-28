// The networks near by, for as long as the component that calls this is on screen. The computer looks
// around only while somebody does: call it where the list is drawn, not in what outlives the list.
import { useSyncExternalStore } from "react";
import { network, type NearbyNetworks, type Network } from "./network.ts";

export interface NearbyList {
  readonly nearby: NearbyNetworks;
  /** After an end: looks once more. */
  readonly askAgain: () => void;
}

export function useNearbyNetworks(of: Network = network): NearbyList {
  const nearby = useSyncExternalStore(of.nearby.subscribe, of.nearby.current);
  return { nearby, askAgain: of.nearby.askAgain };
}
