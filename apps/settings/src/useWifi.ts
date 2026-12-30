// The Wi-Fi page is mounted only while selected. Closing it drops the nearby list
// and the private field. The service reports the connection even after a lost reply.
import { useLayoutEffect, useRef, useState } from "react";
import { controller, mayConfirm, usePassword, type Password } from "@rouge-kit/react";
import {
  current, useNearbyNetworks, useSystemValue, type JoinedNetwork, type JoiningNetwork, type JoinResult,
  type NearbyNetworks, type Network, type NetworkResult, type NetworkState, type SeenNetwork, type SystemValue, type WifiState,
} from "@rouge-kit/system";

export interface WifiRow {
  readonly target: SeenNetwork;
  readonly key: string;
  readonly number: number;
  readonly canJoin: boolean;
}

type Pending = "switch" | "join" | "leave";
type Answer = NetworkResult | JoinResult;

function fieldError(result: Answer | undefined) {
  return result?.kind === "needsPassword" ? "empty"
    : result?.kind === "notJoined" && result.reason === "wrongPassword" ? "wrong"
    : result?.kind === "refused" && result.reason === "value" ? "value" : undefined;
}

export interface WifiController {
  readonly value: SystemValue<NetworkState>;
  readonly nearby: NearbyNetworks | undefined;
  readonly rows: readonly WifiRow[];
  readonly pending: Pending | undefined;
  readonly answer: Answer | undefined;
  readonly prompt: WifiRow | undefined;
  readonly password: Password;
  readonly invalid: "empty" | "wrong" | "value" | undefined;
  readonly onSwitch: ((isOn: boolean) => void) | undefined;
  readonly onLeave: (() => void) | undefined;
  readonly onJoin: (row: WifiRow) => void;
  readonly onSubmit: () => void;
  readonly onCancel: () => void;
  readonly onCheck: () => void;
}

// Text can lose bytes. A newly saved profile of the same network also needs a new press.
function identity(target: JoinedNetwork | JoiningNetwork | SeenNetwork) {
  return target.security + ":" + target.name.bytes;
}

function networks(previous: readonly WifiRow[], seen: readonly SeenNetwork[], { joined, joining }: WifiState): WifiRow[] {
  const found = new Map<string, SeenNetwork>();
  const counts = new Map<string, number>();
  for (const target of [joined, joining]) {
    if (target) {
      counts.set(target.name.text, 1);
    }
  }
  for (const target of seen) {
    const id = identity(target);
    if ((joined && identity(joined) === id) || (joining && identity(joining) === id)) {
      continue;
    }
    found.set(id + ":" + (target.savedId ?? ""), target);
  }
  // Signal changes should not exchange the buttons under the pointer.
  const order = new Map(previous.map((row, index) => [row.key, index]));
  return [...found].sort(([a], [b]) => (order.get(a) ?? previous.length) - (order.get(b) ?? previous.length))
    .map(([key, target]) => {
      const number = (counts.get(target.name.text) ?? 0) + 1;
      counts.set(target.name.text, number);
      const canJoin = !joining && (target.security === "open" || target.security === "password");
      return { key, target, number, canJoin };
    });
}

export const useWifi = controller(function useWifi(service: Network): WifiController {
  const value = useSystemValue(service.state);
  const wifi = value.kind === "value" ? value.value.wifi : undefined;
  const isLooking = !!wifi?.isOn && !wifi.heldOffBy;
  const look = useNearbyNetworks(service, isLooking);
  const nearby = isLooking ? look.nearby : undefined;
  const previous = useRef<readonly WifiRow[]>([]);
  const rows = nearby?.kind === "list" && wifi ? networks(previous.current, nearby.networks, wifi) : [];
  const [pending, setPending] = useState<Pending>();
  const [answer, setAnswer] = useState<Answer>();
  const [chosen, setChosen] = useState<string>();
  const prompt = rows.find(row => row.key === chosen && row.canJoin);
  const password = usePassword({ onExpire: () => setChosen(undefined) });
  const invalid = prompt ? fieldError(answer) : undefined;
  const active = useRef<(() => boolean) | undefined>(undefined);

  function isCurrent() {
    return active.current === isCurrent && current(service.state) === value;
  }

  useLayoutEffect(() => {
    previous.current = rows;
    active.current = isCurrent;
    return () => {
      active.current = undefined;
    };
  });

  useLayoutEffect(() => {
    if (chosen !== undefined && !prompt) {
      setChosen(undefined);
      password.clear();
    }
  }, [chosen, prompt, password]);

  async function change(action: Pending, request: () => Promise<Answer>) {
    active.current = undefined;
    setPending(action);
    setAnswer(undefined);
    let result: Answer;
    try {
      result = await request();
    } catch {
      result = { kind: "notKnown" };
    }
    setPending(undefined);
    setAnswer(result);
    if (prompt) {
      password.clear();
      if (!fieldError(result)) {
        setChosen(undefined);
      }
    }
  }

  function onJoin(row: WifiRow) {
    if (!mayConfirm() || !isCurrent() || prompt || pending || service.nearby.current() !== nearby || !rows.includes(row) || !row.canJoin) {
      return;
    }
    const { target } = row;
    if (target.security === "password" && (target.savedId === undefined || target.hasWrongPassword)) {
      active.current = undefined;
      setChosen(row.key);
      setAnswer(undefined);
    } else {
      void change("join", () => service.join(target));
    }
  }

  function onSubmit() {
    if (!mayConfirm() || !isCurrent() || pending || !prompt || service.nearby.current() !== nearby) {
      return;
    }
    if (password.isEmpty) {
      password.focus();
      setAnswer({ kind: "needsPassword" });
      return;
    }
    void change("join", () => service.joinWithPassword(prompt.target, password));
  }

  const canEdit = !pending && !prompt && !!wifi && !wifi.heldOffBy;
  return {
    value, nearby, rows, pending, answer: invalid ? undefined : answer, prompt, password, invalid,
    onSwitch: canEdit ? isOn => {
      if (isCurrent() && wifi.isOn !== isOn) {
        void change("switch", () => service.setWifi(isOn));
      }
    } : undefined,
    onLeave: canEdit && isLooking && wifi.joined && !wifi.joining ? () => {
      if (mayConfirm() && isCurrent()) {
        void change("leave", () => service.leave());
      }
    } : undefined,
    onJoin, onSubmit,
    onCancel: () => {
      if (active.current === isCurrent && prompt) {
        active.current = undefined;
        password.clear();
        setChosen(undefined);
        setAnswer(undefined);
      }
    },
    onCheck: () => {
      if (isCurrent() && nearby?.kind === "ended" && service.nearby.current() === nearby) {
        look.askAgain();
      }
    },
  };
});
