// The computer's Wi-Fi as the bar's item and the column's tile show it, and what they ask of it: the
// controller of both (kit/docs/app-structure.md). The networks near by are asked for only while the
// menu of the one that calls this is open.
import { useCallback, useEffect, useRef, useState } from "react";
import { controller, usePassword, type Password } from "@rouge-kit/react";
import { tellJoinFailed } from "@rouge-kit/shell-notices";
import { network, useNearbyNetworks, useSystemValue, type NotJoinedReason } from "@rouge-kit/system";
import { useOpenSignIn } from "./signInAsk.ts";
import { looksAround, needsPassword, wifiRows, wifiShown, type WifiRow, type WifiShown } from "./wifiModel.ts";

//
// Types.
//

/** The last press's end, when it did not do what it asked. */
export type WifiFailure =
  | { readonly kind: "join"; readonly name: string }
  | { readonly kind: "switch"; readonly isOn: boolean };

/** The last try's password was not the network's, or none was typed. */
export type WifiRefusal = "wrong" | "empty";

/** A network's password, asked for. */
export interface WifiQuestion {
  /** Which opening this is: another press that asks, also for the same network, is another. */
  readonly opening: number;
  /** The network's, as it is shown. */
  readonly name: string;
  readonly password: Password;
  readonly isJoining: boolean;
  /** Why the field as it stood could not be used: it says so while it is empty. */
  readonly refusal: WifiRefusal | undefined;
  /** With an empty field, nothing is sent and the field says what is missing. */
  readonly join: () => void;
  /** Closes the question, and gives up a join that is under way. */
  readonly cancel: () => void;
}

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
  readonly question: WifiQuestion | undefined;
  readonly setOn: (isOn: boolean) => void;
  readonly join: (row: WifiRow) => void;
  /** Opens the network's sign-in window again. Undefined: there is none to open. */
  readonly openSignIn: (() => void) | undefined;
}

interface Asked {
  readonly opening: number;
  readonly row: WifiRow;
  readonly isJoining: boolean;
  readonly refusal: WifiRefusal | undefined;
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
  const openSignIn = useOpenSignIn();
  // The person may have signed in since the window was closed: the list's opening has the network
  // asked again, so that the menu does not go on saying that a sign-in is required.
  const isToAskAgain = isMenuOpen && openSignIn !== undefined;
  useEffect(() => {
    if (isToAskAgain) void network.checkInternet();
  }, [isToAskAgain]);
  // What is being asked of the switch.
  const [asked, setAsked] = useState<boolean | undefined>(undefined);
  const isOn = asked ?? wifi?.isOn;
  const shownRows = useRef<readonly WifiRow[]>([]);
  shownRows.current = isMenuOpen && wifi?.isOn && isOn
    ? wifiRows(shownRows.current, nearby.kind === "list" ? nearby.networks : [], wifi.joined)
    : [];

  const [failure, setFailure] = useState<WifiFailure | undefined>(undefined);
  const latest = useRef(0);
  const password = usePassword();
  const [question, setQuestion] = useState<Asked | undefined>(undefined);

  const fail = useCallback((row: WifiRow) => {
    setFailure({ kind: "join", name: row.name.text });
    // The menu is closed by now.
    tellJoinFailed(row.name.text);
  }, []);

  const setOn = useCallback((isOn: boolean) => {
    const press = ++latest.current;
    setFailure(undefined);
    setQuestion(undefined);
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
    setQuestion(needsPassword(row) ? { opening: press, row, isJoining: false, refusal: undefined } : undefined);
    if (needsPassword(row)) {
      // What was typed for another network is not this one's.
      password.clear();
      return;
    }
    void network.join(row).then((result) => {
      if (press !== latest.current) return;
      const isFailed = result.kind === "refused" || result.kind === "unavailable"
        || (result.kind === "notJoined" && !SILENT.includes(result.reason));
      if (isFailed) fail(row);
    });
  }, [fail, password]);

  const joinAsked = () => {
    if (!question || question.isJoining) return;
    const { opening, row } = question;
    const ask = (refusal: WifiRefusal) => {
      setQuestion({ opening, row, isJoining: false, refusal });
      password.focus();
    };
    if (password.isEmpty) return ask("empty");
    const press = ++latest.current;
    setFailure(undefined);
    setQuestion({ opening, row, isJoining: true, refusal: undefined });
    void network.joinWithPassword(row, password).then((result) => {
      if (press !== latest.current) return;
      if (result.kind === "notJoined" && result.reason === "wrongPassword") {
        // Emptied: the next try is typed anew, and the field says why until then.
        password.clear();
        return ask("wrong");
      }
      if (result.kind === "needsPassword") return ask("empty");
      setQuestion(undefined);
      // Not known: the state says what is so.
      if (result.kind !== "done" && result.kind !== "notKnown" && !(result.kind === "notJoined" && SILENT.includes(result.reason))) fail(row);
    });
  };

  const cancel = () => {
    latest.current += 1;
    if (question?.isJoining) void network.leave();
    setQuestion(undefined);
  };

  return {
    shown: wifiShown(read, wasThere.current),
    isOn,
    rows: shownRows.current,
    isBusy: asked !== undefined || wifi?.joining !== undefined,
    failure,
    question: question && {
      opening: question.opening,
      name: question.row.name.text,
      password,
      isJoining: question.isJoining,
      refusal: question.refusal,
      join: joinAsked,
      cancel,
    },
    setOn,
    join,
    openSignIn,
  };
});
