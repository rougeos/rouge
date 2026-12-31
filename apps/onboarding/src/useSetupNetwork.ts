// Setup owns no network settings. Only the service can say which network is connected.
import { useLayoutEffect, useRef, useState } from "react";
import { controller, mayConfirm, usePassword, type Password } from "@rouge-kit/react";
import {
  current, useNearbyNetworks, useSystemValue,
  type JoinResult, type NearbyNetworks, type Network, type NetworkState, type SeenNetwork, type SystemValue,
} from "@rouge-kit/system";

//
// Types.
//

export interface SetupNetworkRow {
  readonly id: string;
  readonly target: SeenNetwork;
  readonly isConnected: boolean;
}

export interface SetupNetworkController {
  readonly state: SystemValue<NetworkState>;
  readonly nearby: NearbyNetworks | undefined;
  readonly rows: readonly SetupNetworkRow[];
  readonly prompt: SetupNetworkRow | undefined;
  readonly password: Password;
  readonly needsPassword: boolean;
  readonly isJoining: boolean;
  readonly result: JoinResult | undefined;
  readonly choose: (row: SetupNetworkRow) => void;
  readonly join: () => void;
  readonly dismiss: () => void;
  readonly checkAgain: (() => void) | undefined;
}

//
// Controller.
//

export const useSetupNetwork = controller(function useSetupNetwork(network: Network | undefined): SetupNetworkController {
  const state = useSystemValue(network?.state);
  const wifi = state.kind === "value" ? state.value.wifi : undefined;
  const isLooking = !!wifi?.isOn && !wifi.heldOffBy;
  const look = useNearbyNetworks(network, isLooking);
  const nearby = isLooking ? look.nearby : undefined;
  const [chosen, setChosen] = useState<SetupNetworkRow>();
  const [isJoining, setJoining] = useState(false);
  const [result, setResult] = useState<JoinResult>();
  const latest = useRef(0);
  const password = usePassword({ onExpire: dismiss });
  useLayoutEffect(() => () => {
    latest.current++;
  }, [network]);

  // Keep row identities independent of both signal order and the displayed name (which can
  // lose bytes). A changed saved profile gets a fresh ID. No network bytes go into the list ID.
  const previous = useRef({ next: 0, ids: new Map<string, number>() });
  const ids = new Map<string, number>();
  let next = previous.current.next;
  const seen = nearby?.kind === "list" ? nearby.networks : [];
  const joined = wifi?.joined;
  const connected = joined && { ...joined, hasWrongPassword: false };
  const found = new Map<string, SetupNetworkRow>();
  for (const target of connected ? [connected, ...seen] : seen) {
    const key = target.security + ":" + target.name.bytes;
    if (!found.has(key)) {
      const profile = key + ":" + (target.savedId ?? "");
      const number = previous.current.ids.get(profile) ?? ++next;
      ids.set(profile, number);
      found.set(key, { id: String(number), target, isConnected: target === connected });
    }
  }
  const rows = [...found.values()].sort((a, b) => Number(a.id) - Number(b.id));
  const prompt = rows.find(row => row.id === chosen?.id && !row.isConnected && (isJoining || !wifi?.joining));
  const needsPassword = prompt?.target.security === "password" && (
    !prompt.target.savedId || prompt.target.hasWrongPassword || result?.kind === "needsPassword"
      || (result?.kind === "notJoined" && result.reason === "wrongPassword")
  );

  // A press from an old scan cannot join a different network, even before React redraws.
  const active = useRef<(() => boolean) | undefined>(undefined);
  function isCurrent() {
    return active.current === isCurrent && !!network && current(network.state) === state && network.nearby.current() === nearby;
  }
  useLayoutEffect(() => {
    previous.current = { next, ids };
    active.current = isCurrent;
    if (chosen && !prompt) {
      // The state can show a successful join before the service says whether it was saved.
      if (isJoining && joined && joined.name.bytes === chosen.target.name.bytes && joined.security === chosen.target.security) {
        setChosen(undefined);
      } else {
        dismiss();
      }
    }
    return () => {
      active.current = undefined;
    };
  });

  function choose(row: SetupNetworkRow) {
    if (!isCurrent() || prompt || isJoining || wifi?.joining || !rows.includes(row) || row.isConnected
      || (row.target.security !== "open" && row.target.security !== "password")) {
      return;
    }
    active.current = undefined;
    setResult(undefined);
    setChosen(row);
  }

  async function join() {
    if (!mayConfirm() || !network || !isCurrent() || !prompt || isJoining || (needsPassword && password.isEmpty)) {
      return;
    }
    active.current = undefined;
    const request = ++latest.current;
    setJoining(true);
    let answer: JoinResult;
    try {
      answer = await (needsPassword ? network.joinWithPassword(prompt.target, password) : network.join(prompt.target));
    } catch {
      answer = { kind: "notKnown" };
    }
    if (request !== latest.current) {
      return;
    }
    setJoining(false);
    password.clear();
    setResult(answer);
    if (answer.kind === "needsPassword" || (answer.kind === "notJoined" && answer.reason === "wrongPassword")) {
      password.focus();
    } else {
      setChosen(undefined);
    }
  }

  function dismiss() {
    // Close never sends Leave. It could disconnect someone else's newer connection.
    if (active.current === isCurrent) {
      active.current = undefined;
      latest.current++;
      password.clear();
      setChosen(undefined);
      setJoining(false);
      setResult(undefined);
    }
  }

  return {
    state, nearby, rows, prompt, password, needsPassword, isJoining, result, choose, join, dismiss,
    checkAgain: nearby?.kind === "ended" ? () => {
      if (isCurrent()) {
        look.askAgain();
      }
    } : undefined,
  };
});
