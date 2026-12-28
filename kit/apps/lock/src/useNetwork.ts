// How the computer is on a network, for a screen that anybody can read: never which one.
import { useRef } from "react";
import { controller } from "@rouge-kit/react";
import { network, useSystemValue, type NetworkBars, type NetworkState } from "@rouge-kit/system";

//
// Types.
//

export type Connection =
  | { readonly kind: "cable" }
  | { readonly kind: "wifi"; readonly bars: NetworkBars }
  | { readonly kind: "none" }
  | { readonly kind: "wifiOff" };

export interface NetworkController {
  /** Undefined: not known, or a computer with no Wi-Fi and no cable in it. */
  readonly connection: Connection | undefined;
}

//
// Controller.
//

function connectionOf({ cable, wifi }: NetworkState): Connection | undefined {
  if (cable === "joined") {
    return { kind: "cable" };
  }
  if (wifi === undefined) {
    return undefined;
  }
  if (!wifi.isOn) {
    return { kind: "wifiOff" };
  }
  return wifi.joined ? { kind: "wifi", bars: wifi.joined.bars } : { kind: "none" };
}

/** While it is not `isFollowed`, what was known last. */
export const useNetwork = controller(function useNetwork(isFollowed: boolean): NetworkController {
  const read = useSystemValue(network.state);
  const known = useRef<Connection>(undefined);
  if (isFollowed || known.current === undefined) {
    known.current = read.kind === "value" ? connectionOf(read.value) : undefined;
  }

  return { connection: known.current };
});
