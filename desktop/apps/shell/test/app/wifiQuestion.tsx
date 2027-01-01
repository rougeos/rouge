// The bar and the column as the desktop's program has them, over a made-up Wi-Fi: one network that asks
// for its password (desktop/apps/shell-controls/test/wifi_question.py, T1897). The service itself is at a fixed
// place of the system, where a check cannot stand in for it. A field in a popup does not say `filled`
// (T2389), so the question's title says that something was typed.
import { useState } from "react";
import { Fakes, fake, Part, render, usePassword } from "@rouge-kit/react";
import { ControlCenter } from "@rouge-kit/shell-controls";
import { useWifi, type WifiController } from "@rouge-kit/shell-controls/useWifi";
import { MenuBar } from "@rouge-kit/shell-menubar";

//
// Constants.
//

const NETWORK = {
  key: "password:53747564696f", name: { text: "Studio", bytes: "53747564696f" }, security: "password" as const, bars: 3 as const,
  savedId: undefined, hasWrongPassword: false, isJoined: false, isGone: false,
};

//
// Fake.
//

function useAsking(): WifiController {
  const password = usePassword();
  const [opening, setOpening] = useState(0);
  const [isAsked, setIsAsked] = useState(false);
  const join = () => {
    password.clear();
    setOpening(before => before + 1);
    setIsAsked(true);
  };

  return {
    shown: { kind: "notJoined" }, isOn: true, cable: undefined, isHeldOff: false, rows: [NETWORK], isBusy: false, failure: undefined, setOn: () => undefined, join,
    question: isAsked
      ? { opening, name: password.isEmpty ? NETWORK.name.text : "Typed", password, isJoining: false, refusal: undefined, join: () => undefined, cancel: () => setIsAsked(false) }
      : undefined,
  };
}

render(
  <Fakes fakes={[fake(useWifi, useAsking)]}>
    <Part name="menu-bar"><MenuBar /></Part>
    <Part name="control-center"><ControlCenter /></Part>
  </Fakes>,
);
