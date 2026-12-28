// The computer's Wi-Fi as the bar's item and the column's tile show it, and what they ask of it: the
// controller of both (kit/docs/app-structure.md). The networks near by are asked for only while the
// menu of the one that calls this is open.
import { useCallback, useRef, useState } from "react";
import { controller } from "@rouge-kit/react";
import { tellJoinFailed } from "@rouge-kit/shell-notices";
import { network, useNearbyNetworks, useSystemValue, type NotJoinedReason } from "@rouge-kit/system";
import { looksAround, wifiRows, wifiShown, type WifiRow, type WifiShown } from "./wifiModel.ts";

//
// Types.
//

/** The last press's end, when it did not do what it asked. */
export type WifiFailure =
  | { readonly kind: "join"; readonly name: string }
  | { readonly kind: "switch"; readonly isOn: boolean };

export interface WifiController {
  readonly shown: WifiShown;
  /** As last asked for while that is under way, so that a switch stays where it was put. Undefined
   *  while it is not known. */
  readonly isOn: boolean | undefined;
  /** Empty until the menu is open and something is known. */
  readonly rows: readonly WifiRow[];
  /** Wi-Fi is being turned on or off, or a network joined. */
  readonly isBusy: boolean;
  readonly failure: WifiFailure | undefined;
  readonly setOn: (isOn: boolean) => void;
  readonly join: (row: WifiRow) => void;
}

//
// Constants.
//

/** A join that another press took the place of is no failure to tell of. */
const SILENT: readonly NotJoinedReason[] = ["replaced"];

//
// Controller.
//

export const useWifi = controller(function useWifi(isMenuOpen: boolean): WifiController {
  const read = useSystemValue(network.state);
  const wifi = read.kind === "value" ? read.value.wifi : undefined;
  const wasThere = useRef(false);
  if (read.kind !== "unknown") {
    wasThere.current = wifi !== undefined;
  }
  const { nearby } = useNearbyNetworks(network, looksAround(read, isMenuOpen));
  // What is being asked of the switch.
  const [asked, setAsked] = useState<boolean | undefined>(undefined);
  const isOn = asked ?? wifi?.isOn;
  const shownRows = useRef<readonly WifiRow[]>([]);
  shownRows.current = isMenuOpen && wifi?.isOn && isOn
    ? wifiRows(shownRows.current, nearby.kind === "list" ? nearby.networks : [], wifi.joined)
    : [];

  const [failure, setFailure] = useState<WifiFailure | undefined>(undefined);
  const latest = useRef(0);

  const setOn = useCallback((isOn: boolean) => {
    const press = ++latest.current;
    setFailure(undefined);
    setAsked(isOn);
    void network.setWifi(isOn).then((result) => {
      if (press !== latest.current) return;
      setAsked(undefined);
      // Not known: the state says what is so.
      if (result.kind === "refused" || result.kind === "unavailable") setFailure({ kind: "switch", isOn });
    });
  }, []);

  const join = useCallback((row: WifiRow) => {
    if (row.isJoined) return;
    const press = ++latest.current;
    setFailure(undefined);
    setAsked(undefined);
    void network.join(row).then((result) => {
      if (press !== latest.current) return;
      const isFailed = result.kind === "refused" || result.kind === "unavailable"
        || (result.kind === "notJoined" && !SILENT.includes(result.reason));
      if (!isFailed) return;
      setFailure({ kind: "join", name: row.name.text });
      // The menu is closed by now.
      tellJoinFailed(row.name.text);
    });
  }, []);

  return {
    shown: wifiShown(read, wasThere.current),
    isOn,
    rows: shownRows.current,
    isBusy: asked !== undefined || wifi?.joining !== undefined,
    failure,
    setOn,
    join,
  };
});
