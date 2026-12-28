// The networks near by, for as long as the component that calls this is on screen, and while it says
// it shows them. The computer looks around only while somebody does.
import { useSyncExternalStore } from "react";
import { network, type NearbyNetworks, type Network } from "./network.ts";

const noLook = () => () => {};
const ASKING: NearbyNetworks = { kind: "asking" };
const notAsked = () => ASKING;

export interface NearbyList {
  readonly nearby: NearbyNetworks;
  /** After an end: looks once more. */
  readonly askAgain: () => void;
}

/** A list that ended stays ended: `isLooking` false and then true asks once more, as `askAgain` does. */
export function useNearbyNetworks(of: Network = network, isLooking = true): NearbyList {
  const nearby = useSyncExternalStore(isLooking ? of.nearby.subscribe : noLook, isLooking ? of.nearby.current : notAsked);
  return { nearby, askAgain: of.nearby.askAgain };
}
