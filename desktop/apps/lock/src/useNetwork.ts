// How the computer is on a network, for a screen that anybody can read: never which one, and no name is read for it.
import { useRef } from "react";
import { controller } from "@rouge-kit/react";
import { network, useSystemValue, type NetworkConnection } from "@rouge-kit/system";

//
// Types.
//

export type Connection = Exclude<NetworkConnection, { readonly kind: "noDevice" }>;

export interface NetworkController {
  /** Undefined: not known, or a computer with no Wi-Fi and no cable in it. */
  readonly connection: Connection | undefined;
}

//
// Controller.
//

/** While it is not `isFollowed`, what was known last. */
export const useNetwork = controller(function useNetwork(isFollowed: boolean): NetworkController {
  const read = useSystemValue(network.connection);
  const known = useRef<Connection>(undefined);
  if (isFollowed || known.current === undefined) {
    known.current = read.kind === "value" && read.value.kind !== "noDevice" ? read.value : undefined;
  }

  return { connection: known.current };
});
